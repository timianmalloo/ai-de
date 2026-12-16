//! Exercise the tool dispatcher with an actual child and private evidence.
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[test]
fn private_ancestor_is_rechecked_before_listing_searching_polling_and_tool_reads() {
    use std::io::{BufRead, BufReader, Read};
    let scratch = Workspace::new("ancestor");
    let parent = scratch.0.join("parent");
    let folder = parent.join("project");
    fs::create_dir_all(&folder).unwrap();
    let board = folder.join("board");
    let seed = Command::new(env!("CARGO_BIN_EXE_aide-mcp"))
        .arg("--init-local")
        .arg(&board)
        .args(["--session", "example"])
        .output()
        .unwrap();
    assert!(seed.status.success(), "{seed:?}");
    for already_private in [false, true] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_aide-cli"))
            .current_dir(&folder)
            .arg("--workbench")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut input = child.stdin.take().unwrap();
        let mut reader = BufReader::new(child.stdout.take().unwrap());
        let mut before = String::new();
        writeln!(input, "mcp attach board example 1\nworkspace").unwrap();
        loop {
            let mut line = String::new();
            assert_ne!(reader.read_line(&mut line).unwrap(), 0);
            before.push_str(&line);
            if line.contains("aide> ") && line.contains("project") {
                break;
            }
        }
        if !already_private {
            fs::write(parent.join("store.lock"), b"private").unwrap();
        }
        fs::write(folder.join("do-not-list.txt"), b"private-sentinel").unwrap();
        writeln!(input, "files\nsearch private-sentinel\nchanges\nmcp whoami\nmcp attach board example 1\nmcp board\nwatch status\nquit").unwrap();
        drop(input);
        let mut result = String::new();
        reader.read_to_string(&mut result).unwrap();
        let exit = child.wait_with_output().unwrap();
        assert!(exit.status.success(), "{exit:?}");
        let text = format!("{result}\n{}", String::from_utf8_lossy(&exit.stderr));
        assert!(
            !text.contains("do-not-list") && !text.contains("private-sentinel"),
            "{text}"
        );
        assert!(
            !text.contains("isolated-local") && !text.contains("Monitor: running"),
            "{text}"
        );
        assert!(
            text.contains("UNSAFE_STORE") || text.contains("PRIVATE"),
            "{before} {text}"
        );
    }
}

struct Workspace(PathBuf);

impl Workspace {
    fn new(case: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("aide-tool-{}-{case}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }

    fn visit(&self, options: &[&str], script: &str) -> String {
        let mut child = Command::new(env!("CARGO_BIN_EXE_aide-cli"))
            .current_dir(&self.0)
            .args(["--workbench", "--data", "notes"])
            .args(options)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(script.as_bytes())
            .unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success(), "{output:?}");
        format!(
            "{}\n{}",
            String::from_utf8(output.stdout).unwrap(),
            String::from_utf8(output.stderr).unwrap()
        )
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn unavailable_evidence_isolated_from_active_draft_and_text_search() {
    let workspace = Workspace::new("missing");
    fs::write(workspace.0.join("sample.rs"), "fn existing_symbol() {}").unwrap();
    let result = workspace.visit(
        &["--evidence", "unavailable"],
        "draft echo kept-draft\nreview evidence trx x.trx\ncompare help\nunderstand help\nunderstand existing_symbol\npreview\nquit\n",
    );
    assert!(result.contains("Evidence unavailable"), "{result}");
    assert!(!result.contains("Unknown command"), "{result}");
    assert!(
        result.contains("sample.rs:1: fn existing_symbol"),
        "{result}"
    );
    assert!(result.contains("echo kept-draft"), "{result}");
    assert!(!workspace.0.join("unavailable").exists());
}

#[test]
fn evidence_reads_require_an_explicit_directory() {
    let workspace = Workspace::new("explicit");
    let result = workspace.visit(&[], "review evidence trx result.trx\nreview\nquit\n");
    assert!(result.contains("--evidence DIR"), "{result}");
    assert!(result.contains("No saved work notes"), "{result}");
}

#[test]
fn tool_navigation_cannot_mutate_an_unattached_service() {
    let workspace = Workspace::new("service-commands");
    let result = workspace.visit(
        &[],
        "draft echo safe\nwatch status\nmcp tools\ndaemon help\nmcp detach\ndaemon detach\npreview\nquit\n",
    );
    assert!(result.contains("Monitor: running"), "{result}");
    assert!(
        result.contains("aide_whoami") && result.contains("aide_board_read"),
        "{result}"
    );
    assert!(
        result.contains("daemon attach") && result.contains("echo safe"),
        "{result}"
    );
    assert!(!result.contains("Unknown command") && !workspace.0.join("local-mcp.sqlite").exists());
}

#[test]
fn notebook_preparation_is_explicit_and_preserves_effective_bytes() {
    let workspace = Workspace::new("notebook-preparation");
    let flags = ["--entries", "entries"];
    let result = workspace.visit(
        &flags,
        "investigate new 5 Inspect\nnotebook new 5\nnotebook line   before  \nnotebook line 第二\nnotebook save\nnotebook prepare\ncompare status\nquit\n",
    );
    assert!(
        result.contains("Saved revision 2") && result.contains("Draft updated."),
        "{result}"
    );
    assert!(
        !result.contains("Started preview") && !result.contains("Granted "),
        "{result}"
    );
    let restored = workspace.visit(
        &flags,
        "notebook open 5 2\nnotebook show\ncompare status\nquit\n",
    );
    assert!(restored.contains("  before  \n第二"), "{restored}");
    assert!(!restored.contains("Started preview") && !restored.contains("Granted "));
}

#[test]
fn active_private_state_is_neither_search_input_nor_a_watcher_failure() {
    let workspace = Workspace::new("private");
    fs::write(workspace.0.join("public.rs"), "fn marker() {}").unwrap();
    let output = workspace.visit(
        &["--entries", "history"],
        "note confidential\nwork new 77 Check | verify\nfiles\nfiles history\nsearch marker\nchanges\nquit\n",
    );
    assert!(output.contains("public.rs:1: fn marker"), "{output}");
    assert!(
        output.contains("No changes since the last snapshot"),
        "{output}"
    );
    assert!(output.contains("private state directory"), "{output}");
    assert!(
        !output.contains("confidential")
            && !output.contains("store.lock")
            && !output.contains(".rec"),
        "{output}"
    );
}

#[test]
fn selection_restores_without_reopening_a_missing_contribution_or_running_a_draft() {
    let workspace = Workspace::new("views");
    fs::create_dir(workspace.0.join("evidence")).unwrap();
    let options = ["--evidence", "evidence"];
    let first = workspace.visit(
        &options,
        "draft echo retained\nview source\n. help\nview review\nview back\npreview\nview review\nview save\nquit\n",
    );
    assert!(
        first.contains("aide [source]>") && first.contains("aide [review]>"),
        "{first}"
    );
    assert!(first.contains("echo retained"), "{first}");
    let denied = workspace.visit(&[], "view list\nreview\nquit\n");
    assert!(
        denied.contains("Saved Review unavailable") && denied.contains("aide> "),
        "{denied}"
    );
    assert!(!denied.contains("aide [review]>") && !denied.contains("echo retained"));
    let restored = workspace.visit(&options, "view list\nview back\nquit\n");
    assert!(
        restored.contains("aide [review]>") && restored.contains("aide> "),
        "{restored}"
    );
}
