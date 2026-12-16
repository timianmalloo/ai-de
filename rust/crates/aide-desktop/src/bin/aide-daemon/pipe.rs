use crate::Result;
use std::mem::size_of;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{
    ERROR_BROKEN_PIPE, ERROR_IO_PENDING, ERROR_NO_DATA, ERROR_PIPE_BUSY, ERROR_PIPE_CONNECTED,
    ERROR_PIPE_NOT_CONNECTED, GetLastError, HANDLE, INVALID_HANDLE_VALUE, WAIT_TIMEOUT,
};
use windows_sys::Win32::Security::{
    ACL, ACL_REVISION, AddAccessAllowedAce, EqualSid, GetKernelObjectSecurity, GetLengthSid,
    GetSecurityDescriptorOwner, GetTokenInformation, InitializeAcl, InitializeSecurityDescriptor,
    IsValidSid, OWNER_SECURITY_INFORMATION, RevertToSelf, SECURITY_ATTRIBUTES, SECURITY_DESCRIPTOR,
    SECURITY_MAX_SID_SIZE, SetSecurityDescriptorDacl, SetSecurityDescriptorOwner, TOKEN_QUERY,
    TOKEN_USER, TokenUser,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, FILE_GENERIC_READ,
    FILE_GENERIC_WRITE, FILE_READ_ATTRIBUTES, FILE_READ_DATA, FILE_WRITE_DATA, OPEN_EXISTING,
    PIPE_ACCESS_DUPLEX, SECURITY_IDENTIFICATION, SECURITY_SQOS_PRESENT, SYNCHRONIZE,
};
use windows_sys::Win32::System::Threading::{
    CreateEventW, GetCurrentProcess, GetCurrentThread, INFINITE, OpenProcess, OpenProcessToken,
    OpenThreadToken, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::core::BOOL;

const CLIENT_ACCESS: u32 = FILE_READ_DATA | FILE_WRITE_DATA | FILE_READ_ATTRIBUTES | SYNCHRONIZE;
const PIPE_REJECT_REMOTE_CLIENTS: u32 = 8;
const SECURITY_DESCRIPTOR_REVISION: u32 = 1;
const SYSTEM_PREFERRED_RNG: u32 = 2;
const PIPE_BUFFER: u32 = 64 * 1024;

#[repr(C)]
struct Overlapped {
    internal: usize,
    internal_high: usize,
    // Windows' union holds either two DWORD offsets or one pointer.
    offsets: [u32; 2],
    event: HANDLE,
}

// These APIs are outside this crate's enabled windows-sys feature set. The
// signatures and ABI match the Windows SDK; keep the binding surface here.
#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateNamedPipeW(
        name: *const u16,
        open: u32,
        mode: u32,
        instances: u32,
        output_size: u32,
        input_size: u32,
        timeout: u32,
        security: *const SECURITY_ATTRIBUTES,
    ) -> HANDLE;
    fn ConnectNamedPipe(pipe: HANDLE, overlapped: *mut Overlapped) -> BOOL;
    fn DisconnectNamedPipe(pipe: HANDLE) -> BOOL;
    fn WaitNamedPipeW(name: *const u16, timeout: u32) -> BOOL;
    fn GetNamedPipeClientProcessId(pipe: HANDLE, process_id: *mut u32) -> BOOL;
    fn GetNamedPipeServerProcessId(pipe: HANDLE, process_id: *mut u32) -> BOOL;
    fn ReadFile(
        pipe: HANDLE,
        buffer: *mut u8,
        count: u32,
        bytes_read: *mut u32,
        overlapped: *mut Overlapped,
    ) -> BOOL;
    fn WriteFile(
        pipe: HANDLE,
        buffer: *const u8,
        count: u32,
        bytes_written: *mut u32,
        overlapped: *mut Overlapped,
    ) -> BOOL;
    fn GetOverlappedResult(
        pipe: HANDLE,
        overlapped: *const Overlapped,
        count: *mut u32,
        wait: BOOL,
    ) -> BOOL;
    fn GetOverlappedResultEx(
        pipe: HANDLE,
        overlapped: *const Overlapped,
        count: *mut u32,
        timeout: u32,
        alertable: BOOL,
    ) -> BOOL;
    fn CancelIoEx(pipe: HANDLE, overlapped: *const Overlapped) -> BOOL;
}

#[link(name = "advapi32")]
unsafe extern "system" {
    fn ImpersonateNamedPipeClient(pipe: HANDLE) -> BOOL;
}

#[link(name = "bcrypt")]
unsafe extern "system" {
    fn BCryptGenRandom(algorithm: HANDLE, buffer: *mut u8, count: u32, flags: u32) -> i32;
}

pub fn random_id() -> Result<String> {
    let mut bytes = [0_u8; 16];
    // SAFETY: the system provider accepts a null algorithm and fills this fixed buffer.
    if unsafe { BCryptGenRandom(null_mut(), bytes.as_mut_ptr(), 16, SYSTEM_PREFERRED_RNG) } != 0 {
        return Err("RANDOM_FAILED");
    }
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

#[derive(PartialEq, Eq)]
pub struct Sid {
    words: [u32; SECURITY_MAX_SID_SIZE as usize / 4],
    length: usize,
}

impl Sid {
    pub fn current() -> Result<Self> {
        // SAFETY: the process pseudo-handle is valid for this call.
        Self::from_process(unsafe { GetCurrentProcess() })
    }

    fn from_process(process: HANDLE) -> Result<Self> {
        let mut token = null_mut();
        // SAFETY: the process handle is live and token points to writable HANDLE storage.
        if unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) } == 0 {
            return Err("PEER_IDENTITY");
        }
        Self::from_token(own(token, "PEER_IDENTITY")?)
    }

    fn from_token(token: OwnedHandle) -> Result<Self> {
        #[repr(C)]
        struct TokenUserBuffer {
            user: TOKEN_USER,
            extra: [u8; SECURITY_MAX_SID_SIZE as usize],
        }
        let mut buffer = TokenUserBuffer {
            user: TOKEN_USER::default(),
            extra: [0; SECURITY_MAX_SID_SIZE as usize],
        };
        let mut length = 0;
        let mut sid = Self {
            words: [0; SECURITY_MAX_SID_SIZE as usize / 4],
            length: 0,
        };
        // SAFETY: the system fills aligned TOKEN_USER storage and its trailing SID
        // buffer. Copy the valid SID before the stack buffer or token goes away.
        unsafe {
            if GetTokenInformation(
                token.as_raw_handle(),
                TokenUser,
                (&mut buffer as *mut TokenUserBuffer).cast(),
                size_of::<TokenUserBuffer>() as u32,
                &mut length,
            ) == 0
                || IsValidSid(buffer.user.User.Sid) == 0
            {
                return Err("PEER_IDENTITY");
            }
            sid.length = GetLengthSid(buffer.user.User.Sid) as usize;
            if sid.length == 0 || sid.length > SECURITY_MAX_SID_SIZE as usize {
                return Err("PEER_IDENTITY");
            }
            std::ptr::copy_nonoverlapping(
                buffer.user.User.Sid.cast::<u8>(),
                sid.words.as_mut_ptr().cast::<u8>(),
                sid.length,
            );
        }
        Ok(sid)
    }

    pub fn owns(&self, handle: HANDLE) -> bool {
        // Only the self-relative descriptor header and one bounded SID are requested.
        let mut storage = [0_u32; 32];
        let descriptor = storage.as_mut_ptr().cast();
        let mut size = 0;
        let mut owner = null_mut();
        let mut defaulted = 0;
        let sid = self.words.as_ptr().cast_mut().cast();
        // SAFETY: storage is aligned and live for all calls. The returned owner
        // points into that descriptor and EqualSid uses it before storage drops.
        unsafe {
            GetKernelObjectSecurity(
                handle,
                OWNER_SECURITY_INFORMATION,
                descriptor,
                size_of_val(&storage) as u32,
                &mut size,
            ) != 0
                && GetSecurityDescriptorOwner(descriptor, &mut owner, &mut defaulted) != 0
                && !owner.is_null()
                && IsValidSid(owner) != 0
                && EqualSid(owner, sid) != 0
        }
    }

    pub fn principal(&self) -> String {
        // SAFETY: from_token initialized the bytes and bounded the length to this array.
        let bytes =
            unsafe { std::slice::from_raw_parts(self.words.as_ptr().cast::<u8>(), self.length) };
        let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
        format!("windows-sid:{hex}")
    }
}

pub struct Pipe {
    handle: OwnedHandle,
    pub received: usize,
    pub sent: usize,
}

impl Pipe {
    fn new(handle: OwnedHandle) -> Self {
        Self {
            handle,
            received: 0,
            sent: 0,
        }
    }

    pub fn listen(endpoint: &str, owner: &Sid) -> Result<Self> {
        validate_suffix(endpoint)?;
        Self::listen_name(&format!("aide-recovery-daemon-{endpoint}"), owner, false)
    }

    pub fn listen_legacy(
        endpoint: &str,
        owner: &Sid,
        allow_writes: bool,
    ) -> Result<(Self, String)> {
        validate_suffix(endpoint)?;
        let prefix = if allow_writes {
            "aide-legacy-write-qa-"
        } else {
            "aide-legacy-qa-"
        };
        let name = format!("{prefix}{endpoint}");
        let pipe = Self::listen_name(&name, owner, true)?;
        Ok((pipe, name))
    }

    fn listen_name(name: &str, owner: &Sid, legacy: bool) -> Result<Self> {
        let name = pipe_name(name);
        let mut acl = [0_u32; 32];
        let mut descriptor = SECURITY_DESCRIPTOR::default();
        // SAFETY: ACL/SID storage is aligned and lives through descriptor use.
        // .NET's legacy constructor requests generic read/write and checks the
        // pipe owner. Grant those rights only on the private legacy name. Generic
        // write includes FILE_CREATE_PIPE_INSTANCE, so the first instance and
        // kernel limit of one are essential. V1 continues to use individual rights.
        let access = if legacy {
            FILE_GENERIC_READ | FILE_GENERIC_WRITE
        } else {
            CLIENT_ACCESS
        };
        let owner_sid = owner.words.as_ptr().cast_mut().cast::<std::ffi::c_void>();
        let handle = unsafe {
            let acl_size = size_of_val(&acl) as u32;
            let acl = acl.as_mut_ptr().cast::<ACL>();
            let raw_descriptor = (&mut descriptor as *mut SECURITY_DESCRIPTOR).cast();
            if InitializeAcl(acl, acl_size, ACL_REVISION) == 0
                || AddAccessAllowedAce(acl, ACL_REVISION, access, owner_sid) == 0
                || InitializeSecurityDescriptor(raw_descriptor, SECURITY_DESCRIPTOR_REVISION) == 0
                || SetSecurityDescriptorDacl(raw_descriptor, 1, acl, 0) == 0
                || (legacy && SetSecurityDescriptorOwner(raw_descriptor, owner_sid, 0) == 0)
            {
                return Err("PIPE_SECURITY_FAILED");
            }
            let security = SECURITY_ATTRIBUTES {
                nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: raw_descriptor,
                bInheritHandle: 0,
            };
            // One duplex byte-mode instance. No remote access or takeover of an
            // endpoint already registered by another process.
            CreateNamedPipeW(
                name.as_ptr(),
                PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE | FILE_FLAG_OVERLAPPED,
                PIPE_REJECT_REMOTE_CLIENTS,
                1,
                PIPE_BUFFER,
                PIPE_BUFFER,
                0,
                &security,
            )
        };
        Ok(Self::new(own(handle, "PIPE_LISTEN_FAILED")?))
    }

    pub fn accept(&mut self) -> Result<()> {
        self.received = 0;
        self.sent = 0;
        // SAFETY: operation keeps the pipe and OVERLAPPED storage alive through completion.
        self.operation(None, true, |overlapped| unsafe {
            ConnectNamedPipe(self.handle.as_raw_handle(), overlapped)
        })?;
        Ok(())
    }

    pub fn disconnect(&self) -> Result<()> {
        // SAFETY: no outstanding operations remain on this live server-side handle.
        if unsafe { DisconnectNamedPipe(self.handle.as_raw_handle()) } == 0
            && unsafe { GetLastError() } != ERROR_PIPE_NOT_CONNECTED
        {
            return Err("PIPE_DISCONNECT_FAILED");
        }
        Ok(())
    }

    pub fn connect(endpoint: &str, expected_pid: u32, owner: &Sid) -> Result<Self> {
        validate_suffix(endpoint)?;
        let pipe = Self::open_name(&format!("aide-recovery-daemon-{endpoint}"))?;
        pipe.verify_server_pid(expected_pid)?;
        let _process = Self::owner_process(expected_pid, owner)?;
        pipe.verify_server_pid(expected_pid)?;
        Ok(pipe)
    }

    pub fn connect_legacy(name: &str, workspace: &str, pid: u32, owner: &Sid) -> Result<Self> {
        if name != workspace {
            validate_suffix(
                name.strip_prefix("aide-legacy-qa-")
                    .ok_or("INVALID_ENDPOINT")?,
            )?;
        }
        // Keep the expected process object alive from before the open through
        // the kernel check, so this PID cannot be recycled between the two.
        let _process = Self::owner_process(pid, owner)?;
        let pipe = Self::open_name(name)?;
        pipe.verify_server_pid(pid)?;
        Ok(pipe)
    }

    fn owner_process(pid: u32, owner: &Sid) -> Result<OwnedHandle> {
        // SAFETY: the PID comes from the caller. Query its token before trusting it.
        let process = own(
            unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) },
            "PEER_IDENTITY",
        )?;
        if Sid::from_process(process.as_raw_handle())? != *owner {
            return Err("PEER_IDENTITY");
        }
        Ok(process)
    }

    fn verify_server_pid(&self, pid: u32) -> Result<()> {
        if self.server_pid()? != pid {
            return Err("PEER_IDENTITY");
        }
        Ok(())
    }

    fn open_name(name: &str) -> Result<Self> {
        let name = pipe_name(name);
        let deadline = Instant::now() + Duration::from_secs(3);
        let handle = loop {
            // SAFETY: name is NUL-terminated. Identification QoS lets the peer
            // inspect the connection token without using it to exercise privileges.
            let handle = unsafe {
                CreateFileW(
                    name.as_ptr(),
                    CLIENT_ACCESS,
                    0,
                    null(),
                    OPEN_EXISTING,
                    FILE_FLAG_OVERLAPPED | SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION,
                    null_mut(),
                )
            };
            if handle != INVALID_HANDLE_VALUE {
                break own(handle, "PIPE_UNAVAILABLE")?;
            }
            if unsafe { GetLastError() } != ERROR_PIPE_BUSY {
                return Err("PIPE_UNAVAILABLE");
            }
            let remaining = remaining_ms(deadline)?;
            // SAFETY: the name stays live throughout the bounded wait.
            if unsafe { WaitNamedPipeW(name.as_ptr(), remaining) } == 0 {
                return Err("PIPE_UNAVAILABLE");
            }
        };
        Ok(Self::new(handle))
    }

    fn server_pid(&self) -> Result<u32> {
        let mut pid = 0;
        // SAFETY: both the pipe and the output storage are live.
        if unsafe { GetNamedPipeServerProcessId(self.handle.as_raw_handle(), &mut pid) } == 0
            || pid == 0
        {
            return Err("PEER_IDENTITY");
        }
        Ok(pid)
    }

    pub fn check_client(&self, owner: &Sid) -> Result<u32> {
        let mut pid = 0;
        // SAFETY: the server pipe and PID output storage are both live.
        if unsafe { GetNamedPipeClientProcessId(self.handle.as_raw_handle(), &mut pid) } == 0
            || pid == 0
        {
            return Err("PEER_IDENTITY");
        }
        // SAFETY: the live server handle has just read from this connection.
        if unsafe { ImpersonateNamedPipeClient(self.handle.as_raw_handle()) } == 0 {
            return Err("PEER_IDENTITY");
        }
        let mut token = null_mut();
        // SAFETY: query the connection's token while impersonating, using the
        // process' own context for access to the token handle.
        let opened = unsafe { OpenThreadToken(GetCurrentThread(), TOKEN_QUERY, 1, &mut token) };
        // Never serve another operation if Windows failed to restore our identity.
        if unsafe { RevertToSelf() } == 0 {
            std::process::abort();
        }
        if opened == 0 || Sid::from_token(own(token, "PEER_IDENTITY")?)? != *owner {
            return Err("PEER_IDENTITY");
        }
        Ok(pid)
    }

    pub fn read_exact(&mut self, bytes: &mut [u8], deadline: Instant) -> Result<()> {
        self.read_until_full(bytes, deadline).map_err(v1_io_error)
    }

    pub fn read_until_full(&mut self, mut bytes: &mut [u8], deadline: Instant) -> Result<()> {
        while !bytes.is_empty() {
            // SAFETY: the destination lives through completion/cancellation.
            let count = self.operation(Some(deadline), false, |overlapped| unsafe {
                ReadFile(
                    self.handle.as_raw_handle(),
                    bytes.as_mut_ptr(),
                    bytes.len() as u32,
                    null_mut(),
                    overlapped,
                )
            })?;
            if count == 0 {
                return Err("PIPE_IO_FAILED");
            }
            self.received += count;
            bytes = &mut bytes[count..];
        }
        Ok(())
    }

    pub fn write_all(&mut self, mut bytes: &[u8], deadline: Instant) -> Result<()> {
        while !bytes.is_empty() {
            // SAFETY: the source lives through completion/cancellation.
            let count = self
                .operation(Some(deadline), false, |overlapped| unsafe {
                    WriteFile(
                        self.handle.as_raw_handle(),
                        bytes.as_ptr(),
                        bytes.len() as u32,
                        null_mut(),
                        overlapped,
                    )
                })
                .map_err(v1_io_error)?;
            if count == 0 {
                return Err("PIPE_IO_FAILED");
            }
            self.sent += count;
            bytes = &bytes[count..];
        }
        Ok(())
    }

    fn operation(
        &self,
        deadline: Option<Instant>,
        accepting: bool,
        start: impl FnOnce(*mut Overlapped) -> BOOL,
    ) -> Result<usize> {
        let wait_ms = deadline.map(remaining_ms).transpose()?.unwrap_or(INFINITE);
        // SAFETY: create an unnamed manual-reset, noninheritable completion event.
        let event = own(
            unsafe { CreateEventW(null(), 1, 0, null()) },
            "PIPE_EVENT_FAILED",
        )?;
        let mut overlapped = Overlapped {
            internal: 0,
            internal_high: 0,
            offsets: [0; 2],
            event: event.as_raw_handle(),
        };
        if start(&mut overlapped) == 0 {
            let error = unsafe { GetLastError() };
            // A client can open the pipe between creation and ConnectNamedPipe,
            // or between a disconnect and the next accept.
            if accepting && error == ERROR_PIPE_CONNECTED {
                return Ok(0);
            }
            if error != ERROR_IO_PENDING {
                return Err(io_error(error));
            }
        }
        let mut count = 0;
        let pipe = self.handle.as_raw_handle();
        // SAFETY: no return while the OS can still use the overlapped, event or
        // caller buffer. Cancellation is a request, followed by a terminal wait.
        unsafe {
            if GetOverlappedResultEx(pipe, &overlapped, &mut count, wait_ms, 0) == 0 {
                let error = GetLastError();
                CancelIoEx(pipe, &overlapped);
                GetOverlappedResult(pipe, &overlapped, &mut count, 1);
                return Err(io_error(error));
            }
        }
        // Windows leaves the transferred byte count undefined for ConnectNamedPipe.
        Ok(if accepting { 0 } else { count as usize })
    }
}

fn io_error(error: u32) -> &'static str {
    match error {
        WAIT_TIMEOUT => "PIPE_TIMEOUT",
        ERROR_BROKEN_PIPE | ERROR_NO_DATA | ERROR_PIPE_NOT_CONNECTED => "PEER_DISCONNECTED",
        _ => "PIPE_IO_FAILED",
    }
}

fn v1_io_error(code: &'static str) -> &'static str {
    if code == "PEER_DISCONNECTED" {
        "PIPE_IO_FAILED"
    } else {
        code
    }
}

fn own(raw: HANDLE, error: &'static str) -> Result<OwnedHandle> {
    if raw.is_null() || raw == INVALID_HANDLE_VALUE {
        return Err(error);
    }
    // SAFETY: callers pass newly acquired, owning handles only.
    Ok(unsafe { OwnedHandle::from_raw_handle(raw) })
}

fn remaining_ms(deadline: Instant) -> Result<u32> {
    let remaining = deadline
        .checked_duration_since(Instant::now())
        .ok_or("PIPE_TIMEOUT")?;
    Ok(remaining.as_millis().clamp(1, u128::from(INFINITE - 1)) as u32)
}

fn validate_suffix(endpoint: &str) -> Result<()> {
    if endpoint.is_empty()
        || endpoint.len() > 80
        || !endpoint
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    {
        return Err("INVALID_ENDPOINT");
    }
    Ok(())
}

fn pipe_name(name: &str) -> Vec<u16> {
    format!(r"\\.\pipe\{name}")
        .encode_utf16()
        .chain([0])
        .collect()
}
