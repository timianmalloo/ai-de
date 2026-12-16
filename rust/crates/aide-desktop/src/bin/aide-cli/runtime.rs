use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs::{self, File, Metadata};
use std::hash::{DefaultHasher, Hasher};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus};
use std::time::SystemTime;

/// Owns one direct local child. Configure inherited or caller-owned stdio on the command.
/// Launch the worker itself when Stop must end its work; descendants are outside this handle.
pub struct Job {
    child: Child,
}

impl Job {
    pub fn spawn(command: &mut Command) -> io::Result<Self> {
        Ok(Self {
            child: command.spawn()?,
        })
    }

    pub fn poll(&mut self) -> io::Result<Option<ExitStatus>> {
        // Child retains the status after try_wait or wait has observed exit.
        self.child.try_wait()
    }

    pub fn stop(&mut self) -> io::Result<ExitStatus> {
        self.stop_with(Child::kill, Child::wait)
    }

    fn stop_with(
        &mut self,
        kill: impl FnOnce(&mut Child) -> io::Result<()>,
        wait: impl FnOnce(&mut Child) -> io::Result<ExitStatus>,
    ) -> io::Result<ExitStatus> {
        if let Some(status) = self.poll()? {
            return Ok(status);
        }
        match kill(&mut self.child) {
            Ok(()) => wait(&mut self.child),
            // Natural exit can win the race with kill. Return success only with a status.
            Err(error) => self.poll()?.ok_or(error),
        }
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        // Drop cannot report an error. Call stop explicitly when a receipt is required.
        let _ = self.stop();
    }
}

// simplify: cap synchronous local scans; larger workspaces need a separately budgeted
// watcher with rescan and overflow recovery before these limits can be raised.
const MAX_DEPTH: usize = 64;
const MAX_ENTRIES: usize = 32_768;
const MAX_BYTES: u64 = 256 * 1024 * 1024;

pub(super) fn has_dotnet_project(entries: &[fs::DirEntry]) -> io::Result<bool> {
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

pub(super) fn excluded_directory(name: &OsStr, dotnet_project: bool) -> bool {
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

#[derive(PartialEq, Eq)]
enum Entry {
    Directory,
    File {
        len: u64,
        modified: SystemTime,
        fingerprint: u64,
    },
}

/// Compares snapshots of the selected local tree. Skips Git metadata, generated
/// directories, links, reparse points and special files. Changes between polls can
/// coalesce. An unsuccessful scan keeps the last successful snapshot.
pub struct Watcher {
    root: PathBuf,
    snapshot: BTreeMap<PathBuf, Entry>,
}

impl Watcher {
    pub fn new(root: &Path) -> io::Result<Self> {
        // Make the binding independent of subsequent working-directory changes.
        // Do not canonicalize the selection, which would resolve links in its path.
        let root = std::path::absolute(root)?.components().collect::<PathBuf>();
        let snapshot = scan(&root)?;
        Ok(Self { root, snapshot })
    }

    pub fn changes(&mut self) -> io::Result<Vec<PathBuf>> {
        let next = scan(&self.root)?;
        let mut changed: Vec<_> = self
            .snapshot
            .iter()
            .filter(|(path, entry)| next.get(*path) != Some(*entry))
            .map(|(path, _)| path.clone())
            .chain(
                next.keys()
                    .filter(|path| !self.snapshot.contains_key(*path))
                    .cloned(),
            )
            .collect();
        changed.sort_unstable();
        self.snapshot = next;
        Ok(changed)
    }
}

struct Scan {
    entries: BTreeMap<PathBuf, Entry>,
    entries_left: usize,
    bytes_left: u64,
}

fn scan(root: &Path) -> io::Result<BTreeMap<PathBuf, Entry>> {
    let mut parents: Vec<_> = root.ancestors().skip(1).filter(|p| p.has_root()).collect();
    parents.reverse();
    let _parents = parents
        .into_iter()
        .map(hold_directory)
        .collect::<io::Result<Vec<_>>>()?;
    let mut scan = Scan {
        entries: BTreeMap::new(),
        entries_left: MAX_ENTRIES,
        bytes_left: MAX_BYTES,
    };
    scan.walk(root, Path::new(""), 0)?;
    Ok(scan.entries)
}

impl Scan {
    fn walk(&mut self, path: &Path, relative: &Path, depth: usize) -> io::Result<()> {
        if depth > MAX_DEPTH {
            return Err(limit_error("depth", MAX_DEPTH as u64, path));
        }
        let _directory = hold_directory(path)?;
        if super::store::state_directory(path)? {
            return Ok(());
        }
        let entries = fs::read_dir(path)?
            .take(self.entries_left + 1)
            .collect::<io::Result<Vec<_>>>()?;
        self.entries_left = self
            .entries_left
            .checked_sub(entries.len())
            .ok_or_else(|| limit_error("entry", MAX_ENTRIES as u64, path))?;
        let dotnet_project = has_dotnet_project(&entries)?;
        for entry in entries {
            let name = entry.file_name();
            if name.eq_ignore_ascii_case(".git") {
                continue;
            }

            let path = entry.path();
            let metadata = fs::symlink_metadata(&path)?;
            if is_link(&metadata) {
                continue;
            }

            let relative = relative.join(&name);
            if metadata.is_dir() {
                if excluded_directory(&name, dotnet_project) {
                    continue;
                }
                self.walk(&path, &relative, depth + 1)?;
                self.entries.insert(relative, Entry::Directory);
            } else if metadata.is_file() {
                let file = read_fingerprint(&path, &mut self.bytes_left)?;
                self.entries.insert(relative, file);
            }
        }
        Ok(())
    }
}

fn limit_error(limit: &str, maximum: u64, path: &Path) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!(
            "watcher {limit} limit ({maximum}) exceeded at {}",
            path.display()
        ),
    )
}

fn is_link(metadata: &Metadata) -> bool {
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
fn windows_open() -> fs::OpenOptions {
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
fn hold_directory(path: &Path) -> io::Result<File> {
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
fn hold_directory(path: &Path) -> io::Result<()> {
    // The portable scanner is for cooperative local edits. std has no portable
    // directory-relative open that can confine an adversarial path-swap race.
    require_directory(path, &fs::symlink_metadata(path)?)
}

fn open_file(path: &Path) -> io::Result<File> {
    #[cfg(windows)]
    {
        windows_open().read(true).open(path)
    }
    #[cfg(not(windows))]
    {
        File::open(path)
    }
}

fn read_fingerprint(path: &Path, bytes_left: &mut u64) -> io::Result<Entry> {
    let mut file = open_file(path)?;
    let before = file.metadata()?;
    if !before.is_file() || is_link(&before) {
        return Err(changed_during_scan(path));
    }
    let len = before.len();
    let modified = before.modified()?;
    *bytes_left = bytes_left
        .checked_sub(len)
        .ok_or_else(|| limit_error("byte", MAX_BYTES, path))?;

    let mut hasher = DefaultHasher::new();
    let mut buffer = [0; 16 * 1024];
    let mut remaining = len;
    while remaining > 0 {
        let count = remaining.min(buffer.len() as u64) as usize;
        file.read_exact(&mut buffer[..count])?;
        hasher.write(&buffer[..count]);
        remaining -= count as u64;
    }

    let grew = file.read(&mut buffer[..1])? != 0;
    let after = file.metadata()?;
    let current = fs::symlink_metadata(path)?;
    if grew
        || is_link(&current)
        || !current.is_file()
        || current.len() != len
        || current.modified()? != modified
        || after.len() != len
        || after.modified()? != modified
    {
        return Err(changed_during_scan(path));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if (before.dev(), before.ino()) != (current.dev(), current.ino()) {
            return Err(changed_during_scan(path));
        }
    }
    Ok(Entry::File {
        len,
        modified,
        fingerprint: hasher.finish(),
    })
}

fn changed_during_scan(path: &Path) -> io::Error {
    io::Error::new(
        io::ErrorKind::WouldBlock,
        format!("file changed during watcher scan: {}", path.display()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Stdio;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{Duration, Instant};

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let base = fs::canonicalize(std::env::temp_dir()).unwrap();
            loop {
                let candidate = base.join(format!(
                    "aide-runtime-{}-{}",
                    std::process::id(),
                    NEXT.fetch_add(1, Ordering::Relaxed)
                ));
                match fs::create_dir(&candidate) {
                    Ok(()) => return Self(candidate),
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                    Err(error) => panic!("create runtime test directory: {error}"),
                }
            }
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    // The test binary is also the fixture, so a Job always owns the exact process under test.
    fn fixture(mode: &str) -> Command {
        let (_, module) = module_path!().split_once("::").unwrap();
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args([
                "--exact",
                &format!("{module}::fixture_child"),
                "--nocapture",
            ])
            .env("AIDE_RUNTIME_TEST_CHILD", mode)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        command
    }

    #[test]
    fn fixture_child() {
        match std::env::var("AIDE_RUNTIME_TEST_CHILD").as_deref() {
            Ok("hold") => {
                println!("ready");
                std::thread::sleep(Duration::from_secs(30));
            }
            Ok("exit") => std::process::exit(23),
            _ => {}
        }
    }

    #[test]
    fn stop_observes_exit_twice_and_leaves_unrelated_child_alive() {
        let mut owned = Job::spawn(&mut fixture("hold")).unwrap();
        let mut unrelated = Job::spawn(&mut fixture("hold")).unwrap();
        assert_eq!(owned.poll().unwrap(), None);
        assert_eq!(unrelated.poll().unwrap(), None);

        let stopped = owned.stop().unwrap();
        assert!(!stopped.success());
        assert_eq!(owned.poll().unwrap(), Some(stopped));
        assert_eq!(owned.stop().unwrap(), stopped);
        assert_eq!(unrelated.poll().unwrap(), None);
        unrelated.stop().unwrap();
    }

    #[test]
    fn stop_preserves_an_observed_natural_exit() {
        let mut job = Job::spawn(&mut fixture("exit")).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        let status = loop {
            if let Some(status) = job.poll().unwrap() {
                break status;
            }
            assert!(Instant::now() < deadline, "fixture never exited");
            std::thread::sleep(Duration::from_millis(10));
        };
        assert_eq!(status.code(), Some(23));
        assert_eq!(job.stop().unwrap(), status);
    }

    #[test]
    fn launch_error_does_not_create_a_job() {
        let temp = TempDir::new();
        let mut command = Command::new(temp.0.join("no-such-executable"));
        assert!(matches!(Job::spawn(&mut command), Err(e) if e.kind() == io::ErrorKind::NotFound));
    }

    #[test]
    fn stop_propagates_uncertainty_and_can_be_retried() {
        let mut job = Job::spawn(&mut fixture("hold")).unwrap();
        let kill_error = job
            .stop_with(
                |_| {
                    Err(io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        "kill refused",
                    ))
                },
                |_| panic!("must not wait after a failed kill of a running child"),
            )
            .unwrap_err();
        assert_eq!(kill_error.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(job.poll().unwrap(), None);

        let wait_error = job
            .stop_with(Child::kill, |_| {
                Err(io::Error::new(
                    io::ErrorKind::Interrupted,
                    "status unavailable",
                ))
            })
            .unwrap_err();
        assert_eq!(wait_error.kind(), io::ErrorKind::Interrupted);
        let status = job.stop().unwrap();
        assert_eq!(job.poll().unwrap(), Some(status));
    }

    #[test]
    fn drop_closes_an_owned_childs_stdout() {
        use std::io::BufRead;

        let (reader, writer) = io::pipe().unwrap();
        let mut command = fixture("hold");
        command.stdout(writer);
        let job = Job::spawn(&mut command).unwrap();
        drop(command);

        let (send, receive) = std::sync::mpsc::channel();
        let observer = std::thread::spawn(move || {
            let mut reader = io::BufReader::new(reader);
            let mut line = String::new();
            while reader.read_line(&mut line).unwrap() != 0 {
                if line.trim() == "ready" {
                    send.send("ready").unwrap();
                }
                line.clear();
            }
            let _ = send.send("closed");
        });
        assert_eq!(
            receive.recv_timeout(Duration::from_secs(5)).unwrap(),
            "ready"
        );
        drop(job);
        assert_eq!(
            receive.recv_timeout(Duration::from_secs(5)).unwrap(),
            "closed"
        );
        observer.join().unwrap();
    }

    fn paths(names: &[&str]) -> Vec<PathBuf> {
        names.iter().map(PathBuf::from).collect()
    }

    #[test]
    fn watcher_reports_sorted_create_edit_rename_and_delete() {
        let temp = TempDir::new();
        let root = &temp.0;
        fs::create_dir(root.join("src")).unwrap();
        fs::write(root.join("src/z"), b"previous").unwrap();
        let mut watcher = Watcher::new(root).unwrap();
        assert!(watcher.changes().unwrap().is_empty());

        fs::write(root.join("src/z"), b"edited").unwrap();
        fs::write(root.join("a"), b"new").unwrap();
        fs::create_dir(root.join("empty")).unwrap();
        assert_eq!(watcher.changes().unwrap(), paths(&["a", "empty", "src/z"]));

        fs::rename(root.join("src/z"), root.join("src/b")).unwrap();
        fs::remove_file(root.join("a")).unwrap();
        fs::remove_dir(root.join("empty")).unwrap();
        assert_eq!(
            watcher.changes().unwrap(),
            paths(&["a", "empty", "src/b", "src/z"])
        );
        assert!(watcher.changes().unwrap().is_empty());
    }

    #[test]
    fn watcher_skips_generated_directories_and_reports_source_bin_edits() {
        let temp = TempDir::new();
        let root = &temp.0;
        let build_dirs = [
            "docs/proof/factory-evolution/Bin/Debug/net10.0",
            "docs/proof/factory-evolution/OBJ/Debug/net10.0",
            "rust/target/debug",
            "web/node_modules/package",
            "artifacts/test-results",
            "web/test-results",
            "tests/TestResults",
            "graphify-out",
        ];
        for dir in build_dirs {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        fs::write(
            root.join("docs/proof/factory-evolution/Probe.csproj"),
            b"<Project/>",
        )
        .unwrap();
        File::create(root.join(build_dirs[0]).join("generated.dll"))
            .unwrap()
            .set_len(MAX_BYTES + 1)
            .unwrap();
        fs::create_dir_all(root.join("src/bin")).unwrap();
        fs::write(root.join("src/bin/main.rs"), b"before").unwrap();

        let mut watcher = Watcher::new(root).unwrap();
        for dir in build_dirs {
            fs::write(root.join(dir).join("rebuild.log"), b"build output").unwrap();
        }
        fs::write(root.join("src/bin/main.rs"), b"edited source").unwrap();
        assert_eq!(watcher.changes().unwrap(), paths(&["src/bin/main.rs"]));
        assert!(watcher.changes().unwrap().is_empty());
    }

    #[test]
    fn watcher_detects_same_size_and_mtime_and_restart_starts_fresh() {
        let temp = TempDir::new();
        let path = temp.0.join("file");
        fs::write(&path, b"first").unwrap();
        let stamp = fs::metadata(&path).unwrap().modified().unwrap();
        let mut watcher = Watcher::new(&temp.0).unwrap();

        fs::write(&path, b"other").unwrap();
        fs::OpenOptions::new()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(stamp)
            .unwrap();
        assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), stamp);
        assert_eq!(fs::metadata(&path).unwrap().len(), 5);
        let mut restarted = Watcher::new(&temp.0).unwrap();
        assert_eq!(watcher.changes().unwrap(), paths(&["file"]));
        assert!(restarted.changes().unwrap().is_empty());
        fs::remove_file(&path).unwrap();
        assert_eq!(restarted.changes().unwrap(), paths(&["file"]));
    }

    #[test]
    fn watcher_preserves_baseline_when_the_root_is_unavailable() {
        let temp = TempDir::new();
        let root = temp.0.join("root");
        let moved = temp.0.join("moved");
        fs::create_dir(&root).unwrap();
        fs::write(root.join("old"), b"before").unwrap();
        let mut watcher = Watcher::new(&root).unwrap();

        fs::rename(&root, &moved).unwrap();
        assert_eq!(
            watcher.changes().unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        fs::remove_file(moved.join("old")).unwrap();
        fs::write(moved.join("new"), b"after").unwrap();
        fs::rename(&moved, &root).unwrap();
        assert_eq!(watcher.changes().unwrap(), paths(&["new", "old"]));
    }

    #[test]
    fn watcher_discloses_overflow_without_advancing_the_baseline() {
        let temp = TempDir::new();
        let mut watcher = Watcher::new(&temp.0).unwrap();
        fs::write(temp.0.join("a"), b"new").unwrap();
        let mut deep = temp.0.join("z");
        fs::create_dir(&deep).unwrap();
        for _ in 0..=MAX_DEPTH {
            deep.push("d");
            fs::create_dir(&deep).unwrap();
        }
        let error = watcher.changes().unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert!(error.to_string().contains("depth limit"));
        fs::remove_dir_all(temp.0.join("z")).unwrap();

        let oversized = temp.0.join("z");
        File::create(&oversized)
            .unwrap()
            .set_len(MAX_BYTES + 1)
            .unwrap();
        let error = watcher.changes().unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert!(error.to_string().contains("byte limit"));
        fs::remove_file(&oversized).unwrap();
        assert_eq!(watcher.changes().unwrap(), paths(&["a"]));
    }

    #[cfg(any(unix, windows))]
    #[test]
    fn watcher_does_not_cross_selected_scope_or_follow_directory_links() {
        let temp = TempDir::new();
        let root = temp.0.join("root");
        let outside = temp.0.join("outside");
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(outside.join("nested")).unwrap();
        fs::write(outside.join("nested/secret"), b"outside").unwrap();

        let link = root.join("link");
        #[cfg(unix)]
        std::os::unix::fs::symlink(&outside, &link).unwrap();
        #[cfg(windows)]
        {
            // Directory junctions work without elevation or Developer Mode.
            let output = Command::new("powershell.exe")
                .args([
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    "New-Item -ErrorAction Stop -ItemType Junction -Path $env:AIDE_TEST_LINK -Target $env:AIDE_TEST_TARGET | Out-Null",
                ])
                .env("AIDE_TEST_LINK", &link)
                .env("AIDE_TEST_TARGET", &outside)
                .output()
                .unwrap();
            assert!(output.status.success(), "{output:?}");
        }
        assert!(Watcher::new(&link).is_err());
        assert!(Watcher::new(&link.join("nested")).is_err());

        fs::create_dir(root.join(".git")).unwrap();
        let mut watcher = Watcher::new(&root).unwrap();
        fs::write(outside.join("nested/secret"), b"changed").unwrap();
        fs::write(temp.0.join("sibling"), b"changed").unwrap();
        fs::write(root.join(".git/index"), b"changed").unwrap();
        fs::write(root.join("inside"), b"tracked").unwrap();
        assert_eq!(watcher.changes().unwrap(), paths(&["inside"]));

        // A directory replaced by a link loses its old descendants from the snapshot.
        let real = root.join("real");
        fs::create_dir(&real).unwrap();
        fs::write(real.join("old"), b"inside").unwrap();
        assert_eq!(watcher.changes().unwrap(), paths(&["real", "real/old"]));
        fs::remove_dir_all(&real).unwrap();
        fs::rename(&link, &real).unwrap();
        assert_eq!(watcher.changes().unwrap(), paths(&["real", "real/old"]));
    }

    #[cfg(windows)]
    #[test]
    fn scan_pins_open_directories_against_replacement() {
        let temp = TempDir::new();
        let directory = temp.0.join("root");
        let moved = temp.0.join("moved");
        fs::create_dir(&directory).unwrap();
        let guard = hold_directory(&directory).unwrap();
        assert!(fs::rename(&directory, &moved).is_err());
        assert!(directory.is_dir());
        drop(guard);
        fs::rename(&directory, &moved).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn watcher_rejects_an_open_writer_and_keeps_its_baseline() {
        let temp = TempDir::new();
        let path = temp.0.join("file");
        fs::write(&path, b"old").unwrap();
        let mut watcher = Watcher::new(&temp.0).unwrap();

        let mut writer = fs::OpenOptions::new().write(true).open(&path).unwrap();
        use std::io::Write;
        writer.write_all(b"new").unwrap();
        fs::write(temp.0.join("created"), b"new").unwrap();
        assert!(watcher.changes().is_err());
        drop(writer);
        assert_eq!(watcher.changes().unwrap(), paths(&["created", "file"]));
    }
}
