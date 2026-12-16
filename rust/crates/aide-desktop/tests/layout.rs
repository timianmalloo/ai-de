use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
};

#[path = "support/fixture.rs"]
mod fixture;

struct Workspace(PathBuf);

impl Workspace {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "aide-layout-{}-{}",
            std::process::id(),
            fixture::stamp()
        ));
        fs::create_dir(&root).unwrap();
        fs::create_dir(root.join("workspace")).unwrap();
        fs::create_dir(root.join("evidence")).unwrap();
        Self(root)
    }

    fn cli(&self, evidence: bool, entries: bool, commands: &str) -> String {
        let mut cli = Command::new(env!("CARGO_BIN_EXE_aide-cli"));
        cli.current_dir(self.0.join("workspace"))
            .arg("--workbench")
            .arg("--data")
            .arg(self.0.join("notes"));
        if evidence {
            cli.arg("--evidence").arg(self.0.join("evidence"));
        }
        if entries {
            cli.arg("--entries").arg(self.0.join("entries"));
        }
        let mut child = cli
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
        let result = child.wait_with_output().unwrap();
        assert!(result.status.success(), "{result:?}");
        String::from_utf8(result.stdout).unwrap()
    }

    fn write(&self, path: &str, bytes: &str) {
        fs::write(self.0.join(path), bytes).unwrap();
    }

    fn baseline(&self, id: &str, bytes: &str) {
        let manifest = json!({
            "version": 1,
            "workspace": self.0.join("workspace").canonicalize().unwrap(),
            "baseline": id,
            "files": [{"path": "lib.rs", "sha256": format!("{:x}", Sha256::digest(bytes))}],
            "reports": []
        });
        self.write(&format!("evidence/{id}.json"), &manifest.to_string());
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn expect(output: &str, line: &str) {
    assert!(output.contains(line), "missing {line:?} in {output}");
}

fn snapshot_ids(output: &str) -> Vec<&str> {
    output
        .split("Snapshot: ")
        .skip(1)
        .map(|capture| capture.split_whitespace().next().unwrap())
        .collect()
}

#[test]
fn arrangement_restores_with_missing_review_and_keeps_the_requested_slot() {
    let ws = Workspace::new();
    ws.write("workspace/lib.rs", "current");
    ws.baseline("base-one", "current");
    let saved = ws.cli(
        true,
        true,
        "view move review 1
view size review 6
view hide source
view review
         view pin review base-one
. tests
view save
quit
",
    );
    expect(&saved, "baseline=base-one current");
    let fallback = ws.cli(
        false,
        true,
        "view list
. tests
view source
view back
view save
quit
",
    );
    expect(&fallback, "Saved Review unavailable");
    expect(&fallback, "1. Review");
    expect(&fallback, "6 rows");
    expect(&fallback, "pinned base-one");
    expect(&fallback, "Hidden");
    expect(&fallback, "aide> ");
    assert!(
        !fallback.contains("aide [source]>") && !fallback.contains("baseline="),
        "{fallback}"
    );
    let resumed = ws.cli(
        true,
        true,
        "view list
. tests
view show source
view source
view back
quit
",
    );
    expect(&resumed, "aide [review]>");
    expect(&resumed, "baseline=base-one current");
    expect(&resumed, "aide [source]>");
}

#[test]
fn pinned_readers_hold_their_ids_and_linking_uses_the_normal_scope() {
    let ws = Workspace::new();
    ws.write("workspace/lib.rs", "fn first() {}");
    ws.write("workspace/other.rs", "fn second() {}");
    ws.baseline("old", "fn before() {}");
    ws.baseline("new", "fn first() {}");
    let capture = ws.cli(
        false,
        false,
        "understand inspect lib.rs
understand inspect other.rs
quit
",
    );
    let ids = snapshot_ids(&capture);
    assert_eq!(ids.len(), 2, "{capture}");
    assert_ne!(ids[0], ids[1]);
    let readback = ws.cli(
        true,
        false,
        &format!(
            "view source
. inspect lib.rs
view pin source {}
understand inspect other.rs
             . edges
view link source
. edges
view review
view pin review old
             review evidence new tests
. tests
. new tests
             view link review
. new tests
quit
",
            ids[0]
        ),
    );
    assert_eq!(
        snapshot_ids(&readback),
        [ids[0], ids[1], ids[0], ids[1]],
        "{readback}"
    );
    let old = "baseline=old historical/stale";
    let new = "baseline=new current";
    assert_eq!(readback.matches(old).count(), 1, "{readback}");
    assert_eq!(readback.matches(new).count(), 2, "{readback}");
    assert!(
        readback.find(new).unwrap() < readback.find(old).unwrap(),
        "{readback}"
    );
}

#[test]
fn notebook_and_checklist_share_live_work_without_reviving_editor_or_draft() {
    let ws = Workspace::new();
    let edited = ws.cli(
        false,
        true,
        "work new 7 goal | retained obligation
work open 7
         view notebook
. new 7
. line retained notebook line
. caret
         view checklist
. show
view back
. caret
         view hide notebook
. line hidden mutation
view show notebook
view notebook
         . show
. save
draft echo layout-private-draft
view save
quit
",
    );
    expect(&edited, "retained obligation");
    expect(&edited, "retained notebook line");
    expect(&edited, "Saved revision");
    let carets: Vec<_> = edited
        .split("Caret ")
        .skip(1)
        .map(|section| section.lines().next().unwrap())
        .collect();
    assert_eq!(carets.len(), 2, "{edited}");
    assert_eq!(carets[0], carets[1], "{edited}");
    assert!(!edited.contains("hidden mutation"), "{edited}");
    let reopened = ws.cli(
        false,
        true,
        "preview
. list 7
quit
",
    );
    expect(&reopened, "aide [notebook]>");
    expect(&reopened, "No Factory draft");
    expect(&reopened, "revision ");
    assert!(!reopened.contains("layout-private-draft"), "{reopened}");
}

#[cfg(windows)]
#[test]
fn execution_pin_reads_only_its_comparison_and_history_keeps_disclosure_checks() {
    let ws = Workspace::new();
    ws.write("workspace/context.rs", "fn private_fixture_content() {}");
    let program = std::env::current_exe().unwrap();
    let session = ws.cli(
        false,
        true,
        &format!(
            "compare bind left left-model '{}' left-fixture
compare bind right right-model '{}' right-fixture
             compare draft first fixture
compare context context.rs
compare preview
             compare draft second fixture
compare preview
             compare grant 2 left
view execution
view pin execution 1
. status
. run 1 left
             view link execution
. status 2
view pin execution 1
view save
quit
",
            program.display(),
            program.display()
        ),
    );
    expect(&session, "Preview 1. Not sent.");
    expect(&session, "Preview 2. Not sent.");
    expect(&session, "aide [execution]>");
    expect(&session, "pinned 1");
    expect(&session, "Granted preview 2 route left");
    expect(&session, "Execution view accepts status and history only");
    let statuses: Vec<_> = session
        .lines()
        .filter(|line| line.contains(". Input sha256="))
        .collect();
    assert_eq!(statuses.len(), 2, "{session}");
    expect(statuses[0], "Preview 1 ");
    expect(statuses[1], "Preview 2 ");
    assert!(!session.contains("Started preview"), "{session}");
    let reopened = ws.cli(
        false,
        true,
        ". history
. status
quit
",
    );
    expect(&reopened, "pinned 1");
    expect(&reopened, "history is unavailable for disclosure");
    expect(&reopened, "Unknown active preview ID");
    assert!(!reopened.contains("private_fixture_content"), "{reopened}");
}

#[test]
fn keyboard_order_skips_hidden_slots_and_size_limits_only_the_scoped_read() {
    let ws = Workspace::new();
    let mut source = String::new();
    for index in 0..8 {
        source.push_str(&format!(
            "fn caller_{index}() {{ self::target_{index}(); }}\nfn target_{index}() {{}}\n"
        ));
    }
    ws.write("workspace/lib.rs", &source);
    let first = ws.cli(
        false,
        true,
        "view move source 2\nview move notebook 3\nview hide notebook\n         view move checklist 4\nview next\nview size source 4\n. inspect lib.rs\n         view next\nview previous\nview save\nquit\n",
    );
    expect(&first, "aide [source]>");
    expect(&first, "aide [checklist]>");
    expect(&first, "More rows available. Use view size source full");
    assert!(
        !first.contains("aide [notebook]>") && !first.contains("target_7"),
        "{first}"
    );
    let next = ws.cli(
        false,
        true,
        "view list\n. inspect lib.rs\nview size source full\n. edges latest\nquit\n",
    );
    expect(&next, "4 rows");
    let (limited, expanded) = next.split_once("More rows available.").unwrap();
    assert!(!limited.contains("target_7"), "{limited}");
    expect(expanded, "target_7");
}

#[test]
fn missing_pinned_snapshot_never_substitutes_a_new_capture_after_restart() {
    let ws = Workspace::new();
    ws.write("workspace/old.rs", "fn old_source() {}");
    ws.write("workspace/new.rs", "fn new_source() {}");
    let capture = ws.cli(false, false, "understand inspect old.rs\nquit\n");
    let old = snapshot_ids(&capture)[0];
    ws.cli(
        false,
        false,
        &format!("view source\nview pin source {old}\nview save\nquit\n"),
    );
    let reopened = ws.cli(
        false,
        false,
        "view list\nunderstand inspect new.rs\n. edges\nview link\n. edges\nquit\n",
    );
    expect(&reopened, &format!("pinned {old}"));
    expect(&reopened, "Unavailable: unknown snapshot");
    let ids = snapshot_ids(&reopened);
    assert_eq!(ids.len(), 2, "{reopened}");
    assert_eq!(ids[0], ids[1], "{reopened}");
    assert_ne!(ids[0], old);
}
