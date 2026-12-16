use aide_desktop::scan_scope::{excluded_directory, hold_directory, is_link};
use notify::{
    Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher, event::ModifyKind,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::OsStr,
    fs, io,
    path::{Component, Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
        mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError},
    },
    time::{Duration, Instant},
};

const CAPACITY: usize = 256;
const MAX_PATH_BYTES: usize = 8_192;
const MAX_PROJECT_ENTRIES: usize = 10_000;
const RETRY_DELAY: Duration = Duration::from_millis(250);
const OVERFLOW: u8 = 1;
const BACKEND_FAILED: u8 = 2;

pub struct Monitor {
    root: PathBuf,
    watch: Option<Subscription>,
    retry_at: Instant,
}

struct Subscription {
    watcher: RecommendedWatcher,
    root: PathBuf,
    identity: (u64, u64),
    inbox: Receiver<Change>,
    flags: Arc<AtomicU8>,
}

struct Change {
    path: PathBuf,
    structural: bool,
}

pub struct Notice {
    paths: BTreeSet<PathBuf>,
    status: Status,
}

enum Status {
    Changed,
    Incomplete,
    Unavailable,
    RetryFailed,
    Resumed,
}

impl Notice {
    pub fn affected(&self, scope: &Path) -> bool {
        let scope = scope.strip_prefix(".").unwrap_or(scope);
        scope.components().all(relative_component)
            && (self.stale()
                || self
                    .paths
                    .iter()
                    .any(|path| path_prefix(path, scope) || path_prefix(scope, path)))
    }

    pub fn summary(&self) -> String {
        match self.status {
            Status::Changed => format!("Workspace changed ({} path(s)).", self.paths.len()),
            Status::Incomplete => "Workspace notifications incomplete; captures are stale.".into(),
            Status::Unavailable => "Workspace monitor unavailable; retry scheduled.".into(),
            Status::RetryFailed => "Workspace monitor retry failed; retry scheduled.".into(),
            Status::Resumed => "Workspace monitor resumed; refresh captures.".into(),
        }
    }

    /// True when observation was interrupted and scope-specific invalidation is unsafe.
    pub fn stale(&self) -> bool {
        !matches!(self.status, Status::Changed)
    }

    fn status(status: Status) -> Self {
        Self {
            paths: BTreeSet::new(),
            status,
        }
    }
}

impl Monitor {
    pub fn subscribed(&self) -> bool {
        self.watch.is_some()
    }

    pub fn start(root: &Path) -> io::Result<Self> {
        if root.components().any(|part| part == Component::ParentDir) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid workspace root",
            ));
        }
        let root: PathBuf = std::path::absolute(root)?.components().collect();
        let watch = Subscription::start(&root)?;
        Ok(Self {
            root,
            watch: Some(watch),
            retry_at: Instant::now(),
        })
    }

    /// Drain a bounded batch at a command boundary. An idle watch returns None.
    /// Verify the selected directory still names the watched directory.
    pub fn poll(&mut self) -> Option<Notice> {
        let now = Instant::now();
        let Some(watch) = self.watch.as_ref() else {
            if now < self.retry_at {
                return None;
            }
            return Some(match Subscription::start(&self.root) {
                Ok(watch) => {
                    self.watch = Some(watch);
                    Notice::status(Status::Resumed)
                }
                Err(_) => {
                    self.retry_at = Instant::now() + RETRY_DELAY;
                    Notice::status(Status::RetryFailed)
                }
            });
        };

        let notice = with_selected_root(&self.root, |identity| {
            if identity != watch.identity {
                return Ok(Some(Notice::status(Status::Unavailable)));
            }
            Ok(watch.drain())
        })
        .unwrap_or_else(|_| Some(Notice::status(Status::Unavailable)));
        if notice
            .as_ref()
            .is_some_and(|notice| matches!(notice.status, Status::Unavailable))
        {
            self.watch = None;
            self.retry_at = now + RETRY_DELAY;
        }
        notice
    }
}

impl Subscription {
    fn start(root: &Path) -> io::Result<Self> {
        let (sender, inbox) = mpsc::sync_channel(CAPACITY);
        let flags = Arc::new(AtomicU8::new(0));
        let callback_flags = Arc::clone(&flags);
        let mut watcher = RecommendedWatcher::new(
            move |event| queue_event(event, &sender, &callback_flags),
            Config::default().with_follow_symlinks(false),
        )
        .map_err(|_| io::Error::other("workspace monitor could not initialize"))?;
        let identity = with_selected_root(root, |identity| {
            watcher
                .watch(root, RecursiveMode::Recursive)
                .map_err(|_| io::Error::other("workspace monitor could not watch the selection"))?;
            Ok(identity)
        })?;
        Ok(Self {
            watcher,
            root: root.to_owned(),
            identity,
            inbox,
            flags,
        })
    }

    fn drain(&self) -> Option<Notice> {
        let mut raw = BTreeMap::new();
        for _ in 0..CAPACITY {
            match self.inbox.try_recv() {
                Ok(Change { path, structural }) => {
                    *raw.entry(path).or_insert(false) |= structural;
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    return Some(Notice::status(Status::Unavailable));
                }
            }
        }
        let flags = self.flags.swap(0, Ordering::AcqRel);
        if flags & BACKEND_FAILED != 0 {
            return Some(Notice::status(Status::Unavailable));
        }
        if flags & OVERFLOW != 0 {
            return Some(Notice::status(Status::Incomplete));
        }
        let mut paths = BTreeSet::new();
        for (path, structural) in raw {
            let Ok(relative) = path.strip_prefix(&self.root) else {
                return Some(Notice::status(Status::Incomplete));
            };
            match admitted_path(&self.root, relative, structural) {
                Ok(Some(path)) => {
                    paths.insert(path);
                }
                Ok(None) => {}
                Err(_) => return Some(Notice::status(Status::Incomplete)),
            }
        }
        (!paths.is_empty()).then_some(Notice {
            paths,
            status: Status::Changed,
        })
    }
}

impl Drop for Subscription {
    fn drop(&mut self) {
        // Cancel the native watch before disposing the watcher and its callback.
        let _ = self.watcher.unwatch(&self.root);
    }
}

fn queue_event(event: notify::Result<Event>, sender: &SyncSender<Change>, flags: &AtomicU8) {
    let Ok(event) = event else {
        flags.fetch_or(BACKEND_FAILED, Ordering::Release);
        return;
    };
    if event.need_rescan() {
        flags.fetch_or(OVERFLOW, Ordering::Release);
        return;
    }
    if matches!(event.kind, EventKind::Access(_)) {
        return;
    }
    if event.paths.is_empty() || event.paths.len() > CAPACITY {
        flags.fetch_or(OVERFLOW, Ordering::Release);
        return;
    }
    let structural = !matches!(
        event.kind,
        EventKind::Modify(ModifyKind::Any | ModifyKind::Data(_) | ModifyKind::Metadata(_))
    );
    for path in event.paths {
        if path.as_os_str().len() > MAX_PATH_BYTES
            || matches!(
                sender.try_send(Change { path, structural }),
                Err(TrySendError::Full(_))
            )
        {
            flags.fetch_or(OVERFLOW, Ordering::Release);
            break;
        }
    }
}

// Hold each directory on Windows until the root identity and watch agree.
// No filesystem reads occur in the notify callback.
fn with_selected_root<T>(
    root: &Path,
    use_identity: impl FnOnce((u64, u64)) -> io::Result<T>,
) -> io::Result<T> {
    let parents: Vec<_> = root.ancestors().filter(|part| part.has_root()).collect();
    let mut guards = Vec::with_capacity(parents.len());
    for path in parents.into_iter().rev() {
        let directory = hold_directory(path).map_err(|err| {
            io::Error::new(
                err.kind(),
                "workspace monitor requires an accessible directory without links",
            )
        })?;
        if private_store(path)
            .map_err(|err| io::Error::new(err.kind(), "workspace scope unavailable"))?
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "workspace scope is private",
            ));
        }
        guards.push(directory);
    }
    let guard = guards.last().expect("absolute workspace has a root");
    use_identity(directory_identity(root, guard)?)
}

#[cfg(windows)]
type DirectoryGuard = fs::File;
#[cfg(not(windows))]
type DirectoryGuard = ();

#[cfg(windows)]
fn directory_identity(_: &Path, directory: &DirectoryGuard) -> io::Result<(u64, u64)> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle,
    };

    let mut info = std::mem::MaybeUninit::<BY_HANDLE_FILE_INFORMATION>::uninit();
    // The pinned directory outlives the call and Windows fills info on success.
    if unsafe { GetFileInformationByHandle(directory.as_raw_handle(), info.as_mut_ptr()) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let info = unsafe { info.assume_init() };
    let index = (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow);
    Ok((u64::from(info.dwVolumeSerialNumber), index))
}

#[cfg(unix)]
fn directory_identity(path: &Path, _: &DirectoryGuard) -> io::Result<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_dir() || is_link(&metadata) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "workspace root changed",
        ));
    }
    Ok((metadata.dev(), metadata.ino()))
}

fn relative_component(part: Component<'_>) -> bool {
    match part {
        Component::Normal(name) => {
            #[cfg(windows)]
            {
                let bytes = name.as_encoded_bytes();
                !bytes.ends_with(b" ") && !bytes.ends_with(b".") && !bytes.contains(&b':')
            }
            #[cfg(not(windows))]
            {
                let _ = name;
                true
            }
        }
        Component::CurDir => true,
        _ => false,
    }
}

fn path_prefix(path: &Path, prefix: &Path) -> bool {
    #[cfg(not(windows))]
    {
        path.starts_with(prefix)
    }
    #[cfg(windows)]
    {
        let mut parts = path.components();
        prefix.components().all(|expected| {
            parts.next().is_some_and(|actual| {
                let actual = actual.as_os_str();
                let expected = expected.as_os_str();
                // Volume-specific Unicode casing is uncertain. Favor invalidation
                // over missing an alias for a non-ASCII component.
                actual.eq_ignore_ascii_case(expected)
                    || !actual.as_encoded_bytes().is_ascii()
                    || !expected.as_encoded_bytes().is_ascii()
            })
        })
    }
}

fn metadata(path: &Path) -> io::Result<Option<fs::Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn private_store(path: &Path) -> io::Result<bool> {
    Ok(metadata(&path.join("store.lock"))?.is_some())
}

fn project_name(name: &OsStr) -> bool {
    Path::new(name).extension().is_some_and(|extension| {
        ["csproj", "fsproj", "vbproj"]
            .iter()
            .any(|kind| extension.eq_ignore_ascii_case(kind))
    })
}

fn dotnet_project(path: &Path) -> io::Result<bool> {
    let mut entries = fs::read_dir(path)?;
    for entry in entries.by_ref().take(MAX_PROJECT_ENTRIES) {
        let entry = entry?;
        if project_name(&entry.file_name()) && entry.file_type()?.is_file() {
            return Ok(true);
        }
    }
    if entries.next().is_some() {
        return Err(io::Error::other(
            "workspace project check exceeded its entry budget",
        ));
    }
    Ok(false)
}

pub(crate) fn excluded_scope_directory(parent: &Path, name: &OsStr) -> io::Result<bool> {
    Ok(name.eq_ignore_ascii_case("obj")
        || excluded_directory(name, false)
        || (name.eq_ignore_ascii_case("bin") && dotnet_project(parent)?))
}

// Admit only workspace-relative scope. A lock marker changes the containing
// directory's disclosure boundary, and a project marker changes bin coverage.
// No paths or backend error strings are rendered by Notice.
fn admitted_path(root: &Path, relative: &Path, structural: bool) -> io::Result<Option<PathBuf>> {
    if !relative.components().all(relative_component) {
        return Err(io::Error::other("workspace event escaped its root"));
    }
    let mut absolute = root.to_owned();
    let mut components = relative.components().peekable();
    let mut guards = Vec::new();
    while let Some(part) = components.next() {
        let name = part.as_os_str();
        let leaf = components.peek().is_none();
        if name.eq_ignore_ascii_case(".git") {
            return Ok(None);
        }
        let child = absolute.join(name);
        let meta = metadata(&child)?;
        let is_directory = meta.as_ref().is_none_or(|meta| meta.is_dir());
        if is_directory && excluded_scope_directory(&absolute, name)? {
            return Ok(None);
        }
        if leaf {
            if name.eq_ignore_ascii_case("store.lock") || project_name(name) {
                return Ok(relative.parent().map(Path::to_owned));
            }
            // Directory modification notifications include activity caused
            // by opening or listing directories. Membership changes arrive
            // as child events or structural events for the directory itself.
            if meta
                .as_ref()
                .is_some_and(|meta| meta.is_dir() && !is_link(meta))
                && (!structural || private_store(&child)?)
            {
                return Ok(None);
            }
            break;
        }
        let Some(meta) = meta else {
            // The missing ancestor is the affected boundary. It no longer
            // authorizes disclosure of the queued descendant path.
            let boundary = child.strip_prefix(root).expect("event path below root");
            return Ok(Some(boundary.to_owned()));
        };
        if !meta.is_dir() || is_link(&meta) {
            return Ok(None);
        }
        let guard = hold_directory(&child)?;
        if private_store(&child)? {
            // Report a marker transition at its public boundary, never a path
            // below the private directory.
            let marker = components.next();
            if components.next().is_none()
                && marker.is_some_and(|part| part.as_os_str().eq_ignore_ascii_case("store.lock"))
            {
                return Ok(relative.parent().map(Path::to_owned));
            }
            return Ok(None);
        }
        guards.push(guard);
        absolute = child;
    }
    if !structural && relative.as_os_str().is_empty() {
        return Ok(None);
    }
    Ok(Some(relative.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use notify::event::Flag;
    use std::{thread, time::SystemTime};

    struct TestRoot(PathBuf);

    impl TestRoot {
        fn new() -> Self {
            let stamp = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let root =
                std::env::temp_dir().join(format!("aide-notify-{}-{stamp}", std::process::id()));
            fs::create_dir(&root).unwrap();
            Self(root)
        }
    }

    impl Drop for TestRoot {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn duplicate_events_coalesce_and_dropped_events_invalidate_every_scope() {
        let root = TestRoot::new();
        let mut monitor = Monitor::start(&root.0).unwrap();
        let (sender, inbox) = mpsc::sync_channel(CAPACITY);
        let watch = monitor.watch.as_mut().unwrap();
        watch.inbox = inbox;
        let flags = Arc::clone(&watch.flags);
        let path = root.0.join("repeated.rs");
        let event = || Ok(Event::new(EventKind::Any).add_path(path.clone()));
        for _ in 0..CAPACITY {
            queue_event(event(), &sender, &flags);
        }
        let coalesced = monitor.poll().expect("queued changes");
        assert_eq!(coalesced.summary(), "Workspace changed (1 path(s)).");
        assert!(!coalesced.stale());
        assert!(monitor.poll().is_none());

        for _ in 0..CAPACITY {
            queue_event(event(), &sender, &flags);
        }
        let lost = root.0.join("lost.rs");
        queue_event(
            Ok(Event::new(EventKind::Any).add_path(lost)),
            &sender,
            &flags,
        );
        let overflow = monitor.poll().expect("overflow reported");
        assert!(overflow.stale() && overflow.affected(Path::new("lost.rs")));
        assert!(!overflow.affected(Path::new("../outside")));
        assert!(!overflow.summary().contains("lost.rs"));
        assert!(monitor.poll().is_none());

        queue_event(event(), &sender, &flags);
        assert!(monitor.poll().unwrap().affected(Path::new("repeated.rs")));
        queue_event(
            Ok(Event::new(EventKind::Other).set_flag(Flag::Rescan)),
            &sender,
            &flags,
        );
        assert!(monitor.poll().expect("backend loss reported").stale());

        queue_event(
            Err(notify::Error::generic("private backend message")),
            &sender,
            &flags,
        );
        let failure = monitor.poll().expect("backend failure reported");
        assert!(failure.stale() && failure.summary().contains("unavailable"));
        assert!(!failure.summary().contains("private backend message"));
    }

    #[test]
    fn drop_releases_the_native_callback_with_changes_pending() {
        let root = TestRoot::new();
        let path = root.0.join("event.rs");
        let monitor = Monitor::start(&root.0).unwrap();
        let callback = Arc::downgrade(&monitor.watch.as_ref().unwrap().flags);
        fs::write(&path, "pending").unwrap();
        let started = Instant::now();
        drop(monitor);
        while callback.strong_count() != 0 {
            assert!(
                started.elapsed() < Duration::from_secs(5),
                "notify callback outlived drop"
            );
            thread::sleep(Duration::from_millis(10));
        }
        println!(
            "Native monitor callback released after {:?}",
            started.elapsed()
        );
        fs::write(&path, "after drop").unwrap();
        assert!(callback.upgrade().is_none());
    }
}
