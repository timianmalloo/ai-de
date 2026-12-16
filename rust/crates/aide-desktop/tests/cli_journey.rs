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

struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("aide-{name}-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::create_dir(root.join("workspace")).unwrap();
        Self(root)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn direct_argv_matches_preview_and_malformed_drafts_have_zero_dispatch() {
    let scratch = Scratch::new("exact-argv");
    let root = &scratch.0;
    let source = root.join("recipient.rs");
    let recipient = root.join("recipient λ with spaces.exe");
    let receipt = root.join("workspace/argv.txt");
    fs::write(
        &source,
        r#"fn main() {
        let args: Vec<String> = std::env::args().skip(1).collect();
        std::fs::write(&args[0], format!("{:?}", &args[1..])).unwrap();
    }"#,
    )
    .unwrap();
    let build = Command::new("rustc")
        .arg(&source)
        .arg("-o")
        .arg(&recipient)
        .output()
        .unwrap();
    assert!(build.status.success(), "{build:?}");
    let command = format!(
        r#""{}" argv.txt "" '' " a  b " escaped\ space "say \"hi\"" 'C:\tail\' λ"#,
        recipient.display()
    );
    let preview = session(root, &format!("draft {command}\npreview\nquit\n"));
    assert!(!receipt.exists(), "preview dispatched the recipient");
    let expected = [
        "",
        "",
        " a  b ",
        "escaped space",
        "say \"hi\"",
        "C:\\tail\\",
        "λ",
    ];
    // Keep stdin open until the recipient proves dispatch, then request exit.
    let mut child = start_session(root, &root.join("workspace"), false);
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(format!("draft {command}\npreview\nrun\n").as_bytes())
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    while !receipt.exists() {
        assert!(Instant::now() < deadline, "recipient produced no receipt");
        std::thread::sleep(Duration::from_millis(10));
    }
    child.stdin.take().unwrap().write_all(b"quit\n").unwrap();
    let output = finish_session(child);
    assert!(output.status.success(), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("Started local job"),
        "{output:?}"
    );
    assert_eq!(
        fs::read_to_string(&receipt).unwrap(),
        format!("{expected:?}")
    );
    assert!(preview.contains("argv:"), "{preview}");
    for argument in expected {
        assert!(preview.contains(&format!("{argument:?}")), "{preview}");
    }
    fs::remove_file(&receipt).unwrap();
    let mut malformed = String::new();
    for suffix in ["'unclosed", "\"unclosed", "dangling\\", "nul\0value"] {
        malformed.push_str(&format!(
            "draft {command}\ndraft \"{}\" argv.txt {suffix}\npreview\nrun\n",
            recipient.display()
        ));
    }
    malformed.push_str("draft \"\" argv.txt\nrun\nquit\n");
    let refused = session(root, &malformed);
    assert!(
        !receipt.exists(),
        "malformed draft launched a program: {refused}"
    );
    assert!(!refused.contains("Started local job"), "{refused}");
    assert!(refused.contains("COMMAND_"), "{refused}");
    let reopened = session(root, "preview\nreview\nquit\n");
    assert!(!reopened.contains("argv.txt"), "{reopened}");
    assert_no_persisted(
        root.join("notes").as_path(),
        &["argv.txt", "recipient λ", "escaped space"],
    );
}

fn start_session(root: &Path, workspace: &Path, entries: bool) -> std::process::Child {
    let mut command = Command::new(env!("CARGO_BIN_EXE_aide-cli"));
    command
        .current_dir(workspace)
        .arg("--workbench")
        .arg("--data")
        .arg(root.join("notes"));
    if entries {
        command.arg("--entries").arg(root.join("entries"));
    }
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

fn finish_session(mut child: std::process::Child) -> std::process::Output {
    let deadline = Instant::now() + Duration::from_secs(15);
    while child.try_wait().unwrap().is_none() {
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("CLI did not exit");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    child.wait_with_output().unwrap()
}

fn entries_session(root: &Path, commands: &str) -> String {
    let mut child = start_session(root, &root.join("workspace"), true);
    child
        .stdin
        .take()
        .unwrap()
        .write_all(commands.as_bytes())
        .unwrap();
    let output = finish_session(child);
    assert!(output.status.success(), "{output:?}");
    format!(
        "{}{}",
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap()
    )
}

fn assert_no_persisted(dir: &Path, forbidden: &[&str]) {
    for entry in fs::read_dir(dir).unwrap() {
        let bytes = fs::read(entry.unwrap().path()).unwrap();
        for value in forbidden {
            assert!(
                !bytes
                    .windows(value.len())
                    .any(|part| part == value.as_bytes()),
                "persisted {value:?}"
            );
        }
    }
}

#[test]
fn entries_cancel_confirm_back_and_restart_preserve_separate_histories() {
    let scratch = Scratch::new("entries-journey");
    let root = &scratch.0;
    let first = entries_session(
        root,
        "draft never_run token=sentinel_DRAFT\ninvestigate new 7 Why λ? token = sentinel_ENTRY\nwork new 10 Ship λ token=sentinel_GOAL | Verify password=sentinel_OBLIGATION\ninvestigate open 7\npromote 7 8 Resolve λ token=sentinel_PROPOSAL | Prove token=sentinel_PROMOTION\ncancel\nwork list\nback\nquit\n",
    );
    assert!(first.contains("Promotion cancelled"), "{first}");
    assert!(!first.contains("sentinel_"), "{first}");
    let cancelled = entries_session(root, "work open 8\ninvestigate open 7\nback\nquit\n");
    assert!(cancelled.contains("Entry 8 not found"), "{cancelled}");
    let confirmed = entries_session(
        root,
        "investigate open 7\npromote 7 8 Resolve λ token=sentinel_PROPOSAL | Prove token=sentinel_PROMOTION\nconfirm\nwork open 8\nback\npromote 7 8 Resolve λ token=sentinel_PROPOSAL | Prove token=sentinel_PROMOTION\nconfirm\nquit\n",
    );
    assert!(confirmed.contains("Proposed work 8"), "{confirmed}");
    assert!(confirmed.contains("Active investigation 7"), "{confirmed}");
    assert!(confirmed.contains("Origin: investigation 7"), "{confirmed}");
    let back = entries_session(root, "work open 10\ninvestigate open 7\nback\nquit\n");
    let contexts: Vec<_> = back
        .lines()
        .filter_map(|line| line.find("Active ").map(|index| &line[index..]))
        .collect();
    assert_eq!(
        contexts,
        [
            "Active work 10: Ship λ [REDACTED]",
            "Active investigation 7: Why λ? [REDACTED]",
            "Active work 10: Ship λ [REDACTED]"
        ]
    );
    let reopened = entries_session(
        root,
        "work list\ninvestigate list\nwork open 8\nback\nconfirm\npreview\nquit\n",
    );
    assert!(
        reopened.contains("Why λ?")
            && reopened.contains("Resolve λ")
            && reopened.contains("Ship λ"),
        "{reopened}"
    );
    assert!(reopened.contains("No pending promotion"), "{reopened}");
    assert!(reopened.contains("No active entry"), "{reopened}");
    assert!(!reopened.contains("sentinel_"), "{reopened}");
    assert_no_persisted(
        &root.join("entries"),
        &["sentinel_", "never_run", "draft ", "argv.txt"],
    );
    assert_no_persisted(
        &root.join("notes"),
        &["sentinel_", "never_run", "Resolve λ"],
    );
    fs::create_dir(root.join("other-workspace")).unwrap();
    fs::write(root.join("other-workspace/local.rs"), "local only").unwrap();
    let mut child = start_session(root, &root.join("other-workspace"), true);
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"files\nnote still usable\nrestore\nwork list\nquit\n")
        .unwrap();
    let refused = finish_session(child);
    assert!(
        refused.status.success(),
        "local workbench unavailable: {refused:?}"
    );
    let refusal = format!(
        "{}{}",
        String::from_utf8_lossy(&refused.stdout),
        String::from_utf8_lossy(&refused.stderr)
    );
    assert!(
        refusal.contains("Entries unavailable") && refusal.contains("Entries disabled"),
        "{refusal}"
    );
    assert!(
        refusal.contains("local.rs") && refusal.contains("still usable"),
        "{refusal}"
    );
    assert!(
        !refusal.contains("Why λ?"),
        "cross-workspace history leaked: {refusal}"
    );
}

#[test]
fn invalid_entries_and_abandoned_promotion_do_not_write_records() {
    let scratch = Scratch::new("entries-invalid");
    let root = &scratch.0;
    entries_session(root, "investigate new 1 Question\nquit\n");
    let before: Vec<_> = fs::read_dir(root.join("entries"))
        .unwrap()
        .map(|e| {
            let p = e.unwrap().path();
            (p.file_name().unwrap().to_owned(), fs::read(p).unwrap())
        })
        .collect();
    let output = entries_session(
        root,
        "work new 0 Bad | Proof\nwork new 2 Missing obligation\nwork new 2 Empty | \ninvestigate new 0 Bad\npromote 1 1 Same id | Proof\npromote 999 2 Missing | Proof\nconfirm extra\npromote 1 2 Stale | Proof\npromote 1 invalid Broken | Proof\nconfirm\npromote 1 2 Abandoned | Proof\nquit\n",
    );
    assert!(!output.contains("Proposed work 2"), "{output}");
    for (name, bytes) in before {
        assert_eq!(fs::read(root.join("entries").join(name)).unwrap(), bytes);
    }
    assert!(entries_session(root, "work list\nconfirm\nquit\n").contains("No saved work"));
}

#[test]
fn unavailable_entries_leave_local_commands_usable() {
    let scratch = Scratch::new("entries-unavailable");
    let root = &scratch.0;
    fs::write(root.join("entries"), "not a directory").unwrap();
    fs::write(root.join("workspace/local.rs"), "local only").unwrap();
    let output = entries_session(
        root,
        "files\nnote local checkpoint\nrestore\nwork list\nquit\n",
    );
    assert!(
        output.contains("Entries unavailable") && output.contains("Entries disabled"),
        "{output}"
    );
    assert!(
        output.contains("local.rs") && output.contains("local checkpoint"),
        "{output}"
    );
    assert_eq!(
        fs::read_to_string(root.join("entries")).unwrap(),
        "not a directory"
    );
}

#[test]
fn help_describes_entries_and_direct_argument_grammar_without_opening_stores() {
    let scratch = Scratch::new("cli-help");
    let root = &scratch.0;
    let output = Command::new(env!("CARGO_BIN_EXE_aide-cli"))
        .arg("--help")
        .arg("--entries")
        .arg(root.join("entries"))
        .arg("--data")
        .arg(root.join("notes"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let help = String::from_utf8(output.stdout).unwrap();
    for text in [
        "--entries DIR",
        "work new ID GOAL | OBLIGATION",
        "promote SOURCE ID",
        "confirm",
        "cancel",
        "back",
        "UNC",
        "No shell expansion",
    ] {
        assert!(help.contains(text), "missing {text:?}: {help}");
    }
    assert!(!root.join("entries").exists() && !root.join("notes").exists());
}

fn storage_snapshot(root: &Path) -> Vec<(std::path::PathBuf, Option<Vec<u8>>)> {
    fn visit(root: &Path, path: &Path, rows: &mut Vec<(std::path::PathBuf, Option<Vec<u8>>)>) {
        let mut children: Vec<_> = fs::read_dir(path)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        children.sort();
        for child in children {
            if child.is_dir() {
                rows.push((child.strip_prefix(root).unwrap().to_owned(), None));
                visit(root, &child, rows);
            } else {
                rows.push((
                    child.strip_prefix(root).unwrap().to_owned(),
                    Some(fs::read(&child).unwrap()),
                ));
            }
        }
    }
    let mut rows = Vec::new();
    visit(root, root, &mut rows);
    rows
}

fn refuse_storage_pair(root: &Path, notes: &Path, entries: &Path) {
    let before = storage_snapshot(root);
    let mut child = Command::new(env!("CARGO_BIN_EXE_aide-cli"))
        .current_dir(root.join("workspace"))
        .arg("--workbench")
        .arg("--data")
        .arg(notes)
        .arg("--entries")
        .arg(entries)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"note must not save\nwork new 99 Must not save | Proof\nquit\n")
        .unwrap();
    let output = finish_session(child);
    assert!(
        !output.status.success(),
        "overlapping stores accepted: {output:?}"
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("STORAGE_ROOT_OVERLAP"),
        "{output:?}"
    );
    assert_eq!(
        storage_snapshot(root),
        before,
        "refusal changed storage bytes or inventory"
    );
    let reopened = entries_session(root, "restore\nwork open 1\nquit\n");
    assert!(
        reopened.contains("original note") && reopened.contains("Active work 1: Original work"),
        "{reopened}"
    );
}

#[test]
fn overlapping_storage_roots_refuse_both_directions_and_preserve_original_histories() {
    let scratch = Scratch::new("storage-overlap");
    let root = &scratch.0;
    entries_session(
        root,
        "note original note\nwork new 1 Original work | Original proof\nquit\n",
    );
    for (notes, entries) in [
        (root.join("notes"), root.join("notes/entries")),
        (root.join("entries/notes"), root.join("entries")),
        (root.join("notes"), root.join("notes")),
        (root.join("NOTES"), root.join("notes/new/../ENTRIES")),
        (root.join("ENTRIES/new/../NOTES"), root.join("entries")),
        (
            root.join("fresh-notes"),
            root.join("fresh-notes/new/../entries"),
        ),
        (
            root.join("fresh-entries/new/../notes"),
            root.join("fresh-entries"),
        ),
        (root.join("new-λ"), root.join("NEW-Λ/entries")),
    ] {
        refuse_storage_pair(root, &notes, &entries);
    }
    // Existing junctions and non-existing suffixes must resolve to the same root.
    let alias = root.join("alias");
    let link = Command::new("cmd.exe")
        .args(["/d", "/c", "mklink", "/J"])
        .arg(&alias)
        .arg(root.join("notes"))
        .output()
        .unwrap();
    assert!(link.status.success(), "{link:?}");
    refuse_storage_pair(root, &root.join("notes"), &alias.join("new/../entries"));
    fs::remove_dir(&alias).unwrap();
    let link = Command::new("cmd.exe")
        .args(["/d", "/c", "mklink", "/J"])
        .arg(&alias)
        .arg(root.join("entries"))
        .output()
        .unwrap();
    assert!(link.status.success(), "{link:?}");
    refuse_storage_pair(root, &alias.join("new/../notes"), &root.join("entries"));
    fs::remove_dir(&alias).unwrap();
}
