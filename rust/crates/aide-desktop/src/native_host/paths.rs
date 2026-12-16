use std::env;
use std::ffi::{OsStr, OsString, c_void};
use std::fs::{self, File, OpenOptions};
use std::io;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Component, Path, PathBuf, Prefix};
use std::time::{SystemTime, UNIX_EPOCH};

use windows_sys::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
    FILE_READ_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, GetDriveTypeW,
};
use windows_sys::core::GUID;

// The workspace's windows-sys features do not expose these three SDK functions.
#[link(name = "shell32")]
unsafe extern "system" {
    fn SHGetKnownFolderPath(
        folder: *const GUID,
        flags: u32,
        token: *mut c_void,
        result: *mut *mut u16,
    ) -> i32;
}

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoTaskMemFree(memory: *mut c_void);
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetSystemWindowsDirectoryW(buffer: *mut u16, size: u32) -> u32;
}

pub(super) fn wide(value: &OsStr) -> Vec<u16> {
    value.encode_wide().chain([0]).collect()
}

pub(super) fn program_files() -> io::Result<PathBuf> {
    const PROGRAM_FILES: GUID = GUID::from_u128(0x905e63b6_c1bf_494e_b29c_65b732d3d21a);
    known_folder(&PROGRAM_FILES, 0x400)
}

pub(super) fn user_profile() -> io::Result<PathBuf> {
    const PROFILE: GUID = GUID::from_u128(0x5e6c858f_0e22_4760_9afe_ea3317b67173);
    known_folder(&PROFILE, 0)
}

fn known_folder(folder: &GUID, flags: u32) -> io::Result<PathBuf> {
    let mut result = std::ptr::null_mut();
    // The known folder API allocates the NUL-terminated result with the COM task allocator.
    let status = unsafe { SHGetKnownFolderPath(folder, flags, std::ptr::null_mut(), &mut result) };
    let path = if status >= 0 && !result.is_null() {
        let units = unsafe {
            let length = (0..).find(|&index| *result.add(index) == 0).unwrap();
            std::slice::from_raw_parts(result, length)
        };
        Ok(PathBuf::from(OsString::from_wide(units)))
    } else {
        Err(io::Error::other(format!(
            "Known folder lookup returned HRESULT {status:#x}"
        )))
    };
    unsafe { CoTaskMemFree(result.cast()) };
    path
}

pub(super) fn windows_directory() -> io::Result<PathBuf> {
    let mut buffer = vec![0; 32768];
    let size = unsafe { GetSystemWindowsDirectoryW(buffer.as_mut_ptr(), buffer.len() as u32) };
    if size == 0 {
        return Err(io::Error::last_os_error());
    }
    if size as usize >= buffer.len() {
        return Err(io::Error::other("Windows directory path is too long"));
    }
    Ok(OsString::from_wide(&buffer[..size as usize]).into())
}

pub(super) struct PinnedPath {
    path: PathBuf,
    // Deny deletion of every named component, and writes to the executable, while in use.
    _handles: Vec<File>,
}

impl PinnedPath {
    pub fn directory(path: &Path) -> io::Result<Self> {
        Self::open(path, true)
    }

    pub fn executable(path: &Path) -> io::Result<Self> {
        Self::open(path, false)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn file(&self) -> &File {
        self._handles.last().expect("pinned path has a handle")
    }

    fn open(path: &Path, directory: bool) -> io::Result<Self> {
        const DRIVE_FIXED: u32 = 3;
        let mut components = path.components().peekable();
        let Some(Component::Prefix(prefix)) = components.next() else {
            return Err(invalid("expected an absolute drive path"));
        };
        // Windows may report the executable with a verbatim drive prefix.
        let drive = match prefix.kind() {
            Prefix::Disk(letter) | Prefix::VerbatimDisk(letter) => letter,
            _ => return Err(invalid("network and device paths are unsupported")),
        };
        if components.next() != Some(Component::RootDir) {
            return Err(invalid("expected a rooted drive path"));
        }
        let mut checked = PathBuf::from(format!("{}:\\", char::from(drive)));
        if unsafe { GetDriveTypeW(wide(checked.as_os_str()).as_ptr()) } != DRIVE_FIXED {
            return Err(invalid("expected a local fixed drive"));
        }
        let mut handles = vec![open_component(&checked, true)?];
        if components.peek().is_none() && !directory {
            return Err(invalid("expected an executable file"));
        }
        while let Some(component) = components.next() {
            let Component::Normal(name) = component else {
                return Err(invalid("relative components are unsupported"));
            };
            let units: Vec<_> = name.encode_wide().collect();
            if units.iter().any(|unit| matches!(*unit, 0..=31 | 58))
                || matches!(units.last(), Some(32 | 46))
            {
                return Err(invalid("ambiguous Windows path component"));
            }
            checked.push(name);
            handles.push(open_component(
                &checked,
                components.peek().is_some() || directory,
            )?);
        }
        Ok(Self {
            path: checked,
            _handles: handles,
        })
    }
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

fn open_component(path: &Path, directory: bool) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS);
    if directory {
        options
            .access_mode(FILE_READ_ATTRIBUTES)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE);
    } else {
        options.read(true).share_mode(FILE_SHARE_READ);
    }
    let handle = options.open(path)?;
    let metadata = handle.metadata()?;
    if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(invalid("reparse points are unsupported"));
    }
    if (directory && !metadata.is_dir()) || (!directory && !metadata.is_file()) {
        return Err(invalid("unexpected path type"));
    }
    Ok(handle)
}

pub(super) struct Scratch {
    path: PathBuf,
    _parent: PinnedPath,
}

impl Scratch {
    pub fn new() -> io::Result<Self> {
        let parent = PinnedPath::directory(&env::temp_dir())?;
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(io::Error::other)?;
        let path = parent.path().join(format!(
            "aide-desktop-{}-{}",
            std::process::id(),
            time.as_nanos()
        ));
        fs::create_dir(&path)?;
        Ok(Self {
            path,
            _parent: parent,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // This exact directory was created exclusively by this host on a pinned parent.
        if let Err(error) = fs::remove_dir_all(&self.path)
            && error.kind() != io::ErrorKind::NotFound
        {
            eprintln!("aide-desktop: NATIVE_SESSION_CLEANUP_FAILED: {error}");
        }
    }
}
