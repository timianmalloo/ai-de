//! Disposable local development store. Not a legacy-store reader or migration.
//!
//! Grain: one immutable identity/text fact in acceptance order. The identity is
//! unique; equal retries are no-ops and conflicting retries refuse. Strings are
//! exact UTF-8, with no normalization or delimiter interpretation.
//!
//! A persistent lock inode fences cooperating writers for the Store's lifetime.
//! Each frame is synced before a no-clobber hard link, then a synced commit
//! count is atomically replaced. That count is the transaction commit boundary.
//! Uncommitted staging bytes are discarded only after all committed frames
//! validate. A published frame is never repaired, skipped, or rewritten.
//!
//! Scope: trusted disposable directory, local filesystem with hard links and OS
//! locks. CRC detects accidental damage, not deliberate checksum forgery. Process
//! crash recovery is tested; power-loss/media-loss recovery is not qualified.
//! Windows std has no portable directory-fsync contract. Never delete the lock
//! file or move the directory while open. After an I/O failure, drop and reopen:
//! the last attempted append can have committed without an acknowledgment.

use std::borrow::Cow;
use std::collections::HashSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

const LOCK: &str = "store.lock";

/// A lock marker reserves the whole directory, including partially committed
/// records. Detect it without trying to read bytes held by another writer.
pub(super) fn state_directory(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path.join(LOCK)) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}
const PENDING: &str = "pending";
const HEAD: &str = "head";
const HEAD_PENDING: &str = "head.pending";
const MARKER: &[u8] = b"AIDE-LOCAL-STORE-1\n";
const ENTRY_MARKER: &[u8] = b"AIDE-ENTRY-STORE-1\n";

enum StoreType<'a> {
    Notes,
    Entries(&'a Path),
}

impl StoreType<'_> {
    fn marker(&self) -> Cow<'static, [u8]> {
        let Self::Entries(workspace) = self else {
            return Cow::Borrowed(MARKER);
        };
        let mut marker = ENTRY_MARKER.to_vec();
        // Compare the complete canonical path in its native representation.
        // Platform tags keep the two encodings distinct across copied stores.
        #[cfg(windows)]
        {
            use std::os::windows::ffi::OsStrExt;
            marker.extend_from_slice(b"windows-utf16le\n");
            marker.extend(
                workspace
                    .as_os_str()
                    .encode_wide()
                    .flat_map(u16::to_le_bytes),
            );
        }
        #[cfg(not(windows))]
        {
            marker.extend_from_slice(std::env::consts::OS.as_bytes());
            marker.push(b'\n');
            marker.extend_from_slice(workspace.as_os_str().as_encoded_bytes());
        }
        Cow::Owned(marker)
    }
}
const MAGIC: &[u8; 8] = b"AIDEST01";

pub struct Store {
    dir: PathBuf,
    _lock: File,
    records: Vec<(String, String)>,
    failed: bool,
}

impl Store {
    pub fn open(dir: &Path) -> io::Result<Self> {
        Self::open_with(dir, StoreType::Notes, |_| Ok(())).map(|(store, ())| store)
    }

    pub(super) fn open_entries<T>(
        dir: &Path,
        canonical_workspace: &Path,
        replay: impl FnOnce(&[(String, String)]) -> io::Result<T>,
    ) -> io::Result<(Self, T)> {
        Self::open_with(dir, StoreType::Entries(canonical_workspace), replay)
    }

    fn open_with<T>(
        dir: &Path,
        store_type: StoreType<'_>,
        replay: impl FnOnce(&[(String, String)]) -> io::Result<T>,
    ) -> io::Result<(Self, T)> {
        let started = Instant::now();
        let result = Self::open_inner(dir, &store_type.marker(), replay);
        report(
            "open",
            started,
            result.as_ref().ok().map(|(store, _)| store.records.len()),
            0,
            &result,
        );
        result
    }

    fn open_inner<T>(
        dir: &Path,
        expected_marker: &[u8],
        replay: impl FnOnce(&[(String, String)]) -> io::Result<T>,
    ) -> io::Result<(Self, T)> {
        match fs::symlink_metadata(dir) {
            Ok(m) if !m.file_type().is_dir() => return Err(corrupt("STORE_DIRECTORY")),
            Ok(_) => (),
            Err(e) if e.kind() == io::ErrorKind::NotFound => fs::create_dir_all(dir)?,
            Err(e) => return Err(e),
        }
        let before = inventory(dir)?;
        let lock_path = dir.join(LOCK);
        if !lock_path.try_exists()? && !before.is_empty() {
            return Err(corrupt("STORE_MISSING_MARKER"));
        }
        let (mut lock, created) = match OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&lock_path)
        {
            Ok(file) => (file, true),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (
                OpenOptions::new().read(true).write(true).open(&lock_path)?,
                false,
            ),
            Err(e) => return Err(e),
        };
        lock.try_lock()?;
        if created {
            lock.write_all(expected_marker)?;
            lock.sync_all()?;
            sync_directory(dir)?;
            write_head(dir, 0)?;
        } else {
            let mut marker = Vec::new();
            (&mut lock)
                .take(expected_marker.len() as u64 + 1)
                .read_to_end(&mut marker)?;
            if marker != expected_marker {
                let wrong_workspace =
                    marker.starts_with(ENTRY_MARKER) && expected_marker.starts_with(ENTRY_MARKER);
                return Err(corrupt(if wrong_workspace {
                    "STORE_WORKSPACE"
                } else {
                    "STORE_MARKER"
                }));
            }
        }
        // Re-scan under the lock: a former owner could have published after the
        // preflight inventory and before we acquired writer exclusion.
        let names = inventory(dir)?;
        let head = fs::read(dir.join(HEAD)).map_err(|e| {
            if e.kind() == io::ErrorKind::NotFound {
                corrupt("STORE_MISSING_HEAD")
            } else {
                e
            }
        })?;
        if head.len() != 20
            || &head[..8] != b"AIDEHEAD"
            || crc32(&head[..16]) != u32::from_le_bytes(head[16..].try_into().unwrap())
        {
            return Err(corrupt("STORE_HEAD"));
        }
        let committed = usize::try_from(u64::from_le_bytes(head[8..16].try_into().unwrap()))
            .map_err(|_| corrupt("STORE_HEAD_COUNT"))?;
        let mut records = Vec::new();
        let mut ids = HashSet::new();
        for name in names.iter().filter(|name| name.ends_with(".rec")) {
            let ordinal = records.len() as u64;
            if *name != record_name(ordinal) {
                return Err(corrupt("STORE_SEQUENCE"));
            }
            let pair = decode(&fs::read(dir.join(name))?, ordinal)?;
            if !ids.insert(pair.0.clone()) {
                return Err(corrupt("STORE_DUPLICATE_ID"));
            }
            records.push(pair);
        }
        if records.len() < committed || records.len().saturating_sub(committed) > 1 {
            return Err(corrupt("STORE_HEAD_COUNT"));
        }
        // Validate the caller's committed payloads while the same lock is held
        // and before any recovery can discard files.
        let view = replay(&records[..committed])?;
        // One fully synced record can have been linked before the commit-count
        // replacement. It is uncommitted, unlike any record below the count.
        if records.len() > committed {
            fs::remove_file(dir.join(record_name(committed as u64)))?;
            records.pop();
        }
        for pending in [PENDING, HEAD_PENDING] {
            if names.iter().any(|name| name == pending) {
                fs::remove_file(dir.join(pending))?;
            }
        }
        sync_directory(dir)?;
        Ok((
            Self {
                dir: dir.to_owned(),
                _lock: lock,
                records,
                failed: false,
            },
            view,
        ))
    }

    pub fn append(&mut self, id: &str, text: &str) -> io::Result<()> {
        let started = Instant::now();
        let result = self.append_inner(id, text);
        report(
            "append",
            started,
            Some(self.records.len()),
            id.len().saturating_add(text.len()),
            &result,
        );
        result
    }

    fn append_inner(&mut self, id: &str, text: &str) -> io::Result<()> {
        if self.failed {
            return Err(io::Error::other("STORE_REOPEN_REQUIRED"));
        }
        // simplify: linear lookup for a disposable development session; add an
        // index if measured append lookup cost exceeds the workbench budget.
        if let Some((_, old)) = self.records.iter().find(|(existing, _)| existing == id) {
            return if old == text {
                Ok(())
            } else {
                Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "STORE_ID_CONFLICT",
                ))
            };
        }
        let ordinal = self.records.len() as u64;
        let bytes = encode(ordinal, id, text);
        let result: io::Result<()> = (|| {
            let pending = self.dir.join(PENDING);
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&pending)?;
            #[cfg(test)]
            checkpoint("created");
            file.write_all(&bytes[..bytes.len() / 2])?;
            #[cfg(test)]
            checkpoint("partial");
            file.write_all(&bytes[bytes.len() / 2..])?;
            #[cfg(test)]
            checkpoint("written");
            file.sync_all()?;
            drop(file);
            #[cfg(test)]
            checkpoint("synced");
            // Unlike rename, hard_link refuses an existing destination. The
            // record becomes visible as one complete frame, never a partial file.
            fs::hard_link(&pending, self.dir.join(record_name(ordinal)))?;
            #[cfg(test)]
            checkpoint("linked");
            sync_directory(&self.dir)?;
            write_head(&self.dir, ordinal + 1)?;
            #[cfg(test)]
            checkpoint("published");
            sync_directory(&self.dir)?;
            fs::remove_file(&pending)?;
            sync_directory(&self.dir)?;
            #[cfg(test)]
            checkpoint("cleaned");
            Ok(())
        })();
        if result.is_err() {
            self.failed = true;
        }
        result?;
        self.records.push((id.to_owned(), text.to_owned()));
        Ok(())
    }

    pub fn records(&self) -> &[(String, String)] {
        &self.records
    }
}

fn corrupt(code: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, code)
}

fn record_name(ordinal: u64) -> String {
    format!("{ordinal:020}.rec")
}

fn inventory(dir: &Path) -> io::Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            return Err(corrupt("STORE_ENTRY_TYPE"));
        }
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| corrupt("STORE_ENTRY_NAME"))?;
        if ![LOCK, PENDING, HEAD, HEAD_PENDING].contains(&name.as_str()) {
            let ordinal = name
                .strip_suffix(".rec")
                .and_then(|n| n.parse::<u64>().ok())
                .ok_or_else(|| corrupt("STORE_UNKNOWN_ENTRY"))?;
            if record_name(ordinal) != name {
                return Err(corrupt("STORE_ENTRY_NAME"));
            }
        }
        names.push(name);
    }
    names.sort();
    Ok(names)
}

// Format v1: magic[8], ordinal/u64 LE, id byte length/u64 LE, text byte
// length/u64 LE, exact id bytes, exact text bytes, CRC-32/ISO-HDLC over all prior
// bytes/u32 LE. Exact length is mandatory; no trailing data or implicit defaults.
fn encode(ordinal: u64, id: &str, text: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(MAGIC);
    for n in [ordinal, id.len() as u64, text.len() as u64] {
        bytes.extend_from_slice(&n.to_le_bytes());
    }
    bytes.extend_from_slice(id.as_bytes());
    bytes.extend_from_slice(text.as_bytes());
    bytes.extend_from_slice(&crc32(&bytes).to_le_bytes());
    bytes
}

fn decode(bytes: &[u8], ordinal: u64) -> io::Result<(String, String)> {
    if bytes.len() < 36 || &bytes[..8] != MAGIC {
        return Err(corrupt("STORE_FRAME"));
    }
    let word = |offset| u64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap());
    if word(8) != ordinal {
        return Err(corrupt("STORE_ORDINAL"));
    }
    let id_len = usize::try_from(word(16)).map_err(|_| corrupt("STORE_LENGTH"))?;
    let text_len = usize::try_from(word(24)).map_err(|_| corrupt("STORE_LENGTH"))?;
    let split = 32usize
        .checked_add(id_len)
        .ok_or_else(|| corrupt("STORE_LENGTH"))?;
    let end = split
        .checked_add(text_len)
        .ok_or_else(|| corrupt("STORE_LENGTH"))?;
    if end.checked_add(4) != Some(bytes.len()) {
        return Err(corrupt("STORE_LENGTH"));
    }
    if crc32(&bytes[..end]) != u32::from_le_bytes(bytes[end..].try_into().unwrap()) {
        return Err(corrupt("STORE_CHECKSUM"));
    }
    let string = |part: &[u8]| {
        std::str::from_utf8(part)
            .map(str::to_owned)
            .map_err(|_| corrupt("STORE_UTF8"))
    };
    Ok((string(&bytes[32..split])?, string(&bytes[split..end])?))
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0u32;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb88320 & 0u32.wrapping_sub(crc & 1));
        }
    }
    !crc
}

fn sync_directory(dir: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        File::open(dir)?.sync_all()?;
    }
    #[cfg(not(unix))]
    {
        let _ = dir;
    }
    Ok(())
}

fn write_head(dir: &Path, count: u64) -> io::Result<()> {
    let mut bytes = b"AIDEHEAD".to_vec();
    bytes.extend_from_slice(&count.to_le_bytes());
    bytes.extend_from_slice(&crc32(&bytes).to_le_bytes());
    let pending = dir.join(HEAD_PENDING);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&pending)?;
    file.write_all(&bytes[..8])?;
    #[cfg(test)]
    checkpoint("head_partial");
    file.write_all(&bytes[8..])?;
    file.sync_all()?;
    drop(file);
    #[cfg(test)]
    checkpoint("head_synced");
    fs::rename(&pending, dir.join(HEAD))?;
    sync_directory(dir)
}

fn report<T>(
    operation: &str,
    started: Instant,
    records: Option<usize>,
    bytes: usize,
    result: &io::Result<T>,
) {
    eprintln!(
        "event=store.{operation} elapsed_us={} records={records:?} input_bytes={bytes} outcome={:?}",
        started.elapsed().as_micros(),
        result.as_ref().map(|_| ()).map_err(io::Error::kind)
    );
}

#[cfg(test)]
fn checkpoint(point: &str) {
    if std::env::var("AIDE_STORE_CUTPOINT").as_deref() == Ok(point) {
        let root = PathBuf::from(std::env::var_os("AIDE_STORE_CHILD_ROOT").unwrap());
        fs::write(root.join("ready"), point).unwrap();
        let mut byte = [0];
        io::stdin().read_exact(&mut byte).unwrap();
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;
    use std::path::PathBuf;
    use std::process::{Child, Command, Stdio};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{Duration, Instant};

    pub(crate) struct Temp(PathBuf);

    impl Temp {
        pub(crate) fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            loop {
                let path = std::env::temp_dir().join(format!(
                    "aide-store-test-{}-{}",
                    std::process::id(),
                    NEXT.fetch_add(1, Ordering::Relaxed)
                ));
                match fs::create_dir(&path) {
                    Ok(()) => return Self(path),
                    Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                    Err(e) => panic!("create private test directory: {e}"),
                }
            }
        }

        pub(crate) fn path(&self) -> &Path {
            &self.0
        }

        pub(crate) fn data(&self) -> PathBuf {
            self.path().join("data")
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    fn open_error(path: &Path) -> io::Error {
        match Store::open(path) {
            Ok(_) => panic!("unexpectedly opened invalid or busy store"),
            Err(e) => e,
        }
    }

    fn record_paths(path: &Path) -> Vec<PathBuf> {
        let mut paths: Vec<_> = fs::read_dir(path)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "rec"))
            .collect();
        paths.sort();
        paths
    }

    #[test]
    fn open_empty_reopens_empty() {
        let temp = Temp::new();
        assert!(Store::open(&temp.data()).unwrap().records().is_empty());
        assert!(Store::open(&temp.data()).unwrap().records().is_empty());
    }

    #[test]
    fn append_preserves_order_and_arbitrary_unicode_after_reopen() {
        let temp = Temp::new();
        let expected: Vec<(String, String)> = vec![
            ("z\0\n🙂".into(), "\0\r\n\t\\\"|é e\u{301} 漢字 🦀".into()),
            ("".into(), "".into()),
            ("a".into(), "\u{202e}\u{feff}".into()),
        ];
        let mut store = Store::open(&temp.data()).unwrap();
        for (id, text) in &expected {
            store.append(id, text).unwrap();
        }
        assert_eq!(store.records(), expected);
        drop(store);
        assert_eq!(Store::open(&temp.data()).unwrap().records(), expected);
    }

    #[test]
    fn append_same_id_and_text_is_idempotent_across_reopen() {
        let temp = Temp::new();
        let mut store = Store::open(&temp.data()).unwrap();
        store.append("one", "original").unwrap();
        store.append("one", "original").unwrap();
        assert_eq!(store.records().len(), 1);
        drop(store);
        let before = record_paths(&temp.data());
        let mut store = Store::open(&temp.data()).unwrap();
        store.append("one", "original").unwrap();
        assert_eq!(store.records(), &[("one".into(), "original".into())]);
        assert_eq!(record_paths(&temp.data()), before);
    }

    #[test]
    fn append_conflicting_id_refuses_without_changing_history() {
        let temp = Temp::new();
        let mut store = Store::open(&temp.data()).unwrap();
        store.append("one", "original").unwrap();
        assert_eq!(
            store.append("one", "replacement").unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        store.append("two", "second").unwrap();
        drop(store);
        assert_eq!(
            Store::open(&temp.data()).unwrap().records(),
            &[
                ("one".into(), "original".into()),
                ("two".into(), "second".into())
            ]
        );
    }

    #[test]
    fn open_second_handle_refuses_until_owner_drops() {
        let temp = Temp::new();
        let store = Store::open(&temp.data()).unwrap();
        assert_eq!(open_error(&temp.data()).kind(), io::ErrorKind::WouldBlock);
        drop(store);
        assert!(Store::open(&temp.data()).unwrap().records().is_empty());
    }

    #[test]
    fn open_unknown_directory_preserves_legacy_bytes() {
        let temp = Temp::new();
        fs::create_dir(temp.data()).unwrap();
        let legacy = temp.data().join("legacy.db");
        fs::write(&legacy, b"do not touch").unwrap();
        assert_eq!(open_error(&temp.data()).kind(), io::ErrorKind::InvalidData);
        assert_eq!(fs::read(legacy).unwrap(), b"do not touch");
        assert_eq!(fs::read_dir(temp.data()).unwrap().count(), 1);
    }

    #[test]
    fn open_corrupt_record_refuses_and_preserves_bytes() {
        let temp = Temp::new();
        let mut store = Store::open(&temp.data()).unwrap();
        store.append("one", "value").unwrap();
        drop(store);
        let path = record_paths(&temp.data()).remove(0);
        let original = fs::read(&path).unwrap();
        // Every single-byte mutation must be detected, including data and metadata.
        for index in 0..original.len() {
            let mut corrupt = original.clone();
            corrupt[index] ^= 1;
            fs::write(&path, &corrupt).unwrap();
            assert_eq!(
                open_error(&temp.data()).kind(),
                io::ErrorKind::InvalidData,
                "byte {index}"
            );
            assert_eq!(fs::read(&path).unwrap(), corrupt);
        }
        fs::write(&path, original).unwrap();
        assert_eq!(Store::open(&temp.data()).unwrap().records().len(), 1);
    }

    #[test]
    fn open_truncated_or_extended_record_refuses() {
        let temp = Temp::new();
        let mut store = Store::open(&temp.data()).unwrap();
        store.append("one", "value").unwrap();
        drop(store);
        let path = record_paths(&temp.data()).remove(0);
        let original = fs::read(&path).unwrap();
        for len in 0..original.len() {
            fs::write(&path, &original[..len]).unwrap();
            assert_eq!(
                open_error(&temp.data()).kind(),
                io::ErrorKind::InvalidData,
                "length {len}"
            );
        }
        let mut extra = original;
        extra.push(0);
        fs::write(&path, extra).unwrap();
        assert_eq!(open_error(&temp.data()).kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn open_missing_middle_record_refuses() {
        let temp = Temp::new();
        let mut store = Store::open(&temp.data()).unwrap();
        for id in ["z", "y", "x"] {
            store.append(id, id).unwrap();
        }
        drop(store);
        fs::remove_file(&record_paths(&temp.data())[1]).unwrap();
        assert_eq!(open_error(&temp.data()).kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn open_missing_final_record_refuses_instead_of_losing_history() {
        let temp = Temp::new();
        let mut store = Store::open(&temp.data()).unwrap();
        store.append("one", "acknowledged").unwrap();
        store.append("two", "also acknowledged").unwrap();
        drop(store);
        fs::remove_file(record_paths(&temp.data()).last().unwrap()).unwrap();
        assert_eq!(open_error(&temp.data()).kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn open_all_records_deleted_refuses() {
        let temp = Temp::new();
        let mut store = Store::open(&temp.data()).unwrap();
        store.append("one", "acknowledged").unwrap();
        drop(store);
        fs::remove_file(&record_paths(&temp.data())[0]).unwrap();
        assert_eq!(open_error(&temp.data()).kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn open_damaged_or_missing_commit_count_refuses_without_cleanup() {
        let temp = Temp::new();
        let mut store = Store::open(&temp.data()).unwrap();
        store.append("one", "acknowledged").unwrap();
        drop(store);
        let path = temp.data().join(HEAD);
        let valid = fs::read(&path).unwrap();
        fs::write(temp.data().join(PENDING), b"must retain on refusal").unwrap();
        for index in 0..valid.len() {
            let mut invalid = valid.clone();
            invalid[index] ^= 1;
            fs::write(&path, invalid).unwrap();
            assert_eq!(open_error(&temp.data()).kind(), io::ErrorKind::InvalidData);
            assert!(temp.data().join(PENDING).exists());
        }
        for len in 0..valid.len() {
            fs::write(&path, &valid[..len]).unwrap();
            assert_eq!(open_error(&temp.data()).kind(), io::ErrorKind::InvalidData);
        }
        let mut extended = valid;
        extended.push(0);
        fs::write(&path, extended).unwrap();
        assert_eq!(open_error(&temp.data()).kind(), io::ErrorKind::InvalidData);
        fs::remove_file(&path).unwrap();
        assert_eq!(open_error(&temp.data()).kind(), io::ErrorKind::InvalidData);
        assert!(temp.data().join(PENDING).exists());
    }

    #[test]
    fn append_unicode_scalar_property_roundtrips_without_normalization() {
        let temp = Temp::new();
        let text: String = (0..=0x10ffff)
            .step_by(97)
            .filter_map(char::from_u32)
            .collect();
        let mut store = Store::open(&temp.data()).unwrap();
        for index in 0..32 {
            let id = format!("{index}\0{}", char::from_u32(index * 997).unwrap());
            store.append(&id, &text).unwrap();
            store.append(&id, &text).unwrap();
        }
        let expected = store.records().to_vec();
        drop(store);
        assert_eq!(Store::open(&temp.data()).unwrap().records(), expected);
    }

    #[test]
    fn open_invalid_frames_refuse_even_with_correct_checksums() {
        let temp = Temp::new();
        drop(Store::open(&temp.data()).unwrap());
        let path = temp.data().join(record_name(0));
        let frame = encode(0, "i", "t");
        // Exact format fixture is independent of encode/decode roundtripping.
        assert_eq!(
            &frame[..34],
            b"AIDEST01\0\0\0\0\0\0\0\0\x01\0\0\0\0\0\0\0\x01\0\0\0\0\0\0\0it"
        );
        assert_eq!(crc32(b"123456789"), 0xcbf43926);
        for (offset, replacement) in [
            (0, b'Z'),
            (8, 1),
            (16, 255),
            (24, 255),
            (32, 255),
            (33, 255),
        ] {
            let mut invalid = frame.clone();
            invalid[offset] = replacement;
            let end = invalid.len() - 4;
            let checksum = crc32(&invalid[..end]);
            invalid[end..].copy_from_slice(&checksum.to_le_bytes());
            fs::write(&path, invalid).unwrap();
            assert_eq!(
                open_error(&temp.data()).kind(),
                io::ErrorKind::InvalidData,
                "offset {offset}"
            );
        }
        let mut overflow = frame;
        overflow[16..24].fill(255);
        fs::write(path, overflow).unwrap();
        assert_eq!(open_error(&temp.data()).kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn open_duplicate_identity_frames_refuse() {
        let temp = Temp::new();
        let mut store = Store::open(&temp.data()).unwrap();
        store.append("id", "original").unwrap();
        drop(store);
        fs::write(
            temp.data().join(record_name(1)),
            encode(1, "id", "original"),
        )
        .unwrap();
        assert_eq!(open_error(&temp.data()).kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn open_corrupt_marker_and_missing_marker_refuse() {
        let temp = Temp::new();
        let mut store = Store::open(&temp.data()).unwrap();
        store.append("id", "original").unwrap();
        drop(store);
        fs::write(temp.data().join(LOCK), b"wrong version").unwrap();
        assert_eq!(open_error(&temp.data()).kind(), io::ErrorKind::InvalidData);
        fs::remove_file(temp.data().join(LOCK)).unwrap();
        assert_eq!(open_error(&temp.data()).kind(), io::ErrorKind::InvalidData);
        assert!(!temp.data().join(LOCK).exists());
    }

    #[test]
    fn open_pending_is_discarded_only_after_committed_frames_validate() {
        let temp = Temp::new();
        let mut store = Store::open(&temp.data()).unwrap();
        store.append("id", "original").unwrap();
        drop(store);
        let path = record_paths(&temp.data()).remove(0);
        let valid = fs::read(&path).unwrap();
        fs::write(temp.data().join(PENDING), b"torn unpublished frame").unwrap();
        fs::write(&path, b"damaged committed frame").unwrap();
        assert_eq!(open_error(&temp.data()).kind(), io::ErrorKind::InvalidData);
        assert_eq!(
            fs::read(temp.data().join(PENDING)).unwrap(),
            b"torn unpublished frame"
        );
        fs::write(&path, valid).unwrap();
        assert_eq!(Store::open(&temp.data()).unwrap().records().len(), 1);
        assert!(!temp.data().join(PENDING).exists());
    }

    #[test]
    fn append_io_failure_requires_reopen_and_never_overwrites() {
        let temp = Temp::new();
        let mut store = Store::open(&temp.data()).unwrap();
        // Simulate a destination collision after open. No-clobber publication
        // must retain these bytes, then refuse further writes on this handle.
        let path = temp.data().join(record_name(0));
        fs::write(&path, b"unexpected existing frame").unwrap();
        assert!(store.append("id", "value").is_err());
        assert_eq!(fs::read(&path).unwrap(), b"unexpected existing frame");
        assert!(store.records().is_empty());
        fs::remove_file(&path).unwrap();
        assert_eq!(
            store.append("id", "value").unwrap_err().to_string(),
            "STORE_REOPEN_REQUIRED"
        );
        drop(store);
        let mut recovered = Store::open(&temp.data()).unwrap();
        recovered.append("id", "value").unwrap();
        assert_eq!(recovered.records(), &[("id".into(), "value".into())]);
    }

    #[test]
    fn open_non_file_entries_refuse_without_removing_them() {
        let temp = Temp::new();
        drop(Store::open(&temp.data()).unwrap());
        fs::create_dir(temp.data().join(PENDING)).unwrap();
        assert_eq!(open_error(&temp.data()).kind(), io::ErrorKind::InvalidData);
        assert!(temp.data().join(PENDING).is_dir());
    }

    pub(crate) struct Process(pub(crate) Child);
    impl Drop for Process {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    fn child(temp: &Temp, mode: &str, cutpoint: &str) -> Process {
        spawn_child(temp, module_path!(), mode, cutpoint)
    }

    pub(crate) fn spawn_child(temp: &Temp, module: &str, mode: &str, cutpoint: &str) -> Process {
        let test_module = module.split_once("::").unwrap().1;
        Process(
            Command::new(std::env::current_exe().unwrap())
                .args([
                    "--ignored",
                    "--exact",
                    &format!("{test_module}::process_child"),
                    "--nocapture",
                ])
                .env("AIDE_STORE_CHILD_MODE", mode)
                .env("AIDE_STORE_CHILD_ROOT", &temp.0)
                .env("AIDE_STORE_CUTPOINT", cutpoint)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::inherit())
                .spawn()
                .unwrap(),
        )
    }

    pub(crate) fn await_ready(process: &mut Process, temp: &Temp) {
        let deadline = Instant::now() + Duration::from_secs(15);
        while !temp.0.join("ready").exists() {
            assert!(
                process.0.try_wait().unwrap().is_none(),
                "child exited before ready"
            );
            assert!(Instant::now() < deadline, "child ready timeout");
            std::thread::yield_now();
        }
    }

    #[test]
    fn open_competing_process_refuses_then_recovers_after_kill() {
        let temp = Temp::new();
        let mut process = child(&temp, "hold", "");
        await_ready(&mut process, &temp);
        assert_eq!(open_error(&temp.data()).kind(), io::ErrorKind::WouldBlock);
        process.0.kill().unwrap();
        assert!(!process.0.wait().unwrap().success());
        let mut store = Store::open(&temp.data()).unwrap();
        assert_eq!(store.records(), &[("child".into(), "committed".into())]);
        store.append("parent", "after crash").unwrap();
        drop(store);
        assert_eq!(Store::open(&temp.data()).unwrap().records().len(), 2);
    }

    fn successful_exit(process: &mut Process) {
        let deadline = Instant::now() + Duration::from_secs(15);
        loop {
            if let Some(status) = process.0.try_wait().unwrap() {
                assert!(status.success(), "child failed: {status}");
                return;
            }
            assert!(Instant::now() < deadline, "child exit timeout");
            std::thread::yield_now();
        }
    }

    #[test]
    fn open_two_independent_processes_cannot_both_write() {
        let temp = Temp::new();
        let mut owner = child(&temp, "hold", "");
        await_ready(&mut owner, &temp);
        let mut competitor = child(&temp, "expect_busy", "");
        successful_exit(&mut competitor);
        owner.0.stdin.as_mut().unwrap().write_all(b"x").unwrap();
        successful_exit(&mut owner);
        assert_eq!(
            Store::open(&temp.data()).unwrap().records(),
            &[("child".into(), "committed".into())]
        );
    }

    #[test]
    fn append_process_crash_at_each_cutpoint_recovers_atomic_history() {
        for point in [
            "created",
            "partial",
            "written",
            "synced",
            "linked",
            "head_partial",
            "head_synced",
            "published",
            "cleaned",
        ] {
            let temp = Temp::new();
            let mut base = Store::open(&temp.data()).unwrap();
            base.append("base", "previous acknowledged record").unwrap();
            drop(base);
            let mut process = child(&temp, "crash", point);
            await_ready(&mut process, &temp);
            assert_eq!(open_error(&temp.data()).kind(), io::ErrorKind::WouldBlock);
            process.0.kill().unwrap();
            assert!(!process.0.wait().unwrap().success());
            let mut recovered = Store::open(&temp.data()).unwrap();
            let committed = matches!(point, "published" | "cleaned");
            let mut expected = vec![("base".into(), "previous acknowledged record".into())];
            if committed {
                expected.push(("child".into(), "committed".into()));
            }
            assert_eq!(recovered.records(), expected, "cutpoint {point}");
            recovered.append("child", "committed").unwrap();
            assert_eq!(recovered.records().len(), 2, "retry after {point}");
            drop(recovered);
            assert_eq!(Store::open(&temp.data()).unwrap().records().len(), 2);
            assert!(!temp.data().join(PENDING).exists());
        }
    }

    #[test]
    #[ignore = "independent-process helper, invoked explicitly by parent tests"]
    fn process_child() {
        let root = PathBuf::from(std::env::var_os("AIDE_STORE_CHILD_ROOT").unwrap());
        if std::env::var("AIDE_STORE_CHILD_MODE").as_deref() == Ok("expect_busy") {
            assert_eq!(
                open_error(&root.join("data")).kind(),
                io::ErrorKind::WouldBlock
            );
            return;
        }
        let mut store = Store::open(&root.join("data")).unwrap();
        store.append("child", "committed").unwrap();
        fs::write(root.join("ready"), b"ready").unwrap();
        io::stdout().flush().unwrap();
        let mut byte = [0];
        std::io::Read::read_exact(&mut io::stdin(), &mut byte).unwrap();
    }
}
