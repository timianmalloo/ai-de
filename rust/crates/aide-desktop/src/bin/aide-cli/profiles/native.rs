use super::{Family, status::version_token};
use crate::clients::process::{PinnedFile, bounded};
use aide_desktop::scan_scope::{hold_directory, windows_open};
use sha2::{Digest, Sha256};
use std::cell::RefCell;
use std::ffi::{OsString, c_void};
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::windows::{
    ffi::OsStringExt,
    io::{AsRawHandle, FromRawHandle, OwnedHandle},
    process::CommandExt,
};
use std::path::{Component, Path, PathBuf, Prefix};
use std::process::{Child, Command, Stdio};
use std::ptr::{null, null_mut};
use std::sync::{Arc, mpsc};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use windows_sys::Win32::{
    Foundation::{
        ERROR_NO_MORE_FILES, HANDLE, INVALID_HANDLE_VALUE, WAIT_ABANDONED, WAIT_OBJECT_0,
        WAIT_TIMEOUT,
    },
    Storage::FileSystem::{BY_HANDLE_FILE_INFORMATION, GetDriveTypeW, GetFileInformationByHandle},
    System::{
        JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_ACTIVE_PROCESS,
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
            JobObjectExtendedLimitInformation, SetInformationJobObject,
        },
        Threading::{
            CREATE_NO_WINDOW, CREATE_SUSPENDED, CreateMutexW, INFINITE, OpenThread,
            QueryFullProcessImageNameW, ReleaseMutex, ResumeThread, THREAD_SUSPEND_RESUME,
            WaitForSingleObject,
        },
    },
};
use windows_sys::core::GUID;

const PROFILE: GUID = GUID::from_u128(0x5e6c858f_0e22_4760_9afe_ea3317b67173);
const LOCAL: GUID = GUID::from_u128(0xf1b32785_6fba_4fcf_9d55_7b8e7f157091);
const ROAMING: GUID = GUID::from_u128(0x3eb685db_65f9_4cf6_a03a_e3ef65729f3d);
const SYSTEM: GUID = GUID::from_u128(0x1ac14e77_02e7_4e5d_b744_2eb1ae5198b7);
const PROBE_TIMEOUT: Duration = Duration::from_secs(4);
const STREAM_LIMIT: usize = 8 * 1024;
const PROBE_MUTEX: &str = "Global\\AiDe.NativeProfiles.Probe";

pub(super) struct Host {
    profile: Option<PathBuf>,
    local: Option<PathBuf>,
    roaming: Option<PathBuf>,
    system: Option<PathBuf>,
    runner: ProbeRunner,
}

#[derive(Default)]
pub(super) struct Inventory {
    pub(super) candidates: Vec<Candidate>,
    pub(super) incomplete: bool,
}

pub(super) struct Candidate {
    pub(super) family: Family,
    pub(super) id: String,
    path: PathBuf,
    identity: Identity,
    digest: Option<[u8; 32]>,
}

impl Candidate {
    pub(super) fn label(&self) -> String {
        format!(
            "{} [file {:08x}/{:016x}]",
            self.id, self.identity.volume, self.identity.index
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Probe {
    Version,
    CodexCachedSignIn,
    CodexNativeSignIn,
    ClaudeNativeSignIn,
}

pub(super) struct Output {
    pub(super) exit: Option<i32>,
    pub(super) stdout: Vec<u8>,
    pub(super) stderr: Vec<u8>,
}

impl Host {
    pub(super) fn new() -> Self {
        Self {
            profile: folder(&PROFILE),
            local: folder(&LOCAL),
            roaming: folder(&ROAMING),
            system: folder(&SYSTEM),
            runner: ProbeRunner::default(),
        }
    }

    pub(super) fn inventory(&self, family: Family) -> Inventory {
        let mut result = Inventory::default();
        // Only resolver-owned layouts under Windows known folders. In particular,
        // do not consult PATH, WinGet links, npm shims, launcher scripts or overrides.
        let locations: &[(&str, &Option<PathBuf>, &str)] = match family {
            Family::Claude => &[("user-native", &self.profile, ".local/bin/claude.exe")],
            Family::Codex => &[
                ("user-native", &self.profile, ".local/bin/codex.exe"),
                (
                    "npm-x64",
                    &self.roaming,
                    "npm/node_modules/@openai/codex/node_modules/@openai/codex-win32-x64/vendor/x86_64-pc-windows-msvc/bin/codex.exe",
                ),
                (
                    "npm-arm64",
                    &self.roaming,
                    "npm/node_modules/@openai/codex/node_modules/@openai/codex-win32-arm64/vendor/aarch64-pc-windows-msvc/bin/codex.exe",
                ),
            ],
            Family::Copilot => &[
                (
                    "winget",
                    &self.local,
                    "Microsoft/WinGet/Packages/GitHub.Copilot_Microsoft.Winget.Source_8wekyb3d8bbwe/copilot.exe",
                ),
                (
                    "npm-x64",
                    &self.roaming,
                    "npm/node_modules/@github/copilot/node_modules/@github/copilot-win32-x64/copilot.exe",
                ),
            ],
            Family::Muse => &[
                ("user-native", &self.profile, ".local/bin/muse.exe"),
                ("local", &self.local, "Programs/muse/muse.exe"),
            ],
            Family::Grok => &[
                ("user-native", &self.profile, ".local/bin/grok.exe"),
                ("grok-native", &self.profile, ".grok/bin/grok.exe"),
            ],
            Family::Antigravity => &[("user-native", &self.local, "agy/bin/agy.exe")],
        };
        for (id, root, relative) in locations {
            if let Some(root) = root {
                result.add(family, (*id).into(), root.join(relative));
            } else {
                result.incomplete = true;
            }
        }
        if family == Family::Muse {
            self.muse_versioned(&mut result);
        }
        result.candidates.sort_unstable_by(|a, b| a.id.cmp(&b.id));
        result
    }

    fn muse_versioned(&self, result: &mut Inventory) {
        let mut scan = || -> io::Result<_> {
            let root = self
                .local
                .as_ref()
                .ok_or_else(|| io::Error::other("known folder unavailable"))?;
            let dir = root.join("Programs/muse");
            let _directories = pin_install_directory(&dir)?;
            // simplify: versioned installer generations only, no recursive search.
            // Beyond 128 entries the census is incomplete and this location is omitted.
            let names = fs::read_dir(&dir)?
                .take(129)
                .collect::<io::Result<Vec<_>>>()?;
            if names.len() > 128 {
                return Err(io::Error::other("installer directory limit"));
            }
            for entry in names {
                let name = entry.file_name();
                if let Some(version) = name
                    .to_str()
                    .and_then(|name| name.strip_prefix("muse-bin-"))
                    .and_then(|name| name.strip_suffix(".exe"))
                    .and_then(version_token)
                {
                    result.add(Family::Muse, format!("local-{version}"), dir.join(&name));
                }
            }
            Ok(())
        };
        if let Err(error) = scan() {
            result.incomplete |= error.kind() != io::ErrorKind::NotFound;
        }
    }

    pub(super) fn bind(&self, mut candidate: Candidate) -> io::Result<Candidate> {
        let executable = Executable::open(&candidate.path)?;
        if executable.identity != candidate.identity {
            return Err(io::Error::other("candidate changed"));
        }
        candidate.digest = Some(executable.digest()?);
        Ok(candidate)
    }

    pub(super) fn open(&self, candidate: &Candidate) -> Result<Arc<Executable>, &'static str> {
        let executable =
            Executable::open(&candidate.path).map_err(|_| "PROFILE_CANDIDATE_CHANGED")?;
        let digest = executable
            .digest()
            .map_err(|_| "PROFILE_CANDIDATE_CHANGED")?;
        if executable.identity != candidate.identity || candidate.digest != Some(digest) {
            return Err("PROFILE_CANDIDATE_CHANGED");
        }
        Ok(Arc::new(executable))
    }

    pub(super) fn run(
        &self,
        executable: &Arc<Executable>,
        probe: Probe,
    ) -> Result<Output, &'static str> {
        let system = self.system.as_deref().ok_or("PROFILE_PROBE_UNAVAILABLE")?;
        let windows = system.parent().ok_or("PROFILE_PROBE_UNAVAILABLE")?;
        let mut directories =
            pin_install_directory(system).map_err(|_| "PROFILE_PROBE_UNAVAILABLE")?;
        let mut command = Command::new(&executable.path);
        command
            .env_clear()
            .env("SystemRoot", windows)
            .env("WINDIR", windows)
            .env("PATH", system)
            .current_dir(system);
        if matches!(probe, Probe::Version | Probe::CodexCachedSignIn) {
            command
                .env("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC", "1")
                .env("DISABLE_TELEMETRY", "1")
                .env("DO_NOT_TRACK", "1");
        }
        match probe {
            Probe::Version => {
                command.arg("--version");
            }
            Probe::CodexCachedSignIn => {
                let profile = self
                    .profile
                    .as_deref()
                    .ok_or("PROFILE_NATIVE_HOME_UNAVAILABLE")?;
                let home = profile.join(".codex");
                directories.extend(
                    pin_install_directory(&home).map_err(|_| "PROFILE_NATIVE_HOME_UNAVAILABLE")?,
                );
                // Bind only the selected default home. The native status command
                // owns its sign-in storage and returns evidence, not credentials.
                command
                    .env("USERPROFILE", profile)
                    .env("HOME", profile)
                    .env("CODEX_HOME", home)
                    .args(["login", "status"]);
            }
            Probe::CodexNativeSignIn | Probe::ClaudeNativeSignIn => {
                let profile = self
                    .profile
                    .as_deref()
                    .ok_or("PROFILE_NATIVE_HOME_UNAVAILABLE")?;
                let (directory, args) = if matches!(probe, Probe::CodexNativeSignIn) {
                    (".codex", ["login", "status"])
                } else {
                    (".claude", ["auth", "status"])
                };
                directories.extend(
                    pin_install_directory(&profile.join(directory))
                        .map_err(|_| "PROFILE_NATIVE_HOME_UNAVAILABLE")?,
                );
                // Native defaults resolve through Windows. No provider variables,
                // custom homes, proxies or config flags are set for this probe.
                command.args(args);
            }
        }
        let executable = Arc::clone(executable);
        self.runner.run(probe, PROBE_TIMEOUT, move |deadline| {
            let _directories = directories;
            run(command, executable, deadline)
        })
    }
}

impl Inventory {
    fn add(&mut self, family: Family, id: String, path: PathBuf) {
        match Executable::open(&path) {
            Ok(executable) => self.candidates.push(Candidate {
                family,
                id,
                path,
                identity: executable.identity,
                digest: None,
            }),
            Err(error) => self.incomplete |= error.kind() != io::ErrorKind::NotFound,
        }
    }
}

fn pin_install_directory(path: &Path) -> io::Result<Vec<File>> {
    let Some(Component::Prefix(prefix)) = path.components().next() else {
        return Err(io::Error::other("not a fixed drive"));
    };
    let (Prefix::Disk(letter) | Prefix::VerbatimDisk(letter)) = prefix.kind() else {
        return Err(io::Error::other("not a fixed drive"));
    };
    let root = [u16::from(letter), b':' as u16, b'\\' as u16, 0];
    // SAFETY: root is a NUL-terminated drive root. DRIVE_FIXED is 3.
    if !path.is_absolute() || unsafe { GetDriveTypeW(root.as_ptr()) } != 3 {
        return Err(io::Error::other("not a fixed drive"));
    }
    let dirs: Vec<_> = path.ancestors().filter(|dir| dir.has_root()).collect();
    dirs.into_iter().rev().map(hold_directory).collect()
}

#[derive(PartialEq, Eq)]
struct Identity {
    volume: u32,
    index: u64,
    size: u64,
    modified: u64,
    created: u64,
}

pub(super) struct Executable {
    path: PathBuf,
    identity: Identity,
    _pin: PinnedFile,
}

impl Executable {
    fn digest(&self) -> io::Result<[u8; 32]> {
        const MAX_BINARY_BYTES: u64 = 512 * 1024 * 1024;
        // simplify: stream the whole bounded image at selection and check.
        // Inventory does not hash each installation.
        if self.identity.size > MAX_BINARY_BYTES {
            return Err(io::Error::other(
                "native binary exceeds the identity budget",
            ));
        }
        let mut file = windows_open().read(true).open(&self.path)?;
        let mut digest = Sha256::new();
        if io::copy(&mut (&mut file).take(MAX_BINARY_BYTES + 1), &mut digest)? != self.identity.size
        {
            return Err(io::Error::other("native binary changed size"));
        }
        Ok(digest.finalize().into())
    }

    fn open(path: &Path) -> io::Result<Self> {
        let pin = PinnedFile::open(path, true)?;
        let mut file = windows_open().read(true).open(path)?;
        let mut info = BY_HANDLE_FILE_INFORMATION::default();
        // SAFETY: the file handle is pinned and info is a writable output buffer.
        if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } == 0 {
            return Err(io::Error::last_os_error());
        }
        if info.nNumberOfLinks != 1 {
            return Err(io::Error::other("expected a single-link native executable"));
        }
        let mut header = [0; 64];
        file.read_exact(&mut header)?;
        let offset = u32::from_le_bytes(header[60..64].try_into().expect("four PE offset bytes"));
        if &header[..2] != b"MZ" || !(64..=1_048_576).contains(&offset) {
            return Err(io::Error::other("expected a native PE image"));
        }
        file.seek(SeekFrom::Start(u64::from(offset)))?;
        let mut signature = [0; 4];
        file.read_exact(&mut signature)?;
        if &signature != b"PE\0\0" {
            return Err(io::Error::other("expected a native PE image"));
        }
        let pair = |high: u32, low: u32| (u64::from(high) << 32) | u64::from(low);
        let identity = Identity {
            volume: info.dwVolumeSerialNumber,
            index: pair(info.nFileIndexHigh, info.nFileIndexLow),
            size: pair(info.nFileSizeHigh, info.nFileSizeLow),
            modified: pair(
                info.ftLastWriteTime.dwHighDateTime,
                info.ftLastWriteTime.dwLowDateTime,
            ),
            created: pair(
                info.ftCreationTime.dwHighDateTime,
                info.ftCreationTime.dwLowDateTime,
            ),
        };
        Ok(Self {
            path: path.to_owned(),
            identity,
            _pin: pin,
        })
    }
}

#[derive(Default)]
struct ProbeRunner {
    worker: RefCell<Option<JoinHandle<()>>>,
    #[cfg(test)]
    submissions: std::cell::Cell<usize>,
}

impl ProbeRunner {
    fn run(
        &self,
        probe: Probe,
        timeout: Duration,
        inspect: impl FnOnce(Instant) -> Result<Output, &'static str> + Send + 'static,
    ) -> Result<Output, &'static str> {
        let started = Instant::now();
        let result = self.inspect(started + timeout, inspect);
        let (outcome, code, exit_code) = match &result {
            Ok(output) => ("observed", "OK", output.exit),
            Err(code @ "PROFILE_PROBE_TIMEOUT") => ("timeout", *code, None),
            Err(code @ "PROFILE_PROBE_BUSY") => ("busy", *code, None),
            Err(code) => ("refused", *code, None),
        };
        let _ = writeln!(
            io::stderr().lock(),
            "{}",
            serde_json::json!({
                "event": "native_profiles.probe",
                "probe": format!("{probe:?}"),
                "probe.outcome": outcome,
                "code": code,
                "duration_ms": started.elapsed().as_millis(),
                "exit_code": exit_code,
            })
        );
        result
    }

    fn inspect(
        &self,
        deadline: Instant,
        probe: impl FnOnce(Instant) -> Result<Output, &'static str> + Send + 'static,
    ) -> Result<Output, &'static str> {
        #[cfg(test)]
        self.submissions.set(self.submissions.get() + 1);
        let mut worker = self.worker.borrow_mut();
        if worker.as_ref().is_some_and(|worker| !worker.is_finished()) {
            return Err("PROFILE_PROBE_BUSY");
        }
        let (send, receive) = mpsc::channel();
        *worker = Some(
            thread::Builder::new()
                .spawn(move || {
                    let result =
                        ProbeSlot::take(&ProbeSlot::name()).and_then(|_slot| probe(deadline));
                    let _ = send.send(result);
                })
                .map_err(|_| "PROFILE_PROBE_UNAVAILABLE")?,
        );
        match receive.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(result) => {
                // The worker has already reaped the process and released its slot.
                worker.take();
                result
            }
            Err(mpsc::RecvTimeoutError::Timeout) => Err("PROFILE_PROBE_TIMEOUT"),
            Err(mpsc::RecvTimeoutError::Disconnected) => Err("PROFILE_PROBE_IO"),
        }
    }
}

impl Drop for ProbeRunner {
    fn drop(&mut self) {
        // A normal CLI exit waits without a deadline. Forced termination or
        // OS shutdown can still close the job while the probe is running.
        if let Some(worker) = self.worker.get_mut().take() {
            let _ = worker.join();
        }
    }
}

/// A nonblocking slot shared by profile probes across Windows sessions.
/// The same worker thread acquires it and releases it after containment ends.
struct ProbeSlot(OwnedHandle);

impl ProbeSlot {
    fn name() -> String {
        if cfg!(test) {
            format!("{PROBE_MUTEX}.Test.{}", std::process::id())
        } else {
            PROBE_MUTEX.to_owned()
        }
    }

    fn take(name: &str) -> Result<Self, &'static str> {
        let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
        // SAFETY: default security creates a non-inheritable mutex handle.
        let mutex = owned(unsafe { CreateMutexW(null(), 0, name.as_ptr()) })
            .map_err(|_| "PROFILE_PROBE_UNAVAILABLE")?;
        // SAFETY: the mutex handle is valid and the acquisition never waits.
        match unsafe { WaitForSingleObject(mutex.as_raw_handle(), 0) } {
            WAIT_OBJECT_0 => Ok(Self(mutex)),
            WAIT_TIMEOUT => Err("PROFILE_PROBE_BUSY"),
            WAIT_ABANDONED => {
                drop(Self(mutex));
                Err("PROFILE_PROBE_UNAVAILABLE")
            }
            _ => Err("PROFILE_PROBE_UNAVAILABLE"),
        }
    }
}

impl Drop for ProbeSlot {
    fn drop(&mut self) {
        // SAFETY: this worker acquired the mutex before constructing the slot.
        unsafe { ReleaseMutex(self.0.as_raw_handle()) };
    }
}

fn run(
    mut command: Command,
    executable: Arc<Executable>,
    deadline: Instant,
) -> Result<Output, &'static str> {
    if Instant::now() >= deadline {
        return Err("PROFILE_PROBE_TIMEOUT");
    }
    let (mut running, initial_thread) =
        start(&mut command, &executable).map_err(|_| "PROFILE_PROBE_UNAVAILABLE")?;
    let stdout = read_stream(running.child.stdout.take().ok_or("PROFILE_PROBE_IO")?)?;
    let stderr = read_stream(running.child.stderr.take().ok_or("PROFILE_PROBE_IO")?)?;
    if Instant::now() >= deadline {
        return Err("PROFILE_PROBE_TIMEOUT");
    }
    // SAFETY: this is the one suspended initial thread of the validated child.
    let count = unsafe { ResumeThread(initial_thread.as_raw_handle()) };
    running.resumed = count <= 1;
    if count != 1 {
        return Err("PROFILE_PROBE_UNAVAILABLE");
    }
    drop(executable);
    running.wait_for_exit();
    let exit = running
        .child
        .try_wait()
        .map_err(|_| "PROFILE_PROBE_IO")?
        .ok_or("PROFILE_PROBE_IO")?
        .code();
    Ok(Output {
        exit,
        stdout: stdout.join().map_err(|_| "PROFILE_PROBE_IO")??,
        stderr: stderr.join().map_err(|_| "PROFILE_PROBE_IO")??,
    })
}

fn read_stream(
    mut stream: impl Read + Send + 'static,
) -> Result<JoinHandle<Result<Vec<u8>, &'static str>>, &'static str> {
    thread::Builder::new()
        .spawn(move || match bounded(&mut stream, STREAM_LIMIT) {
            Ok(bytes) => Ok(bytes),
            Err("OUTPUT_LIMIT") => {
                // Keep draining so a verbose update can still finish by itself.
                let _ = io::copy(&mut stream, &mut io::sink());
                Err("PROFILE_PROBE_OUTPUT_LIMIT")
            }
            Err(_) => Err("PROFILE_PROBE_IO"),
        })
        .map_err(|_| "PROFILE_PROBE_IO")
}

struct Running {
    child: Child,
    job: Option<OwnedHandle>,
    resumed: bool,
}

impl Running {
    fn wait_for_exit(&self) {
        // SAFETY: the owned process handle remains open throughout the wait.
        while unsafe { WaitForSingleObject(self.child.as_raw_handle(), INFINITE) } != WAIT_OBJECT_0
        {
            // On an unexpected OS wait error, keep containment and retry.
            thread::sleep(Duration::from_millis(100));
        }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        if self.resumed {
            self.wait_for_exit();
            return;
        }
        if self.job.is_none() {
            let _ = self.child.kill();
        }
        drop(self.job.take());
        // SAFETY: the suspended child's handle remains open during cleanup.
        unsafe { WaitForSingleObject(self.child.as_raw_handle(), 500) };
    }
}

fn start(command: &mut Command, executable: &Executable) -> io::Result<(Running, OwnedHandle)> {
    // SAFETY: a private unnamed job with default security attributes.
    let job = owned(unsafe { CreateJobObjectW(null(), null()) })?;
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags =
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_ACTIVE_PROCESS;
    limits.BasicLimitInformation.ActiveProcessLimit = 1;
    // SAFETY: limits has the layout and lifetime required by this information class.
    win_ok(unsafe {
        SetInformationJobObject(
            job.as_raw_handle(),
            JobObjectExtendedLimitInformation,
            (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            std::mem::size_of_val(&limits) as u32,
        )
    })?;
    let mut running = Running {
        child: command
            .creation_flags(CREATE_SUSPENDED | CREATE_NO_WINDOW)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?,
        job: None,
        resumed: false,
    };
    // SAFETY: both handles are open. The suspended child cannot start a process
    // before the job is attached. The active-process bound excludes descendants.
    win_ok(unsafe {
        AssignProcessToJobObject(job.as_raw_handle(), running.child.as_raw_handle())
    })?;
    running.job = Some(job);
    if Executable::open(&image(&running.child)?)?.identity != executable.identity {
        return Err(io::Error::other("unexpected process image"));
    }
    let thread = primary_thread(running.child.id())?;
    Ok((running, thread))
}

fn image(child: &Child) -> io::Result<PathBuf> {
    let mut path = vec![0; 32_768];
    let mut len = path.len() as u32;
    // SAFETY: the child handle is open and len specifies the writable buffer.
    win_ok(unsafe {
        QueryFullProcessImageNameW(child.as_raw_handle(), 0, path.as_mut_ptr(), &mut len)
    })?;
    Ok(PathBuf::from(OsString::from_wide(&path[..len as usize])))
}

fn folder(id: &GUID) -> Option<PathBuf> {
    let mut buffer = null_mut();
    // SAFETY: input GUID and output pointer are valid. Request the OS-known
    // directory without redirecting or creating any directories.
    let result = unsafe { SHGetKnownFolderPath(id, 0, null_mut(), &mut buffer) };
    if buffer.is_null() {
        return None;
    }
    let path = if result >= 0 {
        // SAFETY: a successful call returns a NUL-terminated UTF-16 buffer.
        let len = (0..32_768).find(|&index| unsafe { *buffer.add(index) == 0 });
        len.map(|len| {
            PathBuf::from(OsString::from_wide(unsafe {
                std::slice::from_raw_parts(buffer, len)
            }))
        })
    } else {
        None
    };
    // SAFETY: the API allocates this buffer with the COM task allocator.
    unsafe { CoTaskMemFree(buffer.cast()) };
    path
}

fn owned(handle: HANDLE) -> io::Result<OwnedHandle> {
    if handle.is_null() || handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: the creating Win32 API transferred ownership of this handle.
    Ok(unsafe { OwnedHandle::from_raw_handle(handle) })
}

fn win_ok(result: i32) -> io::Result<()> {
    if result == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

// Same suspended-child thread enumeration used by the comparison runner.
// These APIs are outside the enabled windows-sys feature set.
#[repr(C)]
#[derive(Default)]
struct ThreadEntry {
    size: u32,
    usage: u32,
    thread_id: u32,
    process_id: u32,
    base_priority: i32,
    delta_priority: i32,
    flags: u32,
}

fn primary_thread(pid: u32) -> io::Result<OwnedHandle> {
    const SNAP_THREADS: u32 = 0x0000_0004;
    // SAFETY: the snapshot handle enumerates system threads, including our child.
    let snapshot = owned(unsafe { CreateToolhelp32Snapshot(SNAP_THREADS, 0) })?;
    let mut entry = ThreadEntry::default();
    let entry_size = std::mem::size_of_val(&entry) as u32;
    entry.size = entry_size;
    // SAFETY: entry has the Win32 THREADENTRY32 layout and snapshot is valid.
    let mut more = unsafe { Thread32First(snapshot.as_raw_handle(), &mut entry) };
    let mut found = None;
    while more != 0 {
        if entry.size >= 4 * size_of::<u32>() as u32
            && entry.process_id == pid
            && found.replace(entry.thread_id).is_some()
        {
            return Err(io::Error::other("suspended child has multiple threads"));
        }
        entry.size = entry_size;
        // SAFETY: same owned handle and writable entry as above.
        more = unsafe { Thread32Next(snapshot.as_raw_handle(), &mut entry) };
    }
    if io::Error::last_os_error().raw_os_error() != Some(ERROR_NO_MORE_FILES as i32) {
        return Err(io::Error::last_os_error());
    }
    let id = found.ok_or_else(|| io::Error::other("no thread for suspended child"))?;
    // SAFETY: the thread ID was read from the snapshot of the still-owned child.
    owned(unsafe { OpenThread(THREAD_SUSPEND_RESUME, 0, id) })
}

#[link(name = "shell32")]
unsafe extern "system" {
    fn SHGetKnownFolderPath(id: *const GUID, flags: u32, token: HANDLE, path: *mut *mut u16)
    -> i32;
}

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoTaskMemFree(memory: *mut c_void);
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> HANDLE;
    fn Thread32First(snapshot: HANDLE, entry: *mut ThreadEntry) -> i32;
    fn Thread32Next(snapshot: HANDLE, entry: *mut ThreadEntry) -> i32;
}

#[cfg(test)]
#[path = "native_tests.rs"]
mod tests;
