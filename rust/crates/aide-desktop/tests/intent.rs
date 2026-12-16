//! Governed Work through the real CLI, using disposable workspace and history roots.
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "aide-intent-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        fs::create_dir(root.join("workspace")).unwrap();
        Self(root)
    }

    fn cli(&self) -> Child {
        let mut command = Command::new(env!("CARGO_BIN_EXE_aide-cli"));
        let evidence = self.0.join("evidence");
        if evidence.is_dir() {
            command.arg("--evidence").arg(evidence);
        }
        command
            .current_dir(self.0.join("workspace"))
            .arg("--workbench")
            .arg("--data")
            .arg(self.0.join("notes"))
            .arg("--entries")
            .arg(self.0.join("entries"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap()
    }

    fn session(&self, commands: &str) -> (String, String) {
        let mut child = self.cli();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(commands.as_bytes())
            .unwrap();
        let result = child.wait_with_output().unwrap();
        assert!(result.status.success(), "{result:?}");
        (
            String::from_utf8(result.stdout).unwrap(),
            String::from_utf8(result.stderr).unwrap(),
        )
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const WORK: &str = "work new 7 Draft a plan | Cite the baseline\nwork open 7\n";
const BODY: &str = "Deliverable: plan\nGoal: Draft a plan\nDone when: Cite the baseline\n- Record open questions\nNot in scope: implementation\nScope: docs";
const SECRET: &str = "aide_intent_fixture_secret";

fn insert(body: &str) -> String {
    format!("notebook insert {}\n", serde_json::to_string(body).unwrap())
}

fn contains(output: &str, expected: &str) {
    assert!(
        output.contains(expected),
        "expected {expected:?} in {output}"
    );
}

#[test]
fn prefill_is_editable_and_conflicting_fields_leave_the_draft_intact() {
    let scratch = Scratch::new();
    let (out, err) = scratch.session(&format!(
        "{WORK}intent template\nintent prepare\nnotebook save\nintent prepare\n\
         notebook preview \"Deliverable:\" \"Deliverable: plan\"\nnotebook apply 1\n\
         notebook preview \"Not in scope:\" \"Not in scope: docs\"\nnotebook apply 2\n\
         notebook preview \"Scope:\" \"Scope: docs\"\nnotebook apply 3\n\
         notebook save\nintent prepare\nnotebook source\nintent template\nnotebook source\nquit\n"
    ));
    for text in [
        "Goal: Draft a plan",
        "Done when: Cite the baseline",
        "Not in scope:",
        "Scope: docs",
    ] {
        contains(&out, text);
    }
    for text in [
        "INTENT_UNSAVED",
        "INTENT_FIELD: Deliverable",
        "INTENT_CONFLICT: Scope",
        "NOTEBOOK_EXISTS",
    ] {
        contains(&err, text);
    }
    let sources: Vec<_> = out
        .lines()
        .filter_map(|line| line.split_once("\"Deliverable: plan"))
        .map(|(_, suffix)| suffix)
        .filter(|suffix| suffix.contains("Goal: Draft a plan"))
        .collect();
    assert_eq!(sources.len(), 2, "{out}");
    assert_eq!(sources[0], sources[1], "{out}");
    assert!(!out.contains("Draft updated."), "{out}");
}

#[test]
fn review_assignment_prefills_its_exact_pinned_scope() {
    use serde_json::json;
    use sha2::{Digest, Sha256};

    let scratch = Scratch::new();
    let evidence = scratch.0.join("evidence");
    let workspace = scratch.0.join("workspace");
    fs::create_dir(&evidence).unwrap();
    let digest = |bytes: &[u8]| format!("{:x}", Sha256::digest(bytes));
    let base = "a".repeat(40);
    let head = "b".repeat(40);
    fs::write(workspace.join("scope.txt"), "after").unwrap();
    fs::write(evidence.join("change.diff"), "-before\n+after").unwrap();
    let packet = serde_json::to_vec(&json!({
        "version": 1, "pr": "local-review", "base": base, "head": head,
        "groups": [{
            "id": "scope", "boundary": "docs", "before": "before", "after": "after",
            "intent": "scope review", "production": ["scope.txt"], "tests": [], "evidence": ["diff"]
        }],
        "artifacts": [{
            "id": "diff", "path": "change.diff", "sha256": digest(b"-before\n+after"), "kind": "diff"
        }],
        "omissions": [], "questions": [], "concerns": [], "judgments": []
    })).unwrap();
    fs::write(evidence.join("packet.json"), &packet).unwrap();
    fs::write(
        evidence.join("b1.json"),
        json!({
            "version": 1, "workspace": workspace.canonicalize().unwrap(), "baseline": "b1",
            "files": [{"path": "scope.txt", "sha256": digest(b"after")}],
            "reports": [{
                "id": "packet", "kind": "packet", "path": "packet.json", "sha256": digest(&packet),
                "baseline": "b1", "producer": "fixture", "scope": "docs", "cohort": "local"
            }]
        })
        .to_string(),
    )
    .unwrap();
    let (out, err) = scratch.session(
        "investigate new 7 Scope\ninvestigate open 7\nreview assign 8 b1 packet\nwork open 8\n\
         intent template\nnotebook save\nintent prepare\n\
         notebook preview \"Baseline b1\" \"Baseline b2\"\nnotebook apply 1\nnotebook save\n\
         intent prepare\nquit\n",
    );
    contains(&out, "Review assignment 8 saved.");
    contains(&out, &format!("Scope: Baseline b1 at {base}..{head}"));
    contains(&out, "Deliverable: review disposition. Scope: Baseline b1");
    contains(
        &err,
        "INTENT_CONFLICT: review assignments require review disposition and the pinned baseline",
    );
    assert!(
        !out.contains("Deliverable: review disposition. Scope: Baseline b2"),
        "{out}"
    );
}

#[test]
fn active_work_and_current_saved_revision_are_required() {
    let scratch = Scratch::new();
    let (out, err) = scratch.session(&format!(
        "{WORK}work new 8 Other work | Other proof\ninvestigate new 9 Question\n\
         notebook new 7\n{}notebook save\nwork open 8\nintent prepare\n\
         investigate open 9\nintent checklist\nwork open 7\n\
         notebook line Context note\nnotebook save\nnotebook open 7 4\nintent prepare\n\
         intent checklist\nnotebook open 7 5\nintent checklist\nquit\n",
        insert(BODY)
    ));
    contains(&err, "INTENT_WRONG_NOTEBOOK");
    contains(&err, "INTENT_WORK_REQUIRED");
    contains(&err, "INTENT_STALE");
    contains(&out, "Work 7 revision 4 | plan | historical");
    contains(&out, "Work 7 revision 5 | plan | current");
    contains(&out, "Gap: Cite the baseline");
    contains(&out, "Gap: Record open questions");
    contains(&out, "Work acceptance requires an explicit decision.");
    assert!(!out.contains("Draft updated."), "{out}");
}

#[test]
fn sensitive_and_local_decision_input_cannot_be_prepared() {
    let scratch = Scratch::new();
    let (out, err) = scratch.session(&format!(
        "{WORK}notebook new 7\nnotebook line DB_PASSWORD = {SECRET}\n\
         {}notebook save\nintent prepare\nintent checklist\nintent accept\nquit\n",
        insert(&BODY.replace("Deliverable: plan", "Deliverable: review-decision"))
    ));
    contains(&err, "NOTEBOOK_CREDENTIAL");
    contains(&err, "INTENT_DISPOSITION");
    contains(&err, "INTENT_USAGE");
    contains(&out, "disposition help");
    assert!(!out.contains(SECRET) && !err.contains(SECRET) && !out.contains("Draft updated."));
    for file in fs::read_dir(scratch.0.join("entries")).unwrap() {
        let file = file.unwrap();
        if file.file_type().unwrap().is_file() {
            let bytes = fs::read(file.path()).unwrap();
            assert!(
                !bytes
                    .windows(SECRET.len())
                    .any(|window| window == SECRET.as_bytes())
            );
        }
    }
}

#[cfg(windows)]
#[test]
fn receipt_is_bound_to_saved_bytes_and_does_not_satisfy_work() {
    use std::fmt::Write as _;
    use std::io::{BufRead, BufReader};
    use std::sync::mpsc;
    use std::thread;
    use std::time::{Duration, Instant};

    let scratch = Scratch::new();
    let workspace = scratch.0.join("workspace");
    let receiver = workspace.join("intent-receiver.exe");
    fs::copy(std::env::current_exe().unwrap(), &receiver).unwrap();
    fs::write(workspace.join(".intent-fixture"), "").unwrap();
    let mut child = scratch.cli();
    let mut stdin = child.stdin.take().unwrap();
    let stdout = child.stdout.take().unwrap();
    let (completed, receipt) = mpsc::channel();
    let transcript = thread::spawn(move || {
        let mut transcript = String::new();
        for line in BufReader::new(stdout).lines() {
            let line = line.unwrap();
            if line.trim() == "left completed" {
                let _ = completed.send(());
            }
            writeln!(&mut transcript, "{line}").unwrap();
        }
        transcript
    });
    write!(
        stdin,
        "{WORK}notebook new 7\n{}notebook save\n\
         compare bind left model-a '{}' --exact intent_fixture_receiver --nocapture\n\
         compare bind right model-b cmd.exe /d /c mkdir sibling-sent\n\
         intent prepare\ncompare preview\ncompare run 3 left\nintent checklist\n\
         compare grant 3 left\ncompare run 3 left\n",
        insert(BODY),
        receiver.display(),
    )
    .unwrap();

    let deadline = Instant::now() + Duration::from_secs(12);
    let received = workspace.join("received.json");
    while Instant::now() < deadline && child.try_wait().unwrap().is_none() {
        stdin.write_all(b"intent checklist\n").unwrap();
        if receipt.recv_timeout(Duration::from_millis(150)).is_ok() {
            break;
        }
    }
    stdin.write_all(b"investigate new 8 Question\ninvestigate open 8\nback\ncontext pin 2 - 3\nintent checklist\n\
                     compare grant 3 right\nnotebook line Context note\nnotebook save\ncompare run 3 right\n\
                     intent checklist\nintent checklist 3\nquit\n").unwrap();
    drop(stdin);
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success(), "{result:?}");
    let out = transcript.join().unwrap();
    let err = String::from_utf8(result.stderr).unwrap();
    contains(&out, "Draft updated. Origin entry 7 revision 2.");
    contains(&out, "Local limits: 2 active routes, 30 s each");
    contains(&out, "COMPARISON_GRANT_REQUIRED");
    contains(&out, "left not attempted");
    contains(&out, "left completed");
    contains(&out, "input_sha256=matches");
    contains(&out, "right not attempted");
    contains(&out, "Context pinned for work 7.");
    contains(&out, "COMPARISON_STALE");
    contains(&out, "Attempt evidence currentness: current.");
    contains(&out, "Attempt evidence currentness: historical.");
    contains(&out, "Gap: Cite the baseline");
    contains(&out, "Work acceptance requires an explicit decision.");
    assert!(!err.contains("INTENT_"), "{err}");
    assert!(!workspace.join("sibling-sent").exists());
    let bytes = fs::read(received).unwrap();
    let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(value["draft"], BODY);
    assert_eq!(value["context"], serde_json::json!([]));

    let (out, err) = scratch.session("work open 7\nnotebook open 7 8\nintent checklist 3\nquit\n");
    contains(&out, "Work 7 revision 8 | plan | current");
    contains(&out, "Context work 7, revision 2. Grants are not restored.");
    contains(&out, "Attempt evidence currentness: historical.");
    contains(&out, "left completed");
    contains(&out, "input_sha256=matches");
    contains(&out, "Gap: Cite the baseline");
    assert!(!err.contains("INTENT_"), "{err}");
}

#[cfg(windows)]
#[test]
fn reopened_context_receipt_keeps_comparison_disclosure_boundary() {
    let scratch = Scratch::new();
    let workspace = scratch.0.join("workspace");
    fs::write(workspace.join("context.txt"), "scoped context").unwrap();
    let (out, err) = scratch.session(&format!(
        "{WORK}notebook new 7\n{}notebook save\n\
         compare bind left model-a cmd.exe /d /c mkdir left-sent\n\
         compare bind right model-b cmd.exe /d /c mkdir right-sent\n\
         compare context context.txt\nintent prepare\ncompare preview\nintent checklist 3\nquit\n",
        insert(BODY)
    ));
    contains(&out, "Included files: 1");
    contains(&out, "Comparison 3. Provider qualification: unestablished.");
    contains(&out, "Preparation currentness: current.");
    contains(&out, "No dispatch attempt recorded.");
    assert!(!out.contains("Attempt evidence currentness:"), "{out}");
    assert!(!err.contains("INTENT_"), "{err}");
    assert!(!workspace.join("left-sent").exists() && !workspace.join("right-sent").exists());

    let (out, err) = scratch.session("work open 7\nnotebook open 7 2\nintent checklist 3\nquit\n");
    contains(
        &out,
        "COMPARISON_SCOPE: Some comparison history is unavailable for disclosure.",
    );
    contains(&out, "Gap: Cite the baseline");
    assert!(!out.contains("Comparison 3.") && !out.contains("Attempt evidence currentness:"));
    assert!(!err.contains("INTENT_"), "{err}");
}

#[cfg(windows)]
#[test]
fn intent_fixture_receiver() {
    use sha2::{Digest, Sha256};
    use std::io::{Read, stdin, stdout};
    use std::path::Path;

    if !Path::new(".intent-fixture").exists() {
        return;
    }
    let mut bytes = Vec::new();
    stdin().read_to_end(&mut bytes).unwrap();
    fs::write("received.json", &bytes).unwrap();
    let receipt = serde_json::json!({
        "model": "model-a",
        "input_sha256": format!("{:x}", Sha256::digest(&bytes))
    });
    let mut out = stdout().lock();
    writeln!(out, "AIDE_COMPARE_RECEIPT {receipt}").unwrap();
    out.flush().unwrap();
}
