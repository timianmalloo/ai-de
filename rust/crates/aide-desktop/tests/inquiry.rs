//! Real dispatcher receipts; fixtures are synthetic local files, never live data.
use std::{
    fs,
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
};
struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "aide-inquiry-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(root.join("workspace")).unwrap();
        fs::write(
            root.join("workspace/source.rs"),
            "fn observed() {}\n// fixture\n",
        )
        .unwrap();
        Self(root)
    }
    fn run(&self, commands: &str) -> String {
        let mut child = Command::new(env!("CARGO_BIN_EXE_aide-cli"))
            .current_dir(self.0.join("workspace"))
            .args(["--workbench", "--data"])
            .arg(self.0.join("notes"))
            .arg("--entries")
            .arg(self.0.join("entries"))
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
        assert!(result.status.success());
        format!(
            "{}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        )
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn inquiry_reopen_retains_questions_challenges_conclusions_and_explicit_attachment() {
    let s = Scratch::new();
    let out = s.run("investigate new 8 Understand fixture\ninvestigate open 8\ninquiry ask source.rs | Why observed?\ninquiry cite 2 source.rs 1 1\ninquiry finding 2 3 | observed is declared\ninquiry challenge 4 | Runtime use is unknown\ninquiry uncertainty 2 | No runtime evidence\ninquiry conclude bounded-partial | Declaration only\ninquiry conclude unresolved | Callers remain unknown\nwork new 9 Deliver | Check fixture\nwork open 9\ninquiry attach 8 4\ninquiry show\nquit\n");
    assert!(out.contains("Inquiry event 10 attached"), "{out}");
    let out = s.run(
        "investigate open 8\ninquiry show\ninquiry source 3\nwork open 9\ninquiry show\nquit\n",
    );
    for expected in [
        "Why observed?",
        "Runtime use is unknown",
        "No runtime evidence",
        "bounded-partial",
        "unresolved",
        "fn observed() {}",
        "Deliver",
        "Check fixture",
        "attached",
    ] {
        assert!(out.contains(expected), "missing {expected}: {out}");
    }
    assert!(!s.0.join("workspace/dispatched").exists());
}
#[test]
fn inquiry_source_revalidates_private_and_changed_sources() {
    let s = Scratch::new();
    s.run("investigate new 8 Understand\ninvestigate open 8\ninquiry ask source.rs | Why?\ninquiry cite 2 source.rs 1 1\ninquiry finding 2 3 | Retained claim\nquit\n");
    fs::write(s.0.join("workspace/source.rs"), "changed\n").unwrap();
    let out = s.run("investigate open 8\ninquiry source 3\nquit\n");
    assert!(out.contains("INQUIRY_SOURCE_CHANGED"), "{out}");
    fs::write(s.0.join("workspace/store.lock"), "private marker").unwrap();
    let out = s.run("investigate open 8\ninquiry show\ninquiry source 3\nquit\n");
    assert!(!out.contains("Retained claim"), "{out}");
    assert!(out.contains("INQUIRY_PRIVATE"), "{out}");
}
#[test]
fn inquiry_nested_private_citation_withholds_retained_findings_and_attachments() {
    let s = Scratch::new();
    fs::create_dir(s.0.join("workspace/nested")).unwrap();
    fs::write(s.0.join("workspace/nested/file.rs"), "fixture\n").unwrap();
    s.run("investigate new 8 Understand\ninvestigate open 8\ninquiry ask nested/file.rs | Nested question\ninquiry cite 2 nested/file.rs 1 1\ninquiry finding 2 3 | Sensitive retained statement\nwork new 9 Goal | Proof\nwork open 9\ninquiry attach 8 4\nquit\n");
    fs::write(s.0.join("workspace/nested/store.lock"), "private").unwrap();
    let out = s.run("investigate open 8\ninquiry show\nwork open 9\ninquiry show\nquit\n");
    assert!(!out.contains("Sensitive retained statement"), "{out}");
    assert!(!out.contains("nested/file.rs"), "{out}");
    assert!(out.contains("INQUIRY_PRIVATE"), "{out}");
}
#[test]
fn inquiry_refuses_wrong_journey_references_and_unavailable_source_without_losing_question() {
    let s = Scratch::new();
    let out = s.run("work new 9 Goal | Proof\nwork open 9\ninquiry ask source.rs | Wrong purpose\ninvestigate new 8 Understand\ninvestigate open 8\ninquiry ask missing.rs | Missing question\ninquiry cite 3 missing.rs 1 1\ninquiry cite 3 ../outside 1 1\ninquiry finding 3 99 | Unsupported\ninquiry conclude answered | Pretend\ninquiry show\nquit\n");
    assert!(out.contains("INQUIRY_PURPOSE"), "{out}");
    assert!(out.contains("Missing question"), "{out}");
    assert!(out.contains("INQUIRY_REFERENCE"), "{out}");
    assert!(!out.contains("Inquiry event 4 saved"), "{out}");
}

#[test]
fn inquiry_followup_keeps_citation_baseline_and_refuses_cross_investigation_and_ranges() {
    let s = Scratch::new();
    let out = s.run("investigate new 8 Understand\ninvestigate open 8\ninquiry ask source.rs | cmd.exe /d /c mkdir dispatched\ninquiry cite 2 source.rs 1 2\ninquiry ask-from 3 | Follow-up\ninquiry cite 4 source.rs 2 1\ninquiry cite 4 source.rs 1 3\ninquiry cite 4 source.rs 0 1\ninquiry finding 4 3 | Wrong question\ninvestigate new 9 Other\ninvestigate open 9\ninquiry challenge 3 | Wrong investigation\ninquiry ask-from 3 | Wrong investigation\ninvestigate open 8\ninquiry show\nquit\n");
    assert!(out.contains("Inquiry event 4 saved"), "{out}");
    assert!(!out.contains("Inquiry event 5 saved"), "{out}");
    assert!(out.contains("INQUIRY_RANGE"), "{out}");
    assert!(out.contains("INQUIRY_REFERENCE"), "{out}");
    assert!(out.contains("Follow-up"), "{out}");
    assert!(
        out.contains("\\\"from\\\":3") || out.contains("\"from\":3"),
        "{out}"
    );
    assert!(!s.0.join("workspace/dispatched").exists());
    let out = s.run("investigate open 8\ninquiry show\nquit\n");
    assert!(out.contains("Follow-up"), "{out}");
    assert!(!out.contains("Wrong question"), "{out}");
}
#[test]
fn inquiry_sensitive_notes_and_source_are_refused_without_disclosure() {
    let s = Scratch::new();
    let out = s.run("investigate new 8 Understand\ninvestigate open 8\ninquiry ask source.rs | token = synthetic-private\ninquiry show\nquit\n");
    assert!(out.contains("INQUIRY_SENSITIVE"), "{out}");
    assert!(!out.contains("synthetic-private"), "{out}");
    s.run("investigate open 8\ninquiry ask source.rs | Why?\ninquiry cite 2 source.rs 1 1\nquit\n");
    fs::write(
        s.0.join("workspace/source.rs"),
        "token = synthetic-source-private\n",
    )
    .unwrap();
    let out = s.run("investigate open 8\ninquiry cite 2 source.rs 1 1\ninquiry source 3\nquit\n");
    assert!(out.contains("INQUIRY_SENSITIVE"), "{out}");
    assert!(!out.contains("synthetic-source-private"), "{out}");
}

#[test]
fn unavailable_citation_withholds_dependent_content_and_blocks_followup() {
    let s = Scratch::new();
    let sentinel = "aide-sentinel-credential-v1";
    fs::write(s.0.join("workspace").join(sentinel), "safe").unwrap();
    let out=s.run("investigate new 8 inspect\ninvestigate open 8\ninquiry ask src | why\ninquiry cite 2 aide-sentinel-credential-v1 1 1\ninquiry cite 2 source.rs 1 1\ninquiry finding 2 3 | withdrawn answer\nquit\n");
    assert!(
        out.contains("INQUIRY_SENSITIVE") && out.contains("Inquiry event 4 saved"),
        "{out}"
    );
    fs::remove_file(s.0.join("workspace/source.rs")).unwrap();
    let out = s.run("investigate open 8\ninquiry show\ninquiry ask-from 3 | why now\nquit\n");
    assert!(
        !out.contains("withdrawn answer")
            && !out.contains("event 5 saved")
            && out.contains("INQUIRY_SOURCE_UNAVAILABLE"),
        "{out}"
    );
}
