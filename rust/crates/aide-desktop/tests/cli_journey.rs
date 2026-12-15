//! Exercise the installed command boundary with fresh inputs across processes.
#![cfg(windows)]

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn session(root: &Path, commands: &str) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_aide-cli"))
        .current_dir(root.join("workspace"))
        .arg("--workbench")
        .arg("--data")
        .arg(root.join("notes"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(commands.as_bytes())
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(15);
    while child.try_wait().unwrap().is_none() {
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("workbench failed to exit after scripted input");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success(), "{result:?}");
    String::from_utf8(result.stdout).unwrap()
}

#[test]
fn review_tracks_launched_commands_even_after_draft_edits() {
    let root = std::env::temp_dir().join(format!("aide-child-review-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::create_dir(root.join("workspace")).unwrap();
    let output = session(
        &root,
        "draft ping.exe -n 30 127.0.0.1\nrun\ndraft never-dispatched\nstop\nreview\ndraft ping.exe -n 31 127.0.0.1\nrun\nreview\nstop\nquit\n",
    );
    fs::remove_dir_all(root).unwrap();
    assert!(!output.contains("never-dispatched"), "{output}");
    assert!(output.contains("ping.exe -n 30"), "{output}");
    assert!(output.contains("ping.exe -n 31"), "{output}");
    assert!(output.to_lowercase().contains("stop requested"), "{output}");
}

#[test]
fn spaced_assignments_do_not_reach_reopened_or_raw_notes() {
    let root = std::env::temp_dir().join(format!("aide-note-review-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::create_dir(root.join("workspace")).unwrap();
    session(
        &root,
        "note checkpoint token = sentinel_ONE password= sentinel_TWO API_KEY =sentinel_THREE GITHUB_TOKEN=sentinel_FOUR SERVICE_API_KEY = sentinel_FIVE DB_PASSWORD=sentinel_SIX\nquit\n",
    );
    let review = session(&root, "review\nquit\n");
    let leaked = fs::read_dir(root.join("notes")).unwrap().any(|entry| {
        let bytes = fs::read(entry.unwrap().path()).unwrap();
        bytes
            .windows(b"sentinel_".len())
            .any(|part| part == b"sentinel_")
    });
    fs::remove_dir_all(root).unwrap();
    assert!(review.contains("checkpoint"));
    assert!(!leaked && !review.contains("sentinel_"));
}

#[test]
fn preview_is_inert_and_only_explicit_notes_reopen() {
    let root = std::env::temp_dir().join(format!("aide-journey-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let workspace = root.join("workspace");
    fs::create_dir(&workspace).unwrap();
    fs::write(workspace.join("module.rs"), "fn example_symbol() {}").unwrap();
    fs::write(root.join("private.txt"), "OUTSIDE_WORKSPACE").unwrap();
    let first = session(
        &root,
        "files\nunderstand example_symbol\nsearch OUTSIDE ..\ndraft cmd.exe /d /c mkdir dispatched\npreview\nnote revisit λ\nquit\n",
    );
    assert!(
        first.contains("module.rs") && first.contains("example_symbol"),
        "{first}"
    );
    assert!(!first.contains("OUTSIDE_WORKSPACE"));
    assert!(first.contains("mkdir dispatched"), "{first}");
    assert!(!workspace.join("dispatched").exists());
    let second = session(&root, "review\npreview\nquit\n");
    assert!(second.contains("revisit λ"), "{second}");
    assert!(!second.contains("mkdir dispatched"));
    fs::remove_dir_all(root).unwrap();
}
