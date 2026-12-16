use std::env;
use std::ffi::{OsStr, OsString, c_void};
use std::io;
use std::mem::size_of;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::Path;
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{
    DUPLICATE_SAME_ACCESS, DuplicateHandle, HANDLE, INVALID_HANDLE_VALUE, WAIT_OBJECT_0,
};
use windows_sys::Win32::System::Console::{
    CTRL_BREAK_EVENT, CTRL_C_EVENT, GetConsoleMode, GetStdHandle, STD_ERROR_HANDLE,
    STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, SetConsoleCtrlHandler,
};
use windows_sys::Win32::System::JobObjects::{
    CreateJobObjectW, IsProcessInJob, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JobObjectBasicAccountingInformation, JobObjectExtendedLimitInformation,
    QueryInformationJobObject, SetInformationJobObject, TerminateJobObject,
};
use windows_sys::Win32::System::Threading::{
    CREATE_NEW_CONSOLE, CREATE_UNICODE_ENVIRONMENT, CreateProcessW, DeleteProcThreadAttributeList,
    EXTENDED_STARTUPINFO_PRESENT, GetCurrentProcess, GetExitCodeProcess, INFINITE,
    InitializeProcThreadAttributeList, LPPROC_THREAD_ATTRIBUTE_LIST,
    PROC_THREAD_ATTRIBUTE_HANDLE_LIST, PROC_THREAD_ATTRIBUTE_JOB_LIST, PROCESS_INFORMATION,
    STARTF_USESTDHANDLES, STARTUPINFOEXW, STARTUPINFOW, UpdateProcThreadAttribute,
    WaitForSingleObject,
};

use windows_sys::Win32::Storage::FileSystem::{FILE_TYPE_PIPE, GetFileType};

use super::paths::wide;

pub(super) struct Console([HANDLE; 3]);

impl Console {
    pub fn open() -> io::Result<Self> {
        let mut handles = [null_mut(); 3];
        for (slot, id) in
            handles
                .iter_mut()
                .zip([STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE])
        {
            let mut mode = 0;
            // Querying the borrowed standard handle refuses pipes, NUL, files and missing handles.
            let handle = unsafe { GetStdHandle(id) };
            check(unsafe { GetConsoleMode(handle, &mut mode) })?;
            *slot = handle;
        }
        Ok(Self(handles))
    }

    pub fn run(
        &self,
        executable: &Path,
        workspace: &Path,
        script: &str,
        environment: &[(&str, OsString)],
    ) -> io::Result<u32> {
        let job = create_job()?;
        let mut jobs = [job.as_raw_handle()];
        let duplicates = self.0.map(duplicate_inheritable);
        let [stdin, stdout, stderr] = duplicates;
        let (stdin, stdout, stderr) = (stdin?, stdout?, stderr?);
        let mut handles = [
            stdin.as_raw_handle(),
            stdout.as_raw_handle(),
            stderr.as_raw_handle(),
        ];
        let mut attributes = AttributeList::new(2)?;
        attributes.set(PROC_THREAD_ATTRIBUTE_HANDLE_LIST, &mut handles)?;
        attributes.set(PROC_THREAD_ATTRIBUTE_JOB_LIST, &mut jobs)?;

        let _controls = ParentControlHandler::install()?;
        let mut startup = STARTUPINFOEXW::default();
        startup.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
        startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        startup.StartupInfo.hStdInput = handles[0];
        startup.StartupInfo.hStdOutput = handles[1];
        startup.StartupInfo.hStdError = handles[2];
        startup.lpAttributeList = attributes.list;
        let mut process = PROCESS_INFORMATION::default();
        let application = wide(executable.as_os_str());
        let directory = wide(workspace.as_os_str());
        let command = format!(
            "pwsh.exe -NoLogo -NoProfile -NoExit -EncodedCommand {}",
            encode_script(script)
        );
        let mut command = wide(OsStr::new(&command));
        let environment = environment_block(environment);

        // Only the three console handles are passed on. Windows places the child in the
        // kill-on-close job before its first instruction, including on abrupt host termination.
        check(unsafe {
            CreateProcessW(
                application.as_ptr(),
                command.as_mut_ptr(),
                null(),
                null(),
                1,
                EXTENDED_STARTUPINFO_PRESENT | CREATE_UNICODE_ENVIRONMENT,
                environment.as_ptr().cast(),
                directory.as_ptr(),
                &startup.StartupInfo,
                &mut process,
            )
        })?;
        let child = owned(process.hProcess)?;
        drop(owned(process.hThread)?);
        let mut exit_code = 0;
        if unsafe { WaitForSingleObject(child.as_raw_handle(), INFINITE) } != WAIT_OBJECT_0 {
            return Err(io::Error::last_os_error());
        }
        check(unsafe { GetExitCodeProcess(child.as_raw_handle(), &mut exit_code) })?;
        drain_job(&job)?;
        Ok(exit_code)
    }
}

pub(super) fn in_job_with_piped_io() -> bool {
    let mut in_job = 0;
    // The private entry point requires a job and redirected streams before reading a request.
    unsafe {
        IsProcessInJob(GetCurrentProcess(), null_mut(), &mut in_job) != 0
            && in_job != 0
            && GetFileType(GetStdHandle(STD_INPUT_HANDLE)) == FILE_TYPE_PIPE
            && GetFileType(GetStdHandle(STD_OUTPUT_HANDLE)) == FILE_TYPE_PIPE
    }
}

pub(super) fn start_side_console(
    executable: &Path,
    workspace: &Path,
    args: &[&str],
    mut startup: STARTUPINFOW,
) -> io::Result<(u32, OwnedHandle)> {
    let mut command = Vec::new();
    for (i, arg) in args.iter().enumerate() {
        if arg.contains('\0') {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        if i != 0 {
            command.push(u16::from(b' '));
        }
        quote_windows_arg(arg, &mut command);
    }
    command.push(0);
    let application = wide(executable.as_os_str());
    let directory = wide(workspace.as_os_str());
    let environment: Vec<_> = [
        "APPDATA",
        "COMSPEC",
        "LOCALAPPDATA",
        "PATH",
        "PATHEXT",
        "POWERSHELL_TELEMETRY_OPTOUT",
        "POWERSHELL_UPDATECHECK",
        "PSModulePath",
        "SystemRoot",
        "TEMP",
        "TMP",
        "USERPROFILE",
        "WINDIR",
    ]
    .into_iter()
    .filter_map(|name| env::var_os(name).map(|value| (name, value)))
    .collect();
    let environment = environment_block(&environment);
    startup.cb = size_of::<STARTUPINFOW>() as u32;
    let mut process = PROCESS_INFORMATION::default();
    // The explicit application bypasses shell lookup. The new console supplies its own
    // standard handles, and absent breakaway flags the child inherits the host's job.
    check(unsafe {
        CreateProcessW(
            application.as_ptr(),
            command.as_mut_ptr(),
            null(),
            null(),
            0,
            CREATE_NEW_CONSOLE | CREATE_UNICODE_ENVIRONMENT,
            environment.as_ptr().cast(),
            directory.as_ptr(),
            &startup,
            &mut process,
        )
    })?;
    drop(owned(process.hThread)?);
    Ok((process.dwProcessId, owned(process.hProcess)?))
}

fn quote_windows_arg(arg: &str, command: &mut Vec<u16>) {
    const QUOTE: u16 = b'"' as u16;
    const SLASH: u16 = b'\\' as u16;
    command.push(QUOTE);
    let mut slashes = 0;
    for unit in arg.encode_utf16() {
        if unit == SLASH {
            slashes += 1;
            continue;
        }
        let escaped = if unit == QUOTE {
            slashes * 2 + 1
        } else {
            slashes
        };
        command.extend(std::iter::repeat_n(SLASH, escaped));
        command.push(unit);
        slashes = 0;
    }
    command.extend(std::iter::repeat_n(SLASH, slashes * 2));
    command.push(QUOTE);
}

fn drain_job(job: &OwnedHandle) -> io::Result<()> {
    let handle = job.as_raw_handle();
    // Stop any side console or interactive descendant still alive before scratch is removed.
    check(unsafe { TerminateJobObject(handle, 70) })?;
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        let mut accounting = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
        check(unsafe {
            QueryInformationJobObject(
                handle,
                JobObjectBasicAccountingInformation,
                (&mut accounting as *mut JOBOBJECT_BASIC_ACCOUNTING_INFORMATION).cast(),
                size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>() as u32,
                null_mut(),
            )
        })?;
        if accounting.ActiveProcesses == 0 {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "native job did not drain",
            ));
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn duplicate_inheritable(handle: HANDLE) -> io::Result<OwnedHandle> {
    let mut duplicate = null_mut();
    // Duplicate the console handle in this process without changing inheritance on the original.
    unsafe {
        let current = GetCurrentProcess();
        check(DuplicateHandle(
            current,
            handle,
            current,
            &mut duplicate,
            0,
            1,
            DUPLICATE_SAME_ACCESS,
        ))?;
    }
    owned(duplicate)
}

fn create_job() -> io::Result<OwnedHandle> {
    let job = owned(unsafe { CreateJobObjectW(null(), null()) })?;
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    check(unsafe {
        SetInformationJobObject(
            job.as_raw_handle(),
            JobObjectExtendedLimitInformation,
            (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )
    })?;
    Ok(job)
}

struct AttributeList {
    list: LPPROC_THREAD_ATTRIBUTE_LIST,
    _storage: Vec<usize>,
}

impl AttributeList {
    fn new(count: u32) -> io::Result<Self> {
        let mut size = 0;
        // The SDK's first call reports the required buffer size via the output parameter.
        unsafe { InitializeProcThreadAttributeList(null_mut(), count, 0, &mut size) };
        if size == 0 {
            return Err(io::Error::last_os_error());
        }
        let mut storage = vec![0usize; size.div_ceil(size_of::<usize>())];
        let list = storage.as_mut_ptr().cast();
        check(unsafe { InitializeProcThreadAttributeList(list, count, 0, &mut size) })?;
        Ok(Self {
            list,
            _storage: storage,
        })
    }

    fn set(&mut self, attribute: u32, values: &mut [HANDLE]) -> io::Result<()> {
        // Callers keep the handle arrays live until after the list is dropped.
        check(unsafe {
            UpdateProcThreadAttribute(
                self.list,
                0,
                attribute as usize,
                values.as_mut_ptr().cast::<c_void>(),
                std::mem::size_of_val(values),
                null_mut(),
                null(),
            )
        })
    }
}

impl Drop for AttributeList {
    fn drop(&mut self) {
        unsafe { DeleteProcThreadAttributeList(self.list) };
    }
}

struct ParentControlHandler;

impl ParentControlHandler {
    fn install() -> io::Result<Self> {
        check(unsafe { SetConsoleCtrlHandler(Some(keep_parent_waiting), 1) })?;
        Ok(Self)
    }
}

impl Drop for ParentControlHandler {
    fn drop(&mut self) {
        unsafe { SetConsoleCtrlHandler(Some(keep_parent_waiting), 0) };
    }
}

// The foreground console process handles these keys independently. Close/logoff still terminate us.
unsafe extern "system" fn keep_parent_waiting(event: u32) -> i32 {
    i32::from(matches!(event, CTRL_C_EVENT | CTRL_BREAK_EVENT))
}

fn owned(handle: HANDLE) -> io::Result<OwnedHandle> {
    if handle.is_null() || handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    // Each caller transfers a newly created handle.
    Ok(unsafe { OwnedHandle::from_raw_handle(handle) })
}

fn check(ok: i32) -> io::Result<()> {
    if ok == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

fn environment_block(environment: &[(&str, OsString)]) -> Vec<u16> {
    let mut entries: Vec<_> = environment.iter().collect();
    entries.sort_unstable_by_key(|(name, _)| name.to_ascii_uppercase());
    let mut block = Vec::new();
    for (name, value) in entries {
        block.extend(name.encode_utf16());
        block.push(u16::from(b'='));
        block.extend(value.encode_wide());
        block.push(0);
    }
    if block.is_empty() {
        block.push(0);
    }
    block.push(0);
    block
}

// PowerShell requires base64 of UTF-16LE for -EncodedCommand. Only the static bootstrap enters it.
fn encode_script(script: &str) -> String {
    const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bytes: Vec<_> = script.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let mut encoded = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let [first, second, third] = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        encoded.push(BASE64[(first >> 2) as usize].into());
        encoded.push(BASE64[((first & 3) << 4 | second >> 4) as usize].into());
        encoded.push(if chunk.len() > 1 {
            BASE64[((second & 15) << 2 | third >> 6) as usize].into()
        } else {
            '='
        });
        encoded.push(if chunk.len() > 2 {
            BASE64[(third & 63) as usize].into()
        } else {
            '='
        });
    }
    encoded
}
