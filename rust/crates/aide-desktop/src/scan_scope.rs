//! Filesystem scope rules shared by the CLI watcher and source inspector.

use std::ffi::OsStr;
#[cfg(windows)]
use std::fs::File;
use std::fs::{self, Metadata};
use std::io;
use std::path::Path;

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
