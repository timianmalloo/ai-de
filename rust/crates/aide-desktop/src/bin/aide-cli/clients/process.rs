use super::Result;
use aide_desktop::scan_scope::{hold_directory, is_link};
use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, ExitStatus, Stdio};
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

const STDERR_LIMIT: usize = 16 * 1024;
const MAX_PATH_COMPONENTS: usize = 128;
const EXIT_POLL_INTERVAL: Duration = Duration::from_millis(5);

pub enum Tool {
    Mcp,
    Daemon,
}

pub struct Output {
    pub status: ExitStatus,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

// simplify: both siblings are single native processes. Extend containment before
// allowing a worker that launches descendants or inherits their stdio.
pub fn run(
    directory: Option<&Path>,
    tool: Tool,
    args: &[&str],
    timeout: Duration,
    conversation: impl FnOnce(Option<ChildStdin>, ChildStdout) -> Result<Vec<u8>> + Send + 'static,
) -> Result<Output> {
    let directory = directory.ok_or("TOOL_UNAVAILABLE")?;
    let file = match tool {
        Tool::Mcp => "aide-mcp",
        Tool::Daemon => "aide-daemon",
    };
    let path = directory.join(format!("{file}{}", std::env::consts::EXE_SUFFIX));
    let _binary = PinnedFile::open(&path, true).map_err(|_| "TOOL_UNAVAILABLE")?;
    let mut command = Command::new(&path);
    command.current_dir(directory).args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let deadline = Instant::now() + timeout;
    let child = command
        .stdin(match tool {
            Tool::Mcp => Stdio::piped(),
            Tool::Daemon => Stdio::null(),
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| "TOOL_UNAVAILABLE")?;
    let mut child = RunningChild(child);
    let (send, receive) = channel();
    let stdin = child.0.stdin.take();
    let stdout = child.0.stdout.take().ok_or("TOOL_IO")?;
    let stderr = child.0.stderr.take().ok_or("TOOL_IO")?;
    start_io(send.clone(), move || {
        conversation(stdin, stdout).map(Event::Stdout)
    })?;
    start_io(send, move || {
        bounded(stderr, STDERR_LIMIT).map(Event::Stderr)
    })?;

    let mut output = None;
    let mut diagnostic = None;
    // The conversation and stderr workers each emit once. Pipe completion
    // and child exit share an absolute deadline, even after a partial reply.
    for _ in 0..2 {
        let remaining = deadline
            .checked_duration_since(Instant::now())
            .ok_or("TOOL_TIMEOUT")?;
        match receive.recv_timeout(remaining) {
            Ok(Ok(Event::Stdout(bytes))) => output = Some(bytes),
            Ok(Ok(Event::Stderr(bytes))) => diagnostic = Some(bytes),
            Ok(Err(code)) => return Err(code),
            Err(RecvTimeoutError::Timeout) => return Err("TOOL_TIMEOUT"),
            Err(RecvTimeoutError::Disconnected) => return Err("TOOL_IO"),
        }
    }
    let status = loop {
        let remaining = deadline
            .checked_duration_since(Instant::now())
            .ok_or("TOOL_TIMEOUT")?;
        if let Some(status) = child.0.try_wait().map_err(|_| "TOOL_IO")? {
            break status;
        }
        thread::sleep(remaining.min(EXIT_POLL_INTERVAL));
    };
    Ok(Output {
        status,
        stdout: output.ok_or("TOOL_IO")?,
        stderr: diagnostic.ok_or("TOOL_IO")?,
    })
}

enum Event {
    Stdout(Vec<u8>),
    Stderr(Vec<u8>),
}

fn start_io(
    send: Sender<Result<Event>>,
    work: impl FnOnce() -> Result<Event> + Send + 'static,
) -> Result<()> {
    thread::Builder::new()
        .spawn(move || {
            let _ = send.send(work());
        })
        .map_err(|_| "TOOL_IO")?;
    Ok(())
}

pub fn bounded(stream: impl Read, limit: usize) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    stream
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "TOOL_IO")?;
    if bytes.len() > limit {
        return Err("OUTPUT_LIMIT");
    }
    Ok(bytes)
}

struct RunningChild(Child);

impl Drop for RunningChild {
    fn drop(&mut self) {
        if self.0.try_wait().ok().flatten().is_none() {
            // Reap only after our kill succeeds. A failed kill must not add an
            // unbounded wait to the timeout path.
            if self.0.kill().is_ok() {
                let _ = self.0.wait();
            }
        }
    }
}

#[cfg(windows)]
type DirectoryHandle = fs::File;
#[cfg(not(windows))]
type DirectoryHandle = ();

pub struct PinnedFile {
    _directories: Vec<DirectoryHandle>,
    #[cfg(windows)]
    _file: fs::File,
}

impl PinnedFile {
    pub fn open(path: &Path, executable: bool) -> std::io::Result<Self> {
        let unsafe_path = || std::io::Error::other("unsafe local path");
        let parent = path.parent().ok_or_else(unsafe_path)?;
        let mut components = parent.components();
        let mut checked = local_root(&mut components).ok_or_else(unsafe_path)?;
        let mut directories = vec![hold_directory(&checked)?];
        for component in components {
            let Component::Normal(name) = component else {
                return Err(unsafe_path());
            };
            if directories.len() >= MAX_PATH_COMPONENTS || ambiguous(name) {
                return Err(unsafe_path());
            }
            checked.push(name);
            directories.push(hold_directory(&checked)?);
        }
        let name = path
            .file_name()
            .filter(|name| !ambiguous(name))
            .ok_or_else(unsafe_path)?;
        checked.push(name);
        #[cfg(windows)]
        let (file, metadata) = {
            use std::os::windows::fs::OpenOptionsExt;
            use std::os::windows::io::AsRawHandle;
            use windows_sys::Win32::Storage::FileSystem::{
                BY_HANDLE_FILE_INFORMATION, FILE_SHARE_READ, FILE_SHARE_WRITE,
                GetFileInformationByHandle,
            };
            let file = aide_desktop::scan_scope::windows_open()
                .share_mode(if executable {
                    FILE_SHARE_READ
                } else {
                    FILE_SHARE_READ | FILE_SHARE_WRITE
                })
                .read(true)
                .open(checked)?;
            let metadata = file.metadata()?;
            if !executable {
                let mut info = BY_HANDLE_FILE_INFORMATION::default();
                // SAFETY: file stays open and info is writable for the call.
                if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } == 0
                    || info.nNumberOfLinks != 1
                {
                    return Err(unsafe_path());
                }
            }
            (file, metadata)
        };
        #[cfg(not(windows))]
        let metadata = {
            let metadata = fs::symlink_metadata(checked)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if !executable && metadata.nlink() != 1 {
                    return Err(unsafe_path());
                }
            }
            metadata
        };
        if !metadata.is_file() || is_link(&metadata) {
            return Err(unsafe_path());
        }
        Ok(Self {
            _directories: directories,
            #[cfg(windows)]
            _file: file,
        })
    }
}

#[cfg(windows)]
fn local_root(components: &mut std::path::Components<'_>) -> Option<PathBuf> {
    use std::path::Prefix;
    use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;

    let Some(Component::Prefix(prefix)) = components.next() else {
        return None;
    };
    let letter = match prefix.kind() {
        Prefix::Disk(letter) | Prefix::VerbatimDisk(letter) => letter,
        _ => return None,
    };
    if components.next() != Some(Component::RootDir) {
        return None;
    }
    let root = [u16::from(letter), b':' as u16, b'\\' as u16, 0];
    // SAFETY: root is a NUL-terminated drive root. DRIVE_FIXED is 3.
    (unsafe { GetDriveTypeW(root.as_ptr()) } == 3)
        .then(|| PathBuf::from(format!("{}:\\", char::from(letter))))
}

#[cfg(not(windows))]
fn local_root(components: &mut std::path::Components<'_>) -> Option<PathBuf> {
    (components.next() == Some(Component::RootDir)).then(|| PathBuf::from("/"))
}

#[cfg(windows)]
fn ambiguous(name: &std::ffi::OsStr) -> bool {
    use std::os::windows::ffi::OsStrExt;
    let units: Vec<_> = name.encode_wide().collect();
    units.iter().any(|u| matches!(u, 0..=31 | 58)) || matches!(units.last(), Some(32 | 46))
}

#[cfg(not(windows))]
fn ambiguous(_: &std::ffi::OsStr) -> bool {
    false
}
