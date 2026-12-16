//! F2/F3: compare command boundary plus actual Windows receiver processes.
#![cfg(windows)]

#[path = "../src/bin/aide-cli/command_line.rs"]
mod command_line;
#[path = "../src/bin/aide-cli/comparison.rs"]
mod comparison;

use comparison::Comparison;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Read, Write, stdin, stdout};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

struct Fixture {
    root: PathBuf,
    program: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "aide-compare-{}-{stamp}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        fs::write(root.join(".fixture"), "").unwrap();
        let program = root.join("comparison receiver.exe");
        fs::copy(std::env::current_exe().unwrap(), &program).unwrap();
        Self { root, program }
    }

    fn bind(&self, compare: &mut Comparison, name: &str, model: &str, receiver: &str) -> String {
        call(
            compare,
            &format!(
                "bind {name} {model} '{}' --exact {receiver} --nocapture",
                self.program.display(),
            ),
        )
    }

    fn comparison(&self, left: &str, right: &str) -> Comparison {
        let mut compare = Comparison::new(&self.root);
        contains(
            &self.bind(&mut compare, "alpha", "model-a", left),
            "Bound alpha",
        );
        contains(
            &self.bind(&mut compare, "beta", "model-b", right),
            "Bound beta",
        );
        compare
    }

    fn seen(&self, receiver: &str) -> bool {
        self.root.join(format!("{receiver}.received")).exists()
    }

    fn bytes(&self, receiver: &str) -> Vec<u8> {
        fs::read(self.root.join(format!("{receiver}.received"))).unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        // Each fixture has its own newly created root and owned processes are reaped first.
        for _ in 0..25 {
            if fs::remove_dir_all(&self.root).is_ok() || !self.root.exists() {
                break;
            }
            sleep(Duration::from_millis(20));
        }
    }
}

fn call(compare: &mut Comparison, command: &str) -> String {
    let mut out = Vec::new();
    compare.handle(command, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

fn contains(text: &str, expected: &str) {
    assert!(text.contains(expected), "expected {expected:?} in {text:?}");
}

fn until(mut probe: impl FnMut() -> Option<String>) -> String {
    let deadline = Instant::now() + Duration::from_secs(12);
    loop {
        if let Some(evidence) = probe() {
            return evidence;
        }
        assert!(
            Instant::now() < deadline,
            "timed out waiting for receiver evidence"
        );
        sleep(Duration::from_millis(15));
    }
}

fn status(compare: &mut Comparison, phrase: &str) -> String {
    let deadline = Instant::now() + Duration::from_secs(12);
    loop {
        let evidence = call(compare, "status 1");
        if evidence.contains(phrase) {
            return evidence;
        }
        assert!(
            Instant::now() < deadline,
            "expected {phrase:?}; last status: {evidence}"
        );
        sleep(Duration::from_millis(15));
    }
}

fn fixture_only() -> bool {
    Path::new(".fixture").is_file()
}

fn receiver(name: &str, model: Option<&str>) {
    if !fixture_only() {
        return;
    }
    let mut bytes = Vec::new();
    stdin().read_to_end(&mut bytes).unwrap();
    fs::write(format!("{name}.received"), &bytes).unwrap();
    if let Some(model) = model {
        let line = serde_json::json!({
            "model": model,
            "input_sha256": format!("{:x}", Sha256::digest(&bytes)),
        });
        stdout()
            .write_all(format!("AIDE_COMPARE_RECEIPT {line}\n").as_bytes())
            .unwrap();
    }
}

#[test]
fn receiver_alpha() {
    receiver("alpha", Some("model-a"));
}

#[test]
fn receiver_beta() {
    receiver("beta", Some("model-b"));
}

#[test]
fn receiver_unknown() {
    receiver("unknown", None);
}

#[test]
fn receiver_mismatch() {
    receiver("mismatch", Some("model-other"));
}

#[test]
fn receiver_blocked() {
    if fixture_only() {
        fs::write("blocked.ready", "").unwrap();
        // The parent's pipe fills because this process never reads stdin.
        sleep(Duration::from_secs(60));
    }
}

#[test]
fn receiver_flood() {
    if fixture_only() {
        stdout().write_all(&vec![b'x'; 1024 * 1024]).ok();
        sleep(Duration::from_secs(60));
    }
}

#[test]
fn receiver_native() {
    if fixture_only() {
        fs::write("native.ready", "").unwrap();
        receiver("native", None);
    }
}

struct Native(Child);

impl Drop for Native {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn preview_is_inert_and_each_route_receives_identical_approved_bytes_once() {
    let fixture = Fixture::new();
    let mut compare = fixture.comparison("receiver_alpha", "receiver_beta");
    fs::write(fixture.root.join("specimen.bin"), [0, 255, 13, 10]).unwrap();
    call(&mut compare, "draft   first  ");
    call(&mut compare, "append");
    call(&mut compare, "append آخر");
    call(&mut compare, "context specimen.bin");
    let preview = call(&mut compare, "preview alpha beta");
    contains(&preview, "Preview 1");
    contains(&preview, "00ff0d0a");
    contains(&preview, "Not sent");
    contains(
        &call(&mut compare, "run 1 alpha"),
        "COMPARISON_GRANT_REQUIRED",
    );
    assert!(!fixture.seen("alpha") && !fixture.seen("beta"));
    contains(&call(&mut compare, "grant 1 alpha"), "Granted");
    contains(
        &call(&mut compare, "run 1 beta"),
        "COMPARISON_GRANT_REQUIRED",
    );
    contains(&call(&mut compare, "run 1 alpha"), "Started");
    status(&mut compare, "alpha completed");
    assert!(fixture.seen("alpha") && !fixture.seen("beta"));
    contains(
        &call(&mut compare, "run 1 alpha"),
        "COMPARISON_ALREADY_ATTEMPTED",
    );
    call(&mut compare, "grant 1 beta");
    contains(&call(&mut compare, "run 1 beta"), "Started");
    let evidence = status(&mut compare, "beta completed");
    contains(&evidence, "reported model=\"model-a\"");
    contains(&evidence, "reported model=\"model-b\"");
    contains(&evidence, "Provider qualification: unestablished.");
    assert!(
        evidence.lines().any(|line| {
            line.contains("observed executable=") && line.contains("comparison receiver.exe")
        }),
        "{evidence}"
    );
    let bytes = fixture.bytes("alpha");
    assert_eq!(fixture.bytes("beta"), bytes);
    let message: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(message["draft"], "  first  \n\nآخر");
    assert_eq!(message["context"][0]["path"], "specimen.bin");
    assert_eq!(message["context"][0]["bytes_hex"], "00ff0d0a");
    contains(&preview, &format!("{:x}", Sha256::digest(&bytes)));
}

#[test]
fn dirty_edit_between_sends_preserves_the_first_result() {
    let fixture = Fixture::new();
    let mut compare = fixture.comparison("receiver_alpha", "receiver_beta");
    let source = fixture.root.join("dirty.txt");
    fs::write(&source, b"v1").unwrap();
    git(&fixture.root, &["init", "-q", "--template="]);
    git(&fixture.root, &["add", "--", "dirty.txt"]);
    git(
        &fixture.root,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "Initial fixture",
        ],
    );
    let head = git(&fixture.root, &["rev-parse", "HEAD"]);
    call(&mut compare, "draft read this");
    call(&mut compare, "context dirty.txt");
    call(&mut compare, "preview alpha beta");
    call(&mut compare, "grant 1 alpha");
    call(&mut compare, "grant 1 beta");
    call(&mut compare, "run 1 alpha");
    status(&mut compare, "alpha completed");
    fs::write(&source, b"v2").unwrap();
    assert_eq!(git(&fixture.root, &["rev-parse", "HEAD"]), head);
    contains(&call(&mut compare, "run 1 beta"), "COMPARISON_STALE");
    let evidence = call(&mut compare, "status 1");
    contains(&evidence, "alpha completed");
    contains(&evidence, "partial");
    assert!(!fixture.seen("beta"));
    fs::write(&source, b"v1").unwrap();
    contains(&call(&mut compare, "run 1 beta"), "COMPARISON_STALE");
    assert!(!fixture.seen("beta"));
}

#[test]
fn same_bytes_with_a_replaced_identity_are_stale() {
    let fixture = Fixture::new();
    let mut compare = fixture.comparison("receiver_alpha", "receiver_beta");
    let source = fixture.root.join("identity.txt");
    fs::write(&source, b"same").unwrap();
    call(&mut compare, "draft read this");
    call(&mut compare, "context identity.txt");
    call(&mut compare, "preview alpha beta");
    call(&mut compare, "grant 1 alpha");
    fs::rename(&source, fixture.root.join("previous.txt")).unwrap();
    fs::write(&source, b"same").unwrap();
    contains(&call(&mut compare, "run 1 alpha"), "COMPARISON_STALE");
    assert!(!fixture.seen("alpha"));
}

#[test]
fn revoke_expiry_and_binding_edit_are_enforced_without_a_send() {
    let fixture = Fixture::new();
    let mut compare = fixture.comparison("receiver_alpha", "receiver_beta");
    call(&mut compare, "draft original");
    call(&mut compare, "preview alpha beta");
    call(&mut compare, "grant 1 alpha");
    call(&mut compare, "grant 1 beta 1");
    contains(&call(&mut compare, "revoke 1 alpha"), "Revoked");
    contains(&call(&mut compare, "run 1 alpha"), "COMPARISON_REVOKED");
    sleep(Duration::from_millis(1100));
    contains(&call(&mut compare, "run 1 beta"), "COMPARISON_EXPIRED");
    call(&mut compare, "preview alpha beta");
    call(&mut compare, "grant 2 alpha");
    fixture.bind(&mut compare, "beta", "model-b", "receiver_unknown");
    contains(&call(&mut compare, "run 2 alpha"), "COMPARISON_STALE");
    call(&mut compare, "preview alpha beta");
    call(&mut compare, "grant 3 alpha");
    call(&mut compare, "append edited");
    contains(&call(&mut compare, "run 3 alpha"), "COMPARISON_STALE");
    assert!(!fixture.seen("alpha") && !fixture.seen("beta") && !fixture.seen("unknown"));
}

#[test]
fn reported_route_is_independent_and_an_uncertain_effect_cannot_retry() {
    let fixture = Fixture::new();
    let mut compare = fixture.comparison("receiver_unknown", "receiver_mismatch");
    call(&mut compare, "draft compare");
    call(&mut compare, "preview alpha beta");
    for name in ["alpha", "beta"] {
        call(&mut compare, &format!("grant 1 {name}"));
        call(&mut compare, &format!("run 1 {name}"));
    }
    status(&mut compare, "alpha unknown");
    let evidence = status(&mut compare, "beta contradicted");
    contains(&evidence, "requested model=\"model-a\"");
    contains(&evidence, "reported model=unknown");
    contains(&evidence, "reported model=\"model-other\"");
    contains(
        &call(&mut compare, "grant 1 alpha"),
        "COMPARISON_ALREADY_ATTEMPTED",
    );
    contains(
        &call(&mut compare, "run 1 alpha"),
        "COMPARISON_ALREADY_ATTEMPTED",
    );
    assert_eq!(fixture.bytes("unknown"), fixture.bytes("mismatch"));
}

#[test]
fn stop_interrupts_a_blocked_writer_and_leaves_the_sibling_and_native_child_alone() {
    let fixture = Fixture::new();
    let mut native = Native(
        Command::new(&fixture.program)
            .args(["--exact", "receiver_native", "--nocapture"])
            .current_dir(&fixture.root)
            .env_clear()
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let mut compare = fixture.comparison("receiver_blocked", "receiver_beta");
    call(&mut compare, &format!("draft {}", "λ".repeat(50_000)));
    call(&mut compare, "preview alpha beta");
    call(&mut compare, "grant 1 alpha");
    call(&mut compare, "grant 1 beta");
    let start = Instant::now();
    contains(&call(&mut compare, "run 1 alpha"), "Started");
    assert!(
        start.elapsed() < Duration::from_secs(5),
        "run blocked on stdin"
    );
    until(|| {
        (fixture.root.join("blocked.ready").is_file()
            && fixture.root.join("native.ready").is_file())
        .then(String::new)
    });
    contains(&call(&mut compare, "run 1 beta"), "Started");
    contains(&call(&mut compare, "stop 1 alpha"), "Stop requested");
    status(&mut compare, "alpha stopped");
    status(&mut compare, "beta completed");
    assert!(native.0.try_wait().unwrap().is_none());
    native
        .0
        .stdin
        .take()
        .unwrap()
        .write_all(b"native still owns this")
        .unwrap();
    until(|| {
        native
            .0
            .try_wait()
            .unwrap()
            .filter(|exit| exit.success())
            .map(|_| String::new())
    });
    assert_eq!(fixture.bytes("native"), b"native still owns this");
    assert_ne!(fixture.bytes("beta"), fixture.bytes("native"));
}

#[test]
fn oversized_output_and_ineligible_routes_are_visible() {
    let fixture = Fixture::new();
    let mut compare = fixture.comparison("receiver_flood", "receiver_beta");
    call(&mut compare, "draft compare");
    contains(
        &call(&mut compare, "context ../private.txt"),
        "COMPARISON_SCOPE",
    );
    contains(
        &call(&mut compare, "preview alpha alpha"),
        "COMPARISON_DUPLICATE",
    );
    contains(
        &call(&mut compare, "preview alpha missing"),
        "COMPARISON_UNBOUND",
    );
    contains(
        &fixture.bind(&mut compare, "beta", "MODEL-A", "receiver_beta"),
        "Bound beta",
    );
    contains(
        &call(&mut compare, "preview alpha beta"),
        "COMPARISON_DUPLICATE",
    );
    fixture.bind(&mut compare, "beta", "model-b", "receiver_beta");
    call(&mut compare, "preview alpha beta");
    call(&mut compare, "grant 1 alpha");
    call(&mut compare, "run 1 alpha");
    let evidence = status(&mut compare, "COMPARISON_OUTPUT_LIMIT");
    contains(&evidence, "alpha unknown");
    assert!(!fixture.seen("beta"));
}

fn git(root: &Path, args: &[&str]) -> Vec<u8> {
    let output = Command::new("git.exe")
        .current_dir(root)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "NUL")
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    output.stdout
}

#[test]
fn private_context_is_refused_at_selection_and_rechecked_before_send() {
    let fixture = Fixture::new();
    let workspace = fixture.root.join("workspace");
    let private = workspace.join("private");
    let nested = private.join("nested");
    let public = workspace.join("public");
    fs::create_dir_all(&nested).unwrap();
    fs::create_dir(&public).unwrap();
    fs::write(workspace.join(".fixture"), "").unwrap();
    fs::write(nested.join("secret.txt"), "PRIVATE_FIXTURE_BYTES").unwrap();
    fs::write(private.join("store.lock"), "").unwrap();
    fs::write(public.join("source.txt"), "visible").unwrap();

    let mut compare = Comparison::new(&workspace);
    fixture.bind(&mut compare, "alpha", "model-a", "receiver_alpha");
    fixture.bind(&mut compare, "beta", "model-b", "receiver_beta");
    call(&mut compare, "draft compare");
    contains(
        &call(&mut compare, "context private/nested/secret.txt"),
        "COMPARISON_SCOPE",
    );
    contains(
        &call(&mut compare, "context private/store.lock"),
        "COMPARISON_SCOPE",
    );
    contains(
        &call(&mut compare, "context public/source.txt"),
        "Selected 1",
    );
    fs::write(fixture.root.join("store.lock"), "").unwrap();
    let refused_preview = call(&mut compare, "preview alpha beta");
    contains(&refused_preview, "COMPARISON_SCOPE");
    assert!(
        !refused_preview.contains("PRIVATE_FIXTURE_BYTES")
            && !refused_preview.contains("Exact UTF-8 stdin")
    );
    fs::remove_file(fixture.root.join("store.lock")).unwrap();
    contains(&call(&mut compare, "preview alpha beta"), "Preview 1");
    call(&mut compare, "grant 1 alpha");
    fs::write(public.join("store.lock"), "").unwrap();
    contains(&call(&mut compare, "run 1 alpha"), "COMPARISON_STALE");

    // The receiver would run in the workspace, so check that recipient directly.
    assert!(!workspace.join("alpha.received").exists());
    assert!(!fixture.seen("alpha"));
}

fn assert_private_status(compare: &mut Comparison) {
    for command in ["status 1", "status"] {
        let output = call(compare, command);
        contains(&output, "COMPARISON_SCOPE");
        for secret in [
            "Exact UTF-8 stdin",
            "private-draft",
            "cafe",
            "stdout",
            "stderr",
            "reported model=",
            "AIDE_COMPARE_RECEIPT",
            "Input sha256=",
            "requested model=",
            "executable=",
        ] {
            assert!(!output.contains(secret), "{output}");
        }
    }
}

#[test]
fn status_rechecks_context_before_and_after_receipt_without_erasing_history() {
    let fixture = Fixture::new();
    let mut compare = fixture.comparison("receiver_alpha", "receiver_beta");
    let parent = fixture.root.join("nested");
    fs::create_dir(&parent).unwrap();
    let input = parent.join("data");
    fs::write(&input, [0xca, 0xfe]).unwrap();
    call(&mut compare, "draft private-draft");
    call(&mut compare, "context nested/data");
    contains(&call(&mut compare, "preview alpha beta"), "cafe");
    let marker = parent.join("store.lock");
    fs::write(&marker, "").unwrap();
    assert_private_status(&mut compare);
    fs::remove_file(&marker).unwrap();
    call(&mut compare, "grant 1 alpha");
    contains(&call(&mut compare, "run 1 alpha"), "Started");
    let receipt = status(&mut compare, "alpha completed");
    contains(&receipt, "AIDE_COMPARE_RECEIPT");
    fs::write(&marker, "").unwrap();
    assert_private_status(&mut compare);
    fs::remove_file(&marker).unwrap();
    fs::write(&input, "dirty").unwrap();
    assert_eq!(call(&mut compare, "status 1"), receipt);
    let moved = fixture.root.join("moved");
    fs::rename(&parent, &moved).unwrap();
    assert!(
        std::process::Command::new("cmd.exe")
            .args(["/C", "mklink", "/J"])
            .arg(&parent)
            .arg(&moved)
            .status()
            .unwrap()
            .success()
    );
    assert_private_status(&mut compare);
}

#[test]
fn workspace_marker_alone_blocks_preview_and_retained_status() {
    let fixture = Fixture::new();
    let mut compare = fixture.comparison("receiver_alpha", "receiver_beta");
    call(&mut compare, "draft private-draft");
    contains(&call(&mut compare, "preview alpha beta"), "Preview 1");
    fs::write(fixture.root.join("store.lock"), "").unwrap();
    let preview = call(&mut compare, "preview alpha beta");
    contains(&preview, "COMPARISON_SCOPE");
    assert!(!preview.contains("private-draft"));
    assert_private_status(&mut compare);
}

#[test]
fn replaced_workspace_is_stale_even_with_no_attachments() {
    let fixture = Fixture::new();
    let workspace = fixture.root.join("workspace");
    fs::create_dir(&workspace).unwrap();
    let mut compare = Comparison::new(&workspace);
    fixture.bind(&mut compare, "alpha", "model-a", "receiver_alpha");
    fixture.bind(&mut compare, "beta", "model-b", "receiver_beta");
    call(&mut compare, "draft compare");
    contains(&call(&mut compare, "preview alpha beta"), "Preview 1");
    call(&mut compare, "grant 1 alpha");
    fs::rename(&workspace, fixture.root.join("old-workspace")).unwrap();
    fs::create_dir(&workspace).unwrap();
    fs::write(workspace.join(".fixture"), "").unwrap();
    assert_private_status(&mut compare);
    contains(&call(&mut compare, "run 1 alpha"), "COMPARISON_STALE");
    assert!(!workspace.join("alpha.received").exists());
}

#[test]
fn receiver_bad_digest() {
    if fixture_only() {
        receiver("bad-digest", None);
        let line = format!(
            "AIDE_COMPARE_RECEIPT {{\"model\":\"model-a\",\"input_sha256\":\"{}\"}}\n",
            "0".repeat(64)
        );
        stdout().write_all(line.as_bytes()).unwrap();
    }
}

#[test]
fn reports_with_the_wrong_digest_do_not_qualify() {
    let fixture = Fixture::new();
    let mut compare = fixture.comparison("receiver_bad_digest", "receiver_beta");
    call(&mut compare, "draft compare");
    call(&mut compare, "preview alpha beta");
    call(&mut compare, "grant 1 alpha");
    call(&mut compare, "run 1 alpha");
    let evidence = status(&mut compare, "alpha contradicted");
    contains(&evidence, "reported model=\"model-a\"");
    assert!(fixture.seen("bad-digest"));
}

#[test]
fn launch_failure_does_not_retry_or_dispatch_to_the_other_route() {
    let fixture = Fixture::new();
    let mut compare = fixture.comparison("receiver_alpha", "receiver_beta");
    let invalid = fixture.root.join("invalid.exe");
    fs::write(&invalid, b"not a Windows image").unwrap();
    contains(
        &call(
            &mut compare,
            &format!("bind alpha model-a '{}'", invalid.display()),
        ),
        "Bound alpha",
    );
    call(&mut compare, "draft compare");
    call(&mut compare, "preview alpha beta");
    call(&mut compare, "grant 1 alpha");
    contains(&call(&mut compare, "run 1 alpha"), "COMPARISON_LAUNCH");
    contains(
        &call(&mut compare, "run 1 alpha"),
        "COMPARISON_ALREADY_ATTEMPTED",
    );
    assert!(!fixture.seen("alpha") && !fixture.seen("beta"));
}

#[test]
fn a_blocked_receiver_reaches_the_wall_clock_deadline() {
    let fixture = Fixture::new();
    let mut compare = fixture.comparison("receiver_blocked", "receiver_beta");
    call(&mut compare, "draft deadline");
    call(&mut compare, "preview alpha beta");
    call(&mut compare, "grant 1 alpha");
    let start = Instant::now();
    call(&mut compare, "run 1 alpha");
    let deadline = start + Duration::from_secs(38);
    loop {
        let evidence = call(&mut compare, "status 1");
        if evidence.contains("COMPARISON_TIMEOUT") {
            contains(&evidence, "alpha unknown");
            assert!(start.elapsed() >= Duration::from_secs(30));
            break;
        }
        assert!(
            Instant::now() < deadline,
            "deadline was not observed: {evidence}"
        );
        sleep(Duration::from_millis(50));
    }
    assert!(fixture.root.join("blocked.ready").exists() && !fixture.seen("beta"));
}

#[test]
fn receiver_numeric_a() {
    if fixture_only() {
        receiver("a", Some("model-a"));
        eprintln!(
            "AIDE_OLLAMA_OUTPUT {}",
            serde_json::json!({"response":" 42"})
        );
    }
}

#[test]
fn receiver_numeric_b() {
    if fixture_only() {
        receiver("b", Some("model-b"));
        eprintln!(
            "AIDE_OLLAMA_OUTPUT {}",
            serde_json::json!({"response":" 720."})
        );
    }
}

#[test]
fn completed_receivers_can_disagree_without_authorizing_either_answer() {
    let fixture = Fixture::new();
    let mut compare = fixture.comparison("receiver_numeric_a", "receiver_numeric_b");
    call(&mut compare, "draft answer the question");
    call(&mut compare, "preview alpha beta");
    for route in ["alpha", "beta"] {
        call(&mut compare, &format!("grant 1 {route}"));
        contains(&call(&mut compare, &format!("run 1 {route}")), "Started");
    }
    let answer = status(&mut compare, "Preview 1 completed");
    contains(&answer, "Conflicting integer answers");
    contains(&answer, "alpha reported: 42");
    contains(&answer, "beta reported: 720.");
    fs::write(fixture.root.join("store.lock"), b"private").unwrap();
    let hidden = call(&mut compare, "status 1");
    assert!(!hidden.contains("reported:") && !hidden.contains("Conflicting integer answers"));
}

#[test]
fn two_local_aliases_for_identical_weights_are_not_distinct_destinations() {
    let fixture = Fixture::new();
    let exe = fixture.root.join("aide-ollama.exe");
    fs::copy(&fixture.program, &exe).unwrap();
    let mut session = Comparison::new(&fixture.root);
    for name in ["left", "right"] {
        let command = format!(
            "bind {name} {name} \"{}\" run {name} {}",
            exe.display(),
            "a".repeat(64)
        );
        contains(&call(&mut session, &command), "Bound");
    }
    call(&mut session, "draft check");
    contains(
        &call(&mut session, "preview left right"),
        "COMPARISON_DUPLICATE",
    );
}

struct TestJournal {
    path: PathBuf,
    fail: std::cell::Cell<Option<&'static str>>,
}

impl TestJournal {
    fn new(fixture: &Path) -> Self {
        Self {
            path: fixture.join("test-attempt-journal.jsonl"),
            fail: std::cell::Cell::new(None),
        }
    }

    fn facts(&self) -> Vec<Value> {
        use aide_desktop::history::{History, Stream};
        self.read(Stream::Attempt)
            .unwrap()
            .into_iter()
            .map(|(_, event)| event)
            .collect()
    }
}

impl aide_desktop::history::History for TestJournal {
    fn append(&self, stream: aide_desktop::history::Stream, event: &Value) -> std::io::Result<u64> {
        assert_eq!(stream, aide_desktop::history::Stream::Attempt);
        if self.fail.get().is_some_and(|kind| event["kind"] == kind) {
            return Err(std::io::Error::other("injected journal failure"));
        }
        let sequence = self
            .read(stream)?
            .last()
            .map_or(1, |(sequence, _)| sequence + 2);
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        writeln!(file, "{}", serde_json::json!([sequence, event]))?;
        file.sync_all()?;
        Ok(sequence)
    }

    fn read(&self, stream: aide_desktop::history::Stream) -> std::io::Result<Vec<(u64, Value)>> {
        assert_eq!(stream, aide_desktop::history::Stream::Attempt);
        if self.fail.get() == Some("read") {
            return Err(std::io::Error::other("injected read failure"));
        }
        match fs::read_to_string(&self.path) {
            Ok(text) => text
                .lines()
                .map(|line| serde_json::from_str(line).map_err(std::io::Error::other))
                .collect(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(error),
        }
    }
}

#[test]
fn history_failure_blocks_delivery_and_does_not_claim_a_lost_outcome() {
    use std::rc::Rc;

    for failure in ["read", "intent", "observed"] {
        let fixture = Fixture::new();
        let journal = Rc::new(TestJournal::new(&fixture.root));
        let mut compare = fixture.comparison("receiver_alpha", "receiver_beta");
        compare.attach_history(journal.clone()).unwrap();
        call(&mut compare, "draft sentinel-private-draft");
        contains(&call(&mut compare, "preview"), "Preview 1");
        call(&mut compare, "grant 1 alpha");
        call(&mut compare, "grant 1 beta");
        journal.fail.set(Some(failure));
        if failure == "read" {
            contains(&call(&mut compare, "history"), "COMPARISON_HISTORY");
        }
        let result = call(&mut compare, "run 1 alpha");
        if failure == "observed" {
            contains(&result, "Started");
            let status = status(&mut compare, "alpha completed");
            contains(&status, "COMPARISON_HISTORY");
            assert!(compare.sync_history().is_err());
            assert!(fixture.seen("alpha"));
        } else {
            contains(&result, "COMPARISON_HISTORY");
            assert!(!fixture.seen("alpha"));
        }
        contains(&call(&mut compare, "run 1 beta"), "COMPARISON_HISTORY");
        assert!(!fixture.seen("beta"));
        journal.fail.set(None);
        let mut reopened = Comparison::new(&fixture.root);
        reopened.attach_history(journal).unwrap();
        let history = call(&mut reopened, "history 1");
        contains(
            &history,
            if failure == "observed" {
                "left unknown"
            } else {
                "left not attempted"
            },
        );
        assert!(!history.contains("completed"), "{history}");
    }
}

#[test]
fn attempt_history_retains_distinct_facts_and_honors_current_disclosure() {
    use std::rc::Rc;

    let fixture = Fixture::new();
    let journal = Rc::new(TestJournal::new(&fixture.root));
    let mut compare = fixture.comparison("receiver_mismatch", "receiver_blocked");
    compare.attach_history(journal.clone()).unwrap();
    let context = fixture.root.join("nested");
    fs::create_dir(&context).unwrap();
    fs::write(context.join("sensitive-input"), b"SENSITIVE_FILE_BYTES").unwrap();
    call(&mut compare, "context nested/sensitive-input");
    call(&mut compare, "draft token-fixture-draft");
    contains(&call(&mut compare, "preview"), "Preview 1");
    call(&mut compare, "grant 1 alpha");
    call(&mut compare, "grant 1 beta");
    contains(&call(&mut compare, "run 1 alpha"), "Started");
    status(&mut compare, "alpha contradicted");
    contains(&call(&mut compare, "revoke 1 beta"), "Revoked");
    let visible = call(&mut compare, "history 1");
    contains(&visible, "left contradicted");
    contains(&visible, "right revoked");
    for marker in [context.join("store.lock"), fixture.root.join("store.lock")] {
        fs::write(&marker, "").unwrap();
        let hidden = call(&mut compare, "history 1");
        contains(&hidden, "COMPARISON_SCOPE");
        assert!(!hidden.contains("contradicted"), "{hidden}");
        fs::remove_file(marker).unwrap();
        assert_eq!(call(&mut compare, "history 1"), visible);
    }

    // Four previous facts at global sequences 1, 3, 5 and 7.
    contains(&call(&mut compare, "preview"), "Preview 9");
    call(&mut compare, "grant 9 beta");
    contains(&call(&mut compare, "run 9 beta"), "Started");
    until(|| {
        fixture
            .root
            .join("blocked.ready")
            .exists()
            .then(String::new)
    });
    contains(&call(&mut compare, "stop 9 beta"), "Stop requested");
    until(|| {
        let history = call(&mut compare, "history 9");
        history.contains("right stopped").then_some(history)
    });

    let facts = journal.facts();
    let kinds: Vec<_> = facts
        .iter()
        .map(|fact| fact["kind"].as_str().unwrap())
        .collect();
    assert_eq!(
        kinds,
        [
            "prepared",
            "intent",
            "observed",
            "revoked",
            "prepared",
            "intent",
            "stop_requested",
            "observed"
        ]
    );
    let serialized = serde_json::to_string(&facts).unwrap();
    for secret in [
        "token-fixture",
        "sensitive-input",
        "SENSITIVE_FILE_BYTES",
        "model-other",
        "model-a",
        "alpha",
        "receiver_mismatch",
        "stdout",
        "stderr",
        "AIDE_COMPARE_RECEIPT",
    ] {
        assert!(!serialized.contains(secret), "{serialized}");
    }
    assert!(!fixture.seen("beta"));
}

#[test]
fn attempt_restart_process() {
    let Some(phase) = std::env::var_os("AIDE_COMPARE_TEST_RESTART") else {
        return;
    };
    let root = std::env::current_dir().unwrap();
    assert!(fixture_only());
    let mut compare = Comparison::new(&root);
    compare
        .attach_history(std::rc::Rc::new(TestJournal::new(&root)))
        .unwrap();

    if phase == "after" {
        let history = call(&mut compare, "history 1");
        contains(&history, "left completed");
        contains(&history, "right unknown");
        contains(&history, "Provider qualification: unestablished.");
        contains(&call(&mut compare, "grant 1 beta"), "COMPARISON_PREVIEW");
        contains(&call(&mut compare, "run 1 beta"), "COMPARISON_PREVIEW");
        println!("{history}");
        return;
    }

    let program = root.join("comparison receiver.exe");
    for (name, model, receiver) in [
        ("alpha", "model-a", "receiver_alpha"),
        ("beta", "model-b", "receiver_lost_reply"),
    ] {
        contains(
            &call(
                &mut compare,
                &format!(
                    "bind {name} {model} '{}' --exact {receiver} --nocapture",
                    program.display()
                ),
            ),
            "Bound",
        );
    }
    call(&mut compare, "draft keep-this-only-in-memory");
    contains(&call(&mut compare, "preview"), "Preview 1");
    call(&mut compare, "grant 1 alpha");
    contains(&call(&mut compare, "run 1 alpha"), "Started");
    status(&mut compare, "alpha completed");
    call(&mut compare, "grant 1 beta");
    contains(&call(&mut compare, "run 1 beta"), "Started");
    sleep(Duration::from_secs(45));
}

#[test]
fn receiver_lost_reply() {
    if !fixture_only() {
        return;
    }
    // The receiver reads the journal independently, before accepting a byte.
    let journal = TestJournal::new(Path::new("."));
    let facts = journal.facts();
    assert_eq!(facts.last().unwrap()["kind"], "intent");
    assert_eq!(facts.last().unwrap()["route"], "right");
    let mut bytes = Vec::new();
    stdin().read_to_end(&mut bytes).unwrap();
    let mut log = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open("lost.received")
        .unwrap();
    log.write_all(&bytes).unwrap();
    log.sync_all().unwrap();
    fs::write("lost.ready", "").unwrap();
    sleep(Duration::from_secs(60));
}

#[test]
fn real_restart_keeps_completed_sibling_and_unanswered_delivery_unknown() {
    let fixture = Fixture::new();
    let child = |phase| {
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .current_dir(&fixture.root)
            .env("AIDE_COMPARE_TEST_RESTART", phase)
            .args(["--exact", "attempt_restart_process", "--nocapture"]);
        command
    };
    let mut first = Native(child("before").spawn().unwrap());
    until(|| {
        assert!(
            first.0.try_wait().unwrap().is_none(),
            "first session exited early"
        );
        fixture.root.join("lost.ready").exists().then(String::new)
    });
    assert_eq!(fixture.bytes("alpha"), fixture.bytes("lost"));
    first.0.kill().unwrap();
    first.0.wait().unwrap();
    let facts = TestJournal::new(&fixture.root).facts();
    assert_eq!(facts.len(), 4);
    assert_eq!(facts[3]["kind"], "intent");

    let second = child("after").output().unwrap();
    let stdout = String::from_utf8_lossy(&second.stdout);
    let stderr = String::from_utf8_lossy(&second.stderr);
    assert!(
        second.status.success(),
        "{stdout}
{stderr}"
    );
    contains(&stdout, "right unknown");
    assert_eq!(facts, TestJournal::new(&fixture.root).facts());
}

#[test]
fn attempt_history_rejects_unknown_schema_or_impossible_order() {
    use aide_desktop::history::{History, Stream};
    use serde_json::json;
    use std::rc::Rc;

    for invalid in [
        json!({"version": 3, "kind": "prepared", "has_context": false}),
        json!({"version": 2, "kind": "prepared"}),
        json!({"version": 2, "kind": "prepared", "has_context": null}),
        json!({"version": 1, "kind": "prepared", "has_context": false}),
        json!({"version": 1, "kind": "prepared", "draft": "invalid"}),
        json!({"version": 1, "kind": "stop_requested", "preview": 1, "route": "left"}),
        json!({"version": 1, "kind": "intent", "preview": 99, "route": "right"}),
    ] {
        let fixture = Fixture::new();
        let journal = Rc::new(TestJournal::new(&fixture.root));
        journal
            .append(Stream::Attempt, &json!({"version": 1, "kind": "prepared"}))
            .unwrap();
        journal.append(Stream::Attempt, &invalid).unwrap();
        let mut compare = fixture.comparison("receiver_alpha", "receiver_beta");
        assert!(
            compare.attach_history(journal.clone()).is_err(),
            "{invalid}"
        );
        contains(&call(&mut compare, "help"), "compare history");
        contains(&call(&mut compare, "history"), "COMPARISON_HISTORY");
        call(&mut compare, "draft candidate");
        let output = call(&mut compare, "preview");
        contains(&output, "COMPARISON_HISTORY");
        assert!(!output.contains("Exact UTF-8"), "{output}");
        assert_eq!(journal.facts().len(), 2);
        assert!(!fixture.seen("alpha") && !fixture.seen("beta"));
    }
}

#[test]
fn attempt_privacy_after_restart_hides_revoked_context_from_detail_and_summary() {
    let fixture = Fixture::new();
    let journal = std::rc::Rc::new(TestJournal::new(&fixture.root));
    let context = fixture.root.join("nested");
    fs::create_dir(&context).unwrap();
    fs::write(context.join("source.txt"), "PRIVATE_CONTEXT_FIXTURE").unwrap();
    fs::write(fixture.root.join("public.txt"), "separate public file").unwrap();

    let mut before = fixture.comparison("receiver_alpha", "receiver_beta");
    before.attach_history(journal.clone()).unwrap();
    call(&mut before, "draft fixture draft");
    contains(&call(&mut before, "preview"), "Preview 1");
    contains(
        &call(&mut before, "context nested/source.txt"),
        "Selected 1",
    );
    contains(&call(&mut before, "preview"), "Preview 3");
    contains(&call(&mut before, "grant 3 alpha"), "Granted");
    contains(&call(&mut before, "grant 3 beta"), "Granted");
    contains(&call(&mut before, "revoke 3 beta"), "Revoked");
    contains(&call(&mut before, "history 3"), "right revoked");
    fs::write(context.join("store.lock"), "").unwrap();
    contains(&call(&mut before, "history 3"), "COMPARISON_SCOPE");
    drop(before);

    let facts = journal.facts();
    let child = Command::new(std::env::current_exe().unwrap())
        .current_dir(&fixture.root)
        .env("AIDE_COMPARE_TEST_RESTART", "privacy")
        .args(["--exact", "private_history_restart_process", "--nocapture"])
        .output()
        .unwrap();
    assert!(
        child.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&child.stdout),
        String::from_utf8_lossy(&child.stderr)
    );
    assert_eq!(journal.facts(), facts);
    assert!(!fixture.seen("alpha") && !fixture.seen("beta"));

    // The prepared fact carries one boolean for policy. Neither paths,
    // fingerprints nor the context payload enter the stream.
    assert_eq!(
        facts[1],
        serde_json::json!({"version": 2, "kind": "prepared", "has_context": true})
    );
    assert_eq!(
        facts[0],
        serde_json::json!({"version": 2, "kind": "prepared", "has_context": false})
    );
}

#[test]
fn private_history_restart_process() {
    if std::env::var_os("AIDE_COMPARE_TEST_RESTART").as_deref()
        != Some(std::ffi::OsStr::new("privacy"))
    {
        return;
    }
    let root = std::env::current_dir().unwrap();
    assert!(fixture_only());
    let mut compare = Comparison::new(&root);
    compare
        .attach_history(std::rc::Rc::new(TestJournal::new(&root)))
        .unwrap();

    let detail = call(&mut compare, "history 3");
    let summary = call(&mut compare, "history");
    println!("Detail: {detail}\nSummary: {summary}");
    for result in [&detail, &summary] {
        contains(result, "COMPARISON_SCOPE");
        assert!(!result.contains("Comparison 3."), "{result}");
        assert!(!result.contains("revoked"), "{result}");
    }
    contains(&summary, "Comparison 1.");
    contains(&call(&mut compare, "history 1"), "Comparison 1.");
    contains(&call(&mut compare, "context public.txt"), "Selected 1");
    contains(&call(&mut compare, "history 3"), "COMPARISON_SCOPE");
    contains(&call(&mut compare, "run 3 alpha"), "COMPARISON_PREVIEW");
    contains(&call(&mut compare, "grant 3 beta"), "COMPARISON_PREVIEW");
}

#[test]
fn attempt_privacy_withholds_version_one_records_with_unknown_context() {
    use aide_desktop::history::{History, Stream};
    use serde_json::json;

    let fixture = Fixture::new();
    let journal = std::rc::Rc::new(TestJournal::new(&fixture.root));
    journal
        .append(Stream::Attempt, &json!({"version": 1, "kind": "prepared"}))
        .unwrap();
    journal
        .append(
            Stream::Attempt,
            &json!({
                "version": 1, "kind": "revoked", "preview": 1, "route": "right",
            }),
        )
        .unwrap();

    let mut compare = fixture.comparison("receiver_alpha", "receiver_beta");
    compare.attach_history(journal).unwrap();
    call(&mut compare, "draft fixture draft");
    contains(&call(&mut compare, "preview"), "Preview 5");
    for command in ["history 1", "history"] {
        let history = call(&mut compare, command);
        contains(&history, "COMPARISON_SCOPE");
        assert!(!history.contains("Comparison 1."), "{history}");
        assert!(!history.contains("revoked"), "{history}");
    }
    contains(&call(&mut compare, "history"), "Comparison 5.");
}

#[test]
fn a_notified_change_blocks_an_approved_send_even_if_bytes_were_restored() {
    let f = Fixture::new();
    let mut c = f.comparison("receiver_alpha", "receiver_beta");
    fs::write(f.root.join("note.txt"), "original").unwrap();
    call(&mut c, "draft inspect");
    call(&mut c, "context note.txt");
    call(&mut c, "preview alpha beta");
    call(&mut c, "grant 1 alpha");
    c.invalidate_context(|file| file == Path::new("note.txt"));
    contains(&call(&mut c, "run 1 alpha"), "COMPARISON_STALE");
    assert!(!f.seen("alpha"));
}

#[test]
fn sensitive_rebinding_revokes_the_old_grant_and_removes_the_binding() {
    let fixture = Fixture::new();
    let mut compare = fixture.comparison("receiver_alpha", "receiver_beta");
    call(&mut compare, "draft harmless");
    call(&mut compare, "preview alpha beta");
    contains(&call(&mut compare, "grant 1 alpha"), "Granted");
    let result = call(
        &mut compare,
        &format!(
            "bind alpha model-a '{}' --client-\"secret\" demo1234",
            fixture.program.display()
        ),
    );
    contains(&result, "COMPARISON_SENSITIVE");
    assert!(!result.contains("demo1234"));
    assert!(!call(&mut compare, "status").contains("alpha requested model="));
    contains(&call(&mut compare, "run 1 alpha"), "COMPARISON_STALE");
    assert!(!fixture.seen("alpha"));
    contains(
        &call(&mut compare, "preview alpha beta"),
        "COMPARISON_UNBOUND",
    );
}

#[test]
fn current_credential_context_withholds_display_and_blocks_send() {
    let fixture = Fixture::new();
    let mut compare = fixture.comparison("receiver_alpha", "receiver_beta");
    let input = fixture.root.join("data");
    fs::write(&input, [0xca, 0xfe]).unwrap();
    call(&mut compare, "draft private-draft");
    call(&mut compare, "context data");
    contains(&call(&mut compare, "preview alpha beta"), "cafe");
    contains(&call(&mut compare, "grant 1 alpha"), "Granted");
    fs::write(input, "[sensitive] demo1234").unwrap();
    assert_private_status(&mut compare);
    contains(&call(&mut compare, "run 1 alpha"), "COMPARISON_STALE");
    assert!(!fixture.seen("alpha"));
}

#[test]
fn comparison_rejects_a_credential_pair_in_route_fields() {
    let fixture = Fixture::new();
    let mut compare = Comparison::new(&fixture.root);
    let output = fixture.bind(
        &mut compare,
        "--client-secret",
        "demo1234",
        "receiver_alpha",
    );
    assert!(output.contains("COMPARISON_SENSITIVE"));
    assert!(!output.contains("demo1234"));
}

#[test]
fn linked_retry_preserves_unknown_delivery_and_requires_a_new_grant() {
    let fixture = Fixture::new();
    let journal = std::rc::Rc::new(TestJournal::new(&fixture.root));
    let mut compare = fixture.comparison("receiver_unknown", "receiver_beta");
    compare.attach_history(journal.clone()).unwrap();
    call(&mut compare, "draft original");
    contains(&call(&mut compare, "preview alpha beta"), "Preview 1");
    contains(&call(&mut compare, "retry 1 alpha"), "COMPARISON_PARENT");
    call(&mut compare, "grant 1 alpha");
    call(&mut compare, "run 1 alpha");
    status(&mut compare, "alpha unknown");
    let retry = call(&mut compare, "retry 1 alpha");
    contains(&retry, "Preview 7");
    contains(&retry, "Retry of 1 left");
    contains(
        &call(&mut compare, "run 7 alpha"),
        "COMPARISON_GRANT_REQUIRED",
    );
    contains(&call(&mut compare, "grant 7 beta"), "COMPARISON_ROUTE");
    contains(&call(&mut compare, "grant 7 alpha"), "Granted");
    contains(&call(&mut compare, "run 7 alpha"), "Started");
    until(|| {
        let result = call(&mut compare, "status 7");
        result.contains("alpha unknown").then_some(result)
    });
    let mut reopened = Comparison::new(&fixture.root);
    reopened.attach_history(journal).unwrap();
    contains(&call(&mut reopened, "history 1"), "left unknown");
    contains(&call(&mut reopened, "history 7"), "Retry of 1 left");
    assert!(!fixture.seen("beta"));
}

#[test]
fn queued_followup_cannot_steer_or_start_while_the_original_runs() {
    let fixture = Fixture::new();
    let mut c = fixture.comparison("receiver_blocked", "receiver_beta");
    call(&mut c, "draft original");
    call(&mut c, "preview alpha beta");
    call(&mut c, "grant 1 alpha");
    contains(&call(&mut c, "run 1 alpha"), "Started");
    call(&mut c, "draft followup");
    contains(&call(&mut c, "queue 1 alpha"), "Queued after 1 left");
    contains(&call(&mut c, "grant 2 alpha"), "COMPARISON_WAIT");
    contains(&call(&mut c, "steer 1 alpha"), "COMPARISON_UNSUPPORTED");
    call(&mut c, "stop 1 alpha");
    until(|| {
        let s = call(&mut c, "grant 2 alpha");
        s.contains("Granted").then_some(s)
    });
    contains(&call(&mut c, "status 2"), "granted");
    assert!(!fixture.seen("beta"));
}

#[test]
fn follow_reports_the_selected_attempt_without_dispatching_siblings() {
    let fixture = Fixture::new();
    let mut c = fixture.comparison("receiver_alpha", "receiver_beta");
    call(&mut c, "draft existing");
    call(&mut c, "preview alpha beta");
    call(&mut c, "grant 1 alpha");
    contains(&call(&mut c, "run 1 alpha"), "Started");
    let view = until(|| {
        let t = call(&mut c, "follow 1");
        assert!(!t.contains("COMPARISON_USAGE"), "{t}");
        t.contains("alpha completed").then_some(t)
    });
    contains(&view, "Preview 1");
    contains(
        &view,
        "Tool events, permission requests and reasoning summary: not recorded",
    );
    assert!(!fixture.seen("beta"));
}
