//! Filesystem scope rules shared by the CLI watcher and source inspector.

use std::ffi::OsStr;
#[cfg(windows)]
use std::fs::File;
use std::fs::{self, Metadata};
use std::io;
use std::path::Path;

/// A selected directory does not override a private ancestor. Recheck on each
/// operation, including reusing an attachment opened while it was public.
pub fn require_public_directory(path: &Path) -> io::Result<()> {
    let absolute = std::path::absolute(path)?;
    let denied = || io::Error::new(io::ErrorKind::PermissionDenied, "private state directory");
    #[cfg(windows)]
    {
        use std::path::{Component, Prefix};
        let Some(Component::Prefix(prefix)) = absolute.components().next() else {
            return Err(denied());
        };
        let (Prefix::Disk(drive) | Prefix::VerbatimDisk(drive)) = prefix.kind() else {
            return Err(denied());
        };
        let root = [u16::from(drive), b':' as u16, b'\\' as u16, 0];
        // SAFETY: the local drive prefix is a NUL-terminated UTF-16 root.
        if unsafe { windows_sys::Win32::Storage::FileSystem::GetDriveTypeW(root.as_ptr()) } != 3 {
            return Err(denied());
        }
    }
    let parts: Vec<_> = absolute.ancestors().filter(|p| p.has_root()).collect();
    for dir in parts.into_iter().rev() {
        match fs::symlink_metadata(dir) {
            Ok(meta) if !meta.is_dir() || is_link(&meta) => return Err(denied()),
            Ok(_) => {}
            // A deleted path has no more descendants. Its surviving ancestors
            // still had to be public before its name could be disclosed.
            Err(error) if error.kind() == io::ErrorKind::NotFound => break,
            Err(_) => return Err(denied()),
        }
        match fs::symlink_metadata(dir.join("store.lock")) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            _ => return Err(denied()),
        }
    }
    Ok(())
}

pub fn has_dotnet_project(entries: &[fs::DirEntry]) -> io::Result<bool> {
    for entry in entries {
        let name = entry.file_name();
        if Path::new(&name).extension().is_some_and(|extension| {
            ["csproj", "fsproj", "vbproj"]
                .iter()
                .any(|kind| extension.eq_ignore_ascii_case(kind))
        }) && entry.file_type()?.is_file()
        {
            return Ok(true);
        }
    }
    Ok(false)
}

pub fn excluded_directory(name: &OsStr, dotnet_project: bool) -> bool {
    [
        ".git",
        "target",
        "node_modules",
        "artifacts",
        "test-results",
        "TestResults",
        "graphify-out",
    ]
    .iter()
    .any(|excluded| name.eq_ignore_ascii_case(excluded))
        || (dotnet_project
            && (name.eq_ignore_ascii_case("bin") || name.eq_ignore_ascii_case("obj")))
}

pub fn is_link(metadata: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;

        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
    }
    #[cfg(not(windows))]
    {
        metadata.is_symlink()
    }
}

fn require_directory(path: &Path, metadata: &Metadata) -> io::Result<()> {
    if metadata.is_dir() && !is_link(metadata) {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "watcher requires a directory without links: {}",
                path.display()
            ),
        ))
    }
}

#[cfg(windows)]
pub fn windows_open() -> fs::OpenOptions {
    use std::os::windows::fs::OpenOptionsExt;

    const FILE_SHARE_READ: u32 = 1;
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;

    let mut options = fs::OpenOptions::new();
    options
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS);
    options
}

#[cfg(windows)]
pub fn hold_directory(path: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;

    const FILE_TRAVERSE: u32 = 0x20;
    const FILE_READ_ATTRIBUTES: u32 = 0x80;

    // Inspect the reparse point itself and hold the directory against writes and
    // renames while looking up descendants. Traversal does not require listing ancestors.
    let directory = windows_open()
        .access_mode(FILE_TRAVERSE | FILE_READ_ATTRIBUTES)
        .open(path)?;
    require_directory(path, &directory.metadata()?)?;
    Ok(directory)
}

#[cfg(not(windows))]
pub fn hold_directory(path: &Path) -> io::Result<()> {
    // The portable scanner is for cooperative local edits. std has no portable
    // directory-relative open that can confine an adversarial path-swap race.
    require_directory(path, &fs::symlink_metadata(path)?)
}
