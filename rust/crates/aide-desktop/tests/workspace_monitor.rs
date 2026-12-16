#[path = "../src/bin/aide-cli/monitor.rs"]
mod monitor;

use monitor::{Monitor, Notice};
use std::{
    fs,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const DEADLINE: Duration = Duration::from_secs(5);

struct Root(PathBuf);

impl Root {
    fn new() -> Self {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("aide-monitor-{}-{stamp}", std::process::id()));
        fs::create_dir(&root).unwrap();
        Self(root)
    }

    fn put(&self, path: &str, content: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn await_notice(monitor: &mut Monitor, mut matches: impl FnMut(&Notice) -> bool) -> Notice {
    let started = Instant::now();
    let mut observed = Vec::new();
    loop {
        if let Some(notice) = monitor.poll() {
            if matches(&notice) {
                println!("{} after {:?}", notice.summary(), started.elapsed());
                return notice;
            }
            observed.push(notice.summary());
        }
        assert!(
            started.elapsed() < DEADLINE,
            "not received; observed {observed:?}"
        );
        thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn observes_edits_renames_and_deletes_in_pinned_scope() {
    let root = Root::new();
    root.put("src/original.rs", "before");
    fs::create_dir(root.0.join("other")).unwrap();
    let mut monitor = Monitor::start(&root.0).unwrap();
    assert!(monitor.subscribed());
    assert!(
        monitor.poll().is_none(),
        "a quiet watch has no change notice"
    );

    fs::write(root.0.join("src/original.rs"), "after").unwrap();
    let original = Path::new("src/original.rs");
    let renamed = Path::new("other/new.rs");
    let edit = await_notice(&mut monitor, |notice| notice.affected(original));
    assert!(edit.affected(Path::new("src")));
    assert!(edit.affected(Path::new("")));
    assert!(!edit.affected(Path::new("other")));
    assert!(!edit.stale());
    assert!(!edit.summary().contains("original.rs"));
    #[cfg(windows)]
    assert!(edit.affected(Path::new("SRC/ORIGINAL.RS")));

    fs::rename(root.0.join(original), root.0.join(renamed)).unwrap();
    let mut saw_origin = false;
    let mut saw_destination = false;
    let rename = await_notice(&mut monitor, |notice| {
        saw_origin |= notice.affected(original);
        saw_destination |= notice.affected(renamed);
        saw_origin && saw_destination
    });
    assert!(!rename.stale());

    // Begin delete proof with a fresh inbox so delayed rename activity cannot
    // satisfy the deletion assertion.
    drop(monitor);
    let mut monitor = Monitor::start(&root.0).unwrap();
    assert!(monitor.subscribed());
    fs::remove_file(root.0.join(renamed)).unwrap();
    let removal = await_notice(&mut monitor, |notice| notice.affected(renamed));
    assert!(!removal.stale());
}

#[test]
fn quick_edits_in_distinct_scopes_are_all_observed() {
    let root = Root::new();
    let names = ["one/a.rs", "two/b.rs", "three/c.rs", "four/d.rs"];
    for path in names {
        root.put(path, "before");
    }
    let mut monitor = Monitor::start(&root.0).unwrap();
    assert!(monitor.subscribed());
    for version in 0u32..4 {
        for path in names {
            fs::write(root.0.join(path), version.to_ne_bytes()).unwrap();
        }
    }
    let mut affected = [false; 4];
    let complete = await_notice(&mut monitor, |notice| {
        assert!(!notice.stale(), "small edit burst: {}", notice.summary());
        for (seen, path) in affected.iter_mut().zip(names) {
            *seen |= notice.affected(Path::new(path));
        }
        affected.iter().all(|seen| *seen)
    });
    assert!(!complete.affected(Path::new("five/e.rs")));
}

#[test]
fn native_burst_overflow_invalidates_all_then_the_next_edit_is_seen() {
    let root = Root::new();
    root.put("next.rs", "before");
    let mut monitor = Monitor::start(&root.0).unwrap();
    assert!(monitor.subscribed());
    for batch in 0..32 {
        for index in 0..16 {
            root.put(&format!("burst-{batch}-{index}.rs"), "new");
        }
        // Let the native callback catch up while withholding UI polls.
        thread::sleep(Duration::from_millis(2));
    }
    let overflow = await_notice(&mut monitor, |notice| notice.stale());
    assert!(
        overflow.summary().contains("incomplete"),
        "{}",
        overflow.summary()
    );
    assert!(overflow.affected(Path::new("next.rs")));

    fs::write(root.0.join("next.rs"), "after").unwrap();
    let next = await_notice(&mut monitor, |notice| {
        !notice.stale() && notice.affected(Path::new("next.rs"))
    });
    assert!(!next.summary().contains("next.rs"));
}

#[test]
fn generated_and_private_edits_are_ignored_and_scope_changes_are_admitted() {
    let root = Root::new();
    let ignored = [
        ".git/private.rs",
        "target/generated.rs",
        "app/bin/generated.rs",
        "app/obj/generated.rs",
        "notes/private.rs",
    ];
    root.put("app/example.csproj", "<Project/>");
    root.put("notes/store.lock", "");
    for path in ignored {
        root.put(path, "before");
    }
    let mut monitor = Monitor::start(&root.0).unwrap();
    assert!(monitor.subscribed());
    for path in ignored {
        fs::write(root.0.join(path), "after").unwrap();
    }
    root.put("public/file.rs", "after");
    let admitted = await_notice(&mut monitor, |notice| {
        assert!(!notice.stale(), "{}", notice.summary());
        for path in ignored {
            assert!(!notice.affected(Path::new(path)), "{path}");
        }
        notice.affected(Path::new("public/file.rs"))
    });
    assert!(!admitted.summary().contains("public"));

    root.put("public/store.lock", "");
    let scope = await_notice(&mut monitor, |notice| {
        notice.affected(Path::new("public/file.rs"))
    });
    assert!(!scope.stale());
    assert!(!scope.summary().contains("store.lock"));

    fs::remove_file(root.0.join("app/example.csproj")).unwrap();
    let scope = await_notice(&mut monitor, |notice| {
        notice.affected(Path::new("app/bin/generated.rs"))
    });
    assert!(!scope.stale());
}

#[test]
fn unavailable_root_reports_failure_retries_and_resumes() {
    let root = Root::new();
    let path = root.0.join("workspace");
    assert!(Monitor::start(&path).is_err());
    root.put("workspace/old.rs", "before");
    let mut monitor = Monitor::start(&path).unwrap();
    fs::rename(&path, root.0.join("moved")).unwrap();
    let unavailable = monitor.poll().expect("root disappearance");
    assert!(unavailable.stale() && unavailable.summary().contains("unavailable"));
    assert!(monitor.poll().is_none(), "retry is paced");
    let retry = await_notice(&mut monitor, |notice| {
        notice.summary().contains("retry failed")
    });
    assert!(retry.stale());

    root.put("workspace/new.rs", "before");
    let resumed = await_notice(&mut monitor, |notice| notice.summary().contains("resumed"));
    assert!(resumed.stale());
    fs::write(path.join("new.rs"), "after").unwrap();
    let edited = await_notice(&mut monitor, |notice| notice.affected(Path::new("new.rs")));
    assert!(!edited.stale());
}

#[test]
fn same_path_replacement_requires_retry_even_if_root_exists_at_poll() {
    let root = Root::new();
    root.put("workspace/old.rs", "before");
    let mut monitor = Monitor::start(&root.0.join("workspace")).unwrap();
    fs::rename(root.0.join("workspace"), root.0.join("moved")).unwrap();
    root.put("workspace/new.rs", "replacement");
    let failed = monitor.poll().expect("workspace identity was replaced");
    assert!(failed.stale() && failed.summary().contains("unavailable"));
    assert!(await_notice(&mut monitor, |notice| notice.summary().contains("resumed")).stale());
}
