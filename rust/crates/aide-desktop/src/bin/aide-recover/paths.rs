use crate::Result;
use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{self, ErrorKind};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::os::windows::io::AsRawHandle;
use std::path::{Component, Path, PathBuf, Prefix};
use windows_sys::Win32::Storage::FileSystem::{
    BY_HANDLE_FILE_INFORMATION, FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS,
    FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ, FILE_SHARE_WRITE, GetDriveTypeW,
    GetFileInformationByHandle, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
};

pub const LEGACY: &str = "legacy.db";
pub const PENDING: &str = "pending.db";
pub const RECOVERY: &str = "recovery.db";

pub struct Root {
    path: PathBuf,
    _directory: File,
    _lease: File,
}

impl Root {
    pub fn lock(path: &Path) -> Result<Self> {
        let original = disk_path(path)?;
        let temp = std::env::temp_dir();
        let canonical_temp = temp.canonicalize().map_err(|_| "UNSAFE_PATH")?;
        let temp = disk_path(&canonical_temp)?;
        let (Some(parent), Some(name)) = (original.parent(), original.file_name()) else {
            return Err("UNSAFE_PATH");
        };
        let name = name.to_str().ok_or("UNSAFE_PATH")?;
        if !name.strip_prefix("aide-recovery-").is_some_and(|suffix| {
            !suffix.is_empty()
                && suffix.len() <= 80
                && suffix
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'-')
        }) {
            return Err("UNSAFE_PATH");
        }

        // Check the spelling supplied by the caller before canonicalization can hide junctions.
        for ancestor in original.ancestors() {
            let metadata = fs::symlink_metadata(ancestor).map_err(|_| "UNSAFE_PATH")?;
            if !metadata.is_dir() || reparse(&metadata) {
                return Err("UNSAFE_PATH");
            }
        }
        let canonical_parent = parent.canonicalize().map_err(|_| "UNSAFE_PATH")?;
        if disk_path(&canonical_parent)? != temp {
            return Err("UNSAFE_PATH");
        }
        let path = temp.join(name);
        // Hold an open directory handle without FILE_SHARE_DELETE for the duration of the command.
        let directory = OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
            .open(&path)
            .map_err(|_| "UNSAFE_PATH")?;
        let metadata = directory.metadata().map_err(|_| "UNSAFE_PATH")?;
        if !metadata.is_dir() || reparse(&metadata) {
            return Err("UNSAFE_PATH");
        }

        // This stable inode is never replaced. Windows releases the OS lock on process exit.
        let lock_path = path.join("recovery.lock");
        exists_plain(&lock_path)?;
        let lease = open_file(&lock_path, FILE_SHARE_READ | FILE_SHARE_WRITE, true, true)?;
        lease.try_lock().map_err(|error| match error {
            std::fs::TryLockError::WouldBlock => "WRITER_BUSY",
            std::fs::TryLockError::Error(_) => "LOCK_FAILED",
        })?;
        Ok(Self {
            path,
            _directory: directory,
            _lease: lease,
        })
    }

    pub fn file(&self, leaf: &str) -> PathBuf {
        self.path.join(leaf)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn source(&self) -> Result<File> {
        self.no_sidecars(LEGACY)?;
        let path = self.file(LEGACY);
        if !exists_plain(&path)? {
            return Err("SOURCE_MISSING");
        }
        // A live writable Windows handle conflicts with this share mode. Copy from this
        // handle, so the bytes cannot change and the file cannot be renamed during import.
        open_file(&path, FILE_SHARE_READ, false, false)
    }

    pub fn managed(&self) -> Result<File> {
        self.no_sidecars(RECOVERY)?;
        let path = self.file(RECOVERY);
        if !exists_plain(&path)? {
            return Err("COPY_MISSING");
        }
        open_file(&path, FILE_SHARE_READ, false, false)
    }

    pub fn no_sidecars(&self, db: &str) -> Result<()> {
        for suffix in ["-wal", "-shm", "-journal"] {
            if exists_plain(&self.file(&format!("{db}{suffix}")))? {
                return Err("SIDECAR");
            }
        }
        Ok(())
    }

    pub fn clean_pending(&self) -> Result<()> {
        // Only these unpublished staging names are eligible for automatic cleanup.
        for leaf in [
            "pending.db-wal",
            "pending.db-shm",
            "pending.db-journal",
            PENDING,
        ] {
            let path = self.file(leaf);
            if exists_plain(&path)? {
                drop(open_file(&path, FILE_SHARE_READ, false, false)?);
                fs::remove_file(&path).map_err(|_| "STAGING_CLEANUP_FAILED")?;
            }
        }
        Ok(())
    }

    pub fn publish(&self, replace: bool) -> Result<()> {
        let source = wide(&self.file(PENDING));
        let dest = wide(&self.file(RECOVERY));
        // Same-directory publication. The first import uses no replacement.
        // WRITE_THROUGH requests persistence before reply.
        let flags = if replace {
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH
        } else {
            MOVEFILE_WRITE_THROUGH
        };
        let moved = unsafe { MoveFileExW(source.as_ptr(), dest.as_ptr(), flags) };
        if moved == 0 {
            return Err("PUBLISH_FAILED");
        }
        Ok(())
    }
}

pub fn exists_plain(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(m) if m.is_file() && !reparse(&m) => Ok(true),
        Ok(_) => Err("UNSAFE_PATH"),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(_) => Err("FILE_ACCESS_FAILED"),
    }
}

fn disk_path(path: &Path) -> Result<PathBuf> {
    let mut components = path.components();
    let disk = match components.next() {
        Some(Component::Prefix(prefix)) => match prefix.kind() {
            Prefix::Disk(disk) | Prefix::VerbatimDisk(disk) => disk,
            _ => return Err("UNSAFE_PATH"),
        },
        _ => return Err("UNSAFE_PATH"),
    };
    if components.next() != Some(Component::RootDir) {
        return Err("UNSAFE_PATH");
    }
    let drive = PathBuf::from(format!("{}:\\", char::from(disk)));
    // GetDriveTypeW's fixed-drive value. Refuse redirected, remote and removable roots.
    const DRIVE_FIXED: u32 = 3;
    if unsafe { GetDriveTypeW(wide(&drive).as_ptr()) } != DRIVE_FIXED {
        return Err("UNSAFE_PATH");
    }
    let mut result = drive;
    for component in components {
        match component {
            Component::Normal(part)
                if part.to_str().is_some_and(|part| {
                    !part.ends_with(['.', ' ']) && !part.contains([':', '\\', '/', '\0'])
                }) =>
            {
                result.push(part)
            }
            _ => return Err("UNSAFE_PATH"),
        }
    }
    Ok(result)
}

fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain([0]).collect()
}

fn reparse(metadata: &Metadata) -> bool {
    metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

fn open_file(path: &Path, share: u32, writable: bool, create: bool) -> Result<File> {
    let file = OpenOptions::new()
        .read(true)
        .write(writable)
        .create(create)
        .share_mode(share)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
        .map_err(|error| match error.raw_os_error() {
            Some(32 | 33) => "FILE_BUSY",
            _ => "FILE_ACCESS_FAILED",
        })?;
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // Use the opened handle rather than a separate path lookup to check links.
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } == 0 {
        return Err("FILE_ACCESS_FAILED");
    }
    if info.nNumberOfLinks != 1 || reparse(&file.metadata().map_err(|_| "FILE_ACCESS_FAILED")?) {
        return Err("UNSAFE_PATH");
    }
    Ok(file)
}

const MAX_COPY_BYTES: u64 = 1024 * 1024 * 1024;

pub fn copy_closed(source: &mut File, path: &Path) -> Result<(File, String)> {
    use sha2::{Digest, Sha256};
    use std::io::{Read, Write};

    // Bound the offline rehearsal before allocating disk space.
    let length = source.metadata().map_err(|_| "FILE_ACCESS_FAILED")?.len();
    if !(100..=MAX_COPY_BYTES).contains(&length) {
        return Err("INVALID_SOURCE_SIZE");
    }
    // Pin the newly created staging file through validation and SQLite writes. The SQLite
    // Windows VFS shares read/write but this handle denies rename or deletion.
    let mut target = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .open(path)
        .map_err(|_| "STAGING_CREATE_FAILED")?;
    let mut digest = Sha256::new();
    let mut trailing = [0_u8; 1];
    let copied = io::copy(
        &mut source.take(length),
        &mut HashingWriter {
            file: &mut target,
            digest: &mut digest,
        },
    )
    .map_err(|_| "COPY_FAILED")?;
    if copied != length || source.read(&mut trailing).map_err(|_| "COPY_FAILED")? != 0 {
        return Err("SOURCE_CHANGED");
    }
    target
        .flush()
        .and_then(|_| target.sync_all())
        .map_err(|_| "COPY_FAILED")?;
    let _ = writeln!(
        io::stderr().lock(),
        r#"{{"event":"recovery_copy","bytes":{copied}}}"#
    );
    Ok((target, format!("{:x}", digest.finalize())))
}

pub fn sync_staged(staged: &File) -> Result<()> {
    if staged.metadata().map_err(|_| "COMMIT_FAILED")?.len() > MAX_COPY_BYTES {
        return Err("COPY_LIMIT");
    }
    staged.sync_all().map_err(|_| "COMMIT_FAILED")
}

struct HashingWriter<'a> {
    file: &'a mut File,
    digest: &'a mut sha2::Sha256,
}

impl io::Write for HashingWriter<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        use sha2::Digest;
        let count = self.file.write(bytes)?;
        self.digest.update(&bytes[..count]);
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}
