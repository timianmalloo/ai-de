//! AC-L01: deliberate copies of immutable entry snapshots, never journal deletion.
//! One export is one entry at its recorded workspace identity. It is historical,
//! not a fresh repository assessment. Clear authority is held by an open handle
//! in this session, never inferred from an imported file or its JSON fields.
use super::entries::{EntryKind, EntryStore};
use aide_desktop::scan_scope;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Component, Path, PathBuf},
    time::Instant,
};

const LIMIT: u64 = 1024 * 1024;
const POLICY: &str = "Local policy: immutable entries and journals retained; no automatic expiry. Export scope: selected entry text, obligation, origin and recorded workspace only; notebook revisions, attempts and other history are not included. Clear scope: unchanged local export copies created in this session only. Journals, governed repository history and provider data are never cleared. Provider retention: unknown. Exports remain until explicitly cleared; after restart inspect copies, but deletion authority is not restored.";
const HELP: &str = "retention status\nretention export ID PATH [confirm]\nretention inspect PATH\nretention clear PATH [confirm]\nPaths may be quoted. Export and clear without confirm show a preview. Inspect is detached, read-only historical inspection, not import or current validation. Limits: 1 MiB per export, 32 authorized copies per session; clear is supported on Windows only.";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    format: String,
    workspace: String,
    id: u64,
    purpose: String,
    text: String,
    obligation: Option<String>,
    origin: Option<u64>,
}
struct Copy {
    file: File,
    bytes: Vec<u8>,
}
pub struct Retention {
    copies: HashMap<PathBuf, Copy>,
}
fn error(code: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, code)
}

fn safe_text(bytes: &[u8]) -> io::Result<()> {
    let s = std::str::from_utf8(bytes).map_err(|_| error("RETENTION_FORMAT"))?;
    let lower = s.to_ascii_lowercase();
    if aide_core::privacy::contains_sensitive(bytes) || lower.contains("[redacted]") {
        return Err(error("RETENTION_SENSITIVE"));
    }
    if ["[private]", "[stale]"].iter().any(|m| lower.contains(m)) {
        return Err(error("RETENTION_SCOPE"));
    }
    if s.chars()
        .any(|c| c.is_control() && c != '\n' && c != '\r' && c != '\t')
    {
        return Err(error("RETENTION_FORMAT"));
    }
    Ok(())
}

fn public(dir: &Path) -> io::Result<()> {
    scan_scope::require_public_directory(dir).map_err(|_| error("RETENTION_SCOPE"))?;
    for ancestor in dir.ancestors() {
        for marker in [".private", ".aide-private", ".stale", ".aide-stale"] {
            match fs::symlink_metadata(ancestor.join(marker)) {
                Err(e) if e.kind() == io::ErrorKind::NotFound => (),
                _ => return Err(error("RETENTION_SCOPE")),
            }
        }
    }
    Ok(())
}
// Keep the original path's ancestor handles until the effect completes. On
// Windows these handles deny directory rename/write sharing (including junction
// replacement). Clear also retains the exact exported file handle.
#[cfg(windows)]
type DirectoryGuards = Vec<File>;
#[cfg(not(windows))]
type DirectoryGuards = ();
fn path(text: &str) -> io::Result<(PathBuf, DirectoryGuards)> {
    safe_text(text.as_bytes())?;
    let p = Path::new(text);
    if p.components()
        .any(|c| matches!(c, Component::ParentDir | Component::CurDir))
        || p.file_name().is_none()
    {
        return Err(error("RETENTION_PATH"));
    }
    let absolute = std::path::absolute(p)?;
    let parent = absolute.parent().ok_or_else(|| error("RETENTION_PATH"))?;
    public(parent)?;
    #[cfg(windows)]
    let guards = parent
        .ancestors()
        .map(scan_scope::hold_directory)
        .collect::<io::Result<Vec<_>>>()?;
    #[cfg(not(windows))]
    let guards = ();
    public(parent)?;
    let parent = parent.canonicalize()?;
    // Ancestors must be real public directories; no symlink/junction traversal.
    let result = parent.join(absolute.file_name().unwrap());
    if let Ok(m) = fs::symlink_metadata(&result) {
        if scan_scope::is_link(&m) || !m.is_file() {
            return Err(error("RETENTION_PATH"));
        }
    }
    Ok((result, guards))
}
fn read(file: &mut File) -> io::Result<Vec<u8>> {
    if file.metadata()?.len() > LIMIT {
        return Err(error("RETENTION_LIMIT"));
    }
    file.seek(SeekFrom::Start(0))?;
    let mut bytes = Vec::new();
    file.take(LIMIT + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > LIMIT {
        return Err(error("RETENTION_LIMIT"));
    }
    Ok(bytes)
}
fn validate(bytes: &[u8]) -> io::Result<Snapshot> {
    safe_text(bytes)?;
    let s: Snapshot = serde_json::from_slice(bytes).map_err(|_| error("RETENTION_FORMAT"))?;
    if s.format != "aide-entry-export-v1"
        || s.id == 0
        || s.workspace.is_empty()
        || s.text.trim().is_empty()
        || !matches!(s.purpose.as_str(), "work" | "investigation")
        || (s.purpose == "work" && s.obligation.as_deref().is_none_or(|v| v.trim().is_empty()))
        || (s.purpose == "investigation" && (s.origin.is_some() || s.obligation.is_some()))
    {
        return Err(error("RETENTION_FORMAT"));
    }
    // JSON escape sequences must not bypass the content policy.
    for value in [&s.workspace, &s.text, &s.purpose]
        .into_iter()
        .chain(s.obligation.iter())
    {
        safe_text(value.as_bytes())?;
    }
    Ok(s)
}

impl Retention {
    pub fn new() -> Self {
        Self {
            copies: HashMap::new(),
        }
    }
    pub fn handle(
        &mut self,
        entries: Option<&EntryStore>,
        args: &str,
        out: &mut dyn Write,
    ) -> io::Result<()> {
        let start = Instant::now();
        let result = self.command(entries, args, out);
        eprintln!(
            "event=retention.command elapsed_us={} outcome={}",
            start.elapsed().as_micros(),
            if result.is_ok() {
                "ok"
            } else {
                "refused_or_failed"
            }
        );
        result
    }
    fn command(
        &mut self,
        entries: Option<&EntryStore>,
        args: &str,
        out: &mut dyn Write,
    ) -> io::Result<()> {
        if args.len() > 16 * 1024 {
            return Err(error("RETENTION_ARGUMENTS"));
        }
        if args.trim().is_empty() {
            return writeln!(out, "{HELP}\n{POLICY}");
        }
        let words = super::command_line::parse(args).map_err(|_| error("RETENTION_ARGUMENTS"))?;
        let w: Vec<&str> = words.iter().map(String::as_str).collect();
        match w.as_slice() {
            [] | ["help"] => writeln!(out, "{HELP}\n{POLICY}"),
            ["status"] => {
                writeln!(
                    out,
                    "{POLICY}\nAuthorized local copies: {}",
                    self.copies.len()
                )?;
                let mut paths: Vec<_> = self.copies.keys().collect();
                paths.sort();
                for path in paths {
                    public(path.parent().ok_or_else(|| error("RETENTION_PATH"))?)?;
                    writeln!(out, "Local export: {}", path.display())?;
                }
                if let Some(store) = entries {
                    public(store.workspace())?;
                    safe_text(store.workspace().to_string_lossy().as_bytes())?;
                    writeln!(
                        out,
                        "Recorded workspace: {}\nRetained entries: {}",
                        store.workspace().display(),
                        store.all().len()
                    )?;
                } else {
                    writeln!(
                        out,
                        "Entry history unavailable; detached inspect remains available."
                    )?;
                }
                Ok(())
            }
            ["export", id, target] | ["export", id, target, "confirm"] => {
                let store = entries.ok_or_else(|| error("RETENTION_ENTRIES_UNAVAILABLE"))?;
                public(store.workspace())?;
                let id: u64 = id.parse().map_err(|_| error("RETENTION_ID"))?;
                let entry = store
                    .get(id)
                    .ok_or_else(|| error("RETENTION_ENTRY_NOT_FOUND"))?;
                let (target, _guards) = path(target)?;
                let s = Snapshot {
                    format: "aide-entry-export-v1".into(),
                    workspace: store.workspace().to_string_lossy().into_owned(),
                    id,
                    purpose: match entry.kind {
                        EntryKind::Work => "work",
                        EntryKind::Investigation => "investigation",
                    }
                    .into(),
                    text: entry.text.clone(),
                    obligation: entry.obligation.clone(),
                    origin: entry.origin,
                };
                let bytes = serde_json::to_vec_pretty(&s).map_err(|_| error("RETENTION_FORMAT"))?;
                if bytes.len() as u64 > LIMIT {
                    return Err(error("RETENTION_LIMIT"));
                }
                validate(&bytes)?;
                writeln!(
                    out,
                    "Preview export entry {id} to {} ({} bytes).\n{POLICY}",
                    target.display(),
                    bytes.len()
                )?;
                if w.len() == 3 {
                    return Ok(());
                }
                if self.copies.len() >= 32 {
                    return Err(error("RETENTION_SESSION_COPY_LIMIT"));
                }
                let mut options = fs::OpenOptions::new();
                options.read(true).write(true).create_new(true);
                #[cfg(windows)]
                {
                    use std::os::windows::fs::OpenOptionsExt;
                    options
                        .access_mode(0x80000000 | 0x40000000 | 0x00010000)
                        .share_mode(1);
                }
                let mut file = options.open(&target)?;
                file.write_all(&bytes)?;
                file.sync_all()?;
                self.copies.insert(target.clone(), Copy { file, bytes });
                writeln!(
                    out,
                    "Exported historical entry {id} to {}",
                    target.display()
                )
            }
            ["inspect", source] => {
                let (source, _guards) = path(source)?;
                let s = validate(&read(&mut File::open(source)?)?)?;
                // Original workspace need not exist. Surviving ancestors still
                // enforce private/stale markers before disclosing its identity.
                public(Path::new(&s.workspace))?;
                writeln!(
                    out,
                    "Historical {} {} at recorded workspace {}\nOriginal workspace currentness: not validated. Copy provenance: not authenticated. Read-only export; no restore or dispatch.\n{}\nObligation: {}\nOrigin: {:?}\n{POLICY}",
                    s.purpose,
                    s.id,
                    s.workspace,
                    s.text,
                    s.obligation.as_deref().unwrap_or("none"),
                    s.origin
                )
            }
            ["clear", target] | ["clear", target, "confirm"] => {
                let (target, _guards) = path(target)?;
                let copy = self
                    .copies
                    .get_mut(&target)
                    .ok_or_else(|| error("RETENTION_NOT_AUTHORIZED"))?;
                if read(&mut copy.file)? != copy.bytes {
                    return Err(error("RETENTION_COPY_CHANGED"));
                }
                writeln!(
                    out,
                    "Preview clear local export copy {}\n{POLICY}",
                    target.display()
                )?;
                if w.len() == 2 {
                    return Ok(());
                }
                #[cfg(windows)]
                {
                    use std::os::windows::io::AsRawHandle;
                    use windows_sys::Win32::Storage::FileSystem::{
                        FILE_DISPOSITION_INFO, FileDispositionInfo, SetFileInformationByHandle,
                    };
                    let disposition = FILE_DISPOSITION_INFO { DeleteFile: true };
                    // SAFETY: this retained handle was created by this session
                    // with DELETE access, no write/delete sharing. Delete exactly
                    // that object, never resolve the user path for deletion.
                    if unsafe {
                        SetFileInformationByHandle(
                            copy.file.as_raw_handle() as _,
                            FileDispositionInfo,
                            &disposition as *const _ as _,
                            std::mem::size_of_val(&disposition) as u32,
                        )
                    } == 0
                    {
                        return Err(io::Error::last_os_error());
                    }
                }
                #[cfg(not(windows))]
                return Err(error("RETENTION_CLEAR_UNSUPPORTED"));
                #[cfg(windows)]
                {
                    self.copies.remove(&target);
                    writeln!(out, "Cleared local export copy; immutable history remains.")
                }
            }
            _ => Err(error("RETENTION_ARGUMENTS")),
        }
    }
}
