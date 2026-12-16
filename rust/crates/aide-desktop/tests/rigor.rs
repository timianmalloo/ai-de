//! W4 receipt, 2026-12-16, Windows, assigned waves-rigor checkout.
//! Contract: AC-T02abc/G01abc/U01abc, versioned retained producer copies ->
//! manifest pins -> literal comparison/history -> Review -> real CLI stdin/stdout.
//! Red: initial comparison/history/absence tests failed on unsupported rigor kind.
//! Green: offline Cargo, 10 rigor + 19 adapter + 7 packet + 1 worthiness tests;
//! one pre-existing dated Core capture test ignored (no legacy live data used).
//! Exact command: cargo test --manifest-path rust/Cargo.toml --locked --offline
//! -p aide-desktop --test rigor --test review_artifacts --test review_packet
//! --test worthiness. CLI receipt test runs the actual CARGO_BIN_EXE_aide-cli,
//! submits four review commands and asserts four successful review responses,
//! changed comparison, exact baseline/revision/source range and reasoned history.
//! Defect class -> sweep -> derive -> prevent: scanning report bodies alone leaks
//! manifest metadata; sweep all emitted producer strings; validate report metadata
//! before rendering; report_metadata_is_scanned_before_rendering observed red/green.
//! Expansion class: bounded input may repeat pinned excerpts into larger output;
//! sweep considerations/history/references; charge shared ProjectionBudget before
//! emission; repeated_reference_expansion_has_a_projection_budget red at 17,459,785
//! output bytes, then green with refusal. Primary owns defect-register/audit capture.
//! Gaps: literal source comparison is not semantic validation; mappings, authority,
//! impact and owner are producer declarations. Credential scanning is heuristic.
//! Independent review, canonical docs/proof capture and graph/audit regeneration
//! belong to primary. Doctor exited 1 with two derived artifacts owed; untouched.
//! No release, push, legacy live data, dependencies, register or derived edits.
#[path = "../src/bin/aide-cli/review_artifacts.rs"]
mod review_artifacts;
use review_artifacts::Review;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        static N: AtomicU64 = AtomicU64::new(0);
        let p = std::env::temp_dir().join(format!(
            "rigor-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(p.join("evidence")).unwrap();
        fs::write(p.join("src.rs"), "source").unwrap();
        Self(p)
    }
    fn data(&self) -> Value {
        fs::write(self.0.join("evidence/intent.txt"), "enabled\n").unwrap();
        fs::write(self.0.join("evidence/actual.txt"), "disabled\n").unwrap();
        let reference = |id: &str, role: &str, text: &str| json!({"id":id,"role":role,"path":format!("{id}.txt"),"sha256":hash(text.as_bytes()),"revision":"rev-1","authority":"accepted","start":1,"end":1});
        json!({"version":1,"references":[reference("intent","requirement","enabled\n"),reference("actual","implementation","disabled\n")],"considerations":[{"id":"feature","intent":"intent","observed":"actual","contradicts":[],"tests":[],"diagrams":[],"uncertainty":"literal comparison only","impact":"behavior differs","owner":"reviewer","category":"architecture"}],"history":[{"finding":"feature","order":1,"action":"deferred","reason":"needs decision","baseline":"b1","links":["intent"]}],"omissions":["runtime not measured"]})
    }
    fn install(&self, data: &Value) {
        let b = data.to_string();
        fs::write(self.0.join("evidence/rigor.json"), &b).unwrap();
        let m = json!({"version":1,"workspace":self.0.canonicalize().unwrap(),"baseline":"b1","files":[{"path":"src.rs","sha256":hash(b"source")}],"reports":[{"id":"r","kind":"rigor","path":"rigor.json","sha256":hash(b.as_bytes()),"baseline":"b1","producer":"fixture","scope":"feature","cohort":"v1"}]});
        fs::write(self.0.join("evidence/b1.json"), m.to_string()).unwrap();
    }
    fn run(&self, command: &str) -> String {
        let mut r = Review::open(&self.0, &self.0.join("evidence")).unwrap();
        let mut out = vec![];
        r.handle(command, &mut out).unwrap();
        String::from_utf8(out).unwrap()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
#[test]
fn comparison_derives_changed_aligned_missing_contradicted_and_unassessed() {
    let f = Fixture::new();
    let mut d = f.data();
    for (intent, observed, contradiction, expected) in [
        (json!("intent"), json!("actual"), json!([]), "changed"),
        (json!("intent"), json!("intent"), json!([]), "REFUSED"),
        (json!("intent"), Value::Null, json!([]), "missing"),
        (Value::Null, json!("actual"), json!([]), "unassessed"),
        (
            json!("intent"),
            json!("actual"),
            json!(["actual"]),
            "contradicted",
        ),
    ] {
        d["considerations"][0]["intent"] = intent;
        d["considerations"][0]["observed"] = observed;
        d["considerations"][0]["contradicts"] = contradiction;
        f.install(&d);
        let out = f.run("b1 drift r");
        assert!(out.contains(expected), "{out}");
    }
    let mut d = f.data();
    fs::write(f.0.join("evidence/actual.txt"), "enabled\n").unwrap();
    d["references"][1]["sha256"] = json!(hash(b"enabled\n"));
    f.install(&d);
    assert!(f.run("b1 drift r").contains("aligned"));
}
#[test]
fn backlog_and_summary_preserve_history_absence_and_exact_drill() {
    let f = Fixture::new();
    let d = f.data();
    f.install(&d);
    let out = f.run("b1 risks r");
    for s in [
        "deferred",
        "needs decision",
        "behavior differs",
        "reviewer",
        "literal comparison only",
    ] {
        assert!(out.contains(s), "{out}");
    }
    let out = f.run("b1 summary r");
    for s in [
        "intended=enabled",
        "observed=disabled",
        "tests=Not recorded",
        "diagrams=Not recorded",
        "runtime not measured",
        "b1 drift r feature",
    ] {
        assert!(out.contains(s), "{out}");
    }
    assert!(f.run("b1 drift r feature").contains("actual.txt:1-1"));
    fs::write(f.0.join("src.rs"), "new").unwrap();
    assert!(f.run("b1 summary r").contains("historical/stale"));
}
#[test]
fn exploratory_inputs_and_absent_evidence_never_become_success() {
    let f = Fixture::new();
    let mut d = f.data();
    d["references"][0]["authority"] = json!("exploratory");
    f.install(&d);
    let out = f.run("b1 drift r");
    assert!(
        out.contains("exploratory") && out.contains("unassessed"),
        "{out}"
    );
    d["references"] = json!([]);
    d["considerations"] = json!([]);
    d["history"] = json!([]);
    f.install(&d);
    assert!(
        f.run("b1 summary r")
            .contains("Not recorded: no considerations")
    );
}
#[test]
fn tamper_dangling_links_sensitive_values_and_bounds_refuse() {
    let f = Fixture::new();
    let original = f.data();
    for mutation in 0..5 {
        let mut d = original.clone();
        match mutation {
            0 => d["references"][0]["sha256"] = json!("0".repeat(64)),
            1 => d["history"][0]["links"] = json!(["unknown"]),
            2 => d["history"][0]["reason"] = json!("Bearer secret-value"),
            3 => d["references"][0]["end"] = json!(999),
            _ => d["omissions"] = json!(["x".repeat(4097)]),
        };
        f.install(&d);
        let out = f.run("b1 drift r");
        assert!(out.starts_with("REFUSED"), "{out}");
        assert!(!out.contains("secret-value"));
    }
}

#[test]
fn real_cli_renders_comparison_history_summary_and_drill_through() {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };
    let f = Fixture::new();
    let d = f.data();
    f.install(&d);
    let mut child = Command::new(env!("CARGO_BIN_EXE_aide-cli"))
        .current_dir(&f.0)
        .args(["--workbench", "--evidence", "evidence", "--data", "notes"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"review evidence b1 drift r\nreview evidence b1 risks r\nreview evidence b1 summary r\nreview evidence b1 drift r feature\nquit\n").unwrap();
    let result = child.wait_with_output().unwrap();
    let out = String::from_utf8(result.stdout).unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(!out.contains("REFUSED"), "{out}");
    for s in [
        "comparison=changed",
        "reason=needs decision",
        "tests=Not recorded",
        "source=actual.txt:1-1",
        "revision=rev-1",
        "baseline=b1",
    ] {
        assert!(out.contains(s), "{out}");
    }
    assert_eq!(out.matches("review status=ok").count(), 4, "{out}");
    println!("CLI receipt: {out}");
}

#[test]
fn contradiction_and_cross_baseline_dispositions_remain_revisitable() {
    let f = Fixture::new();
    let mut d = f.data();
    d["considerations"][0]["contradicts"] = json!(["actual"]);
    d["history"][0]["baseline"] = json!("b0");
    d["history"].as_array_mut().unwrap().push(json!({"finding":"feature","order":2,"action":"revisited","reason":"contradictory observation","baseline":"b1","links":["actual"]}));
    f.install(&d);
    let out = f.run("b1 risks r");
    for s in [
        "contradicted",
        "baseline=b0 historical decision",
        "action=deferred",
        "action=revisited",
        "contradictory observation",
    ] {
        assert!(out.contains(s), "{out}");
    }
    d["history"][1]["order"] = json!(1);
    f.install(&d);
    assert!(f.run("b1 risks r").contains("history order must increase"));
}

#[test]
fn nonselected_reference_values_are_scanned_and_rows_are_bounded() {
    let f = Fixture::new();
    let mut d = f.data();
    fs::write(f.0.join("evidence/actual.txt"), "disabled\nBearer hidden\n").unwrap();
    d["references"][1]["sha256"] = json!(hash(b"disabled\nBearer hidden\n"));
    f.install(&d);
    let out = f.run("b1 summary r");
    assert!(
        out.contains("credential-shaped") && !out.contains("hidden"),
        "{out}"
    );
    let mut d = f.data();
    d["considerations"] = Value::Array(vec![d["considerations"][0].clone(); 4097]);
    f.install(&d);
    assert!(f.run("b1 drift r").contains("row bound"));
}

#[test]
fn report_metadata_is_scanned_before_rendering() {
    let f = Fixture::new();
    f.install(&f.data());
    let path = f.0.join("evidence/b1.json");
    let mut m: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    m["reports"][0]["producer"] = json!("Bearer metadata-secret");
    fs::write(path, m.to_string()).unwrap();
    let out = f.run("b1 drift r");
    assert!(
        out.starts_with("REFUSED") && !out.contains("metadata-secret"),
        "{out}"
    );
}

#[test]
fn repeated_reference_expansion_has_a_projection_budget() {
    let f = Fixture::new();
    let mut d = f.data();
    let content = "x".repeat(4000);
    fs::write(f.0.join("evidence/intent.txt"), &content).unwrap();
    d["references"][0]["sha256"] = json!(hash(content.as_bytes()));
    let c = d["considerations"][0].clone();
    d["history"] = json!([]);
    d["considerations"] = Value::Array(
        (0..4096)
            .map(|n| {
                let mut c = c.clone();
                c["id"] = json!(format!("c{n}"));
                c
            })
            .collect(),
    );
    f.install(&d);
    let out = f.run("b1 summary r");
    assert!(
        out.contains("projection byte bound exceeded"),
        "output bytes={}",
        out.len()
    );
}

#[test]
fn summary_links_test_diagram_and_attempt_context_without_claiming_execution() {
    let f = Fixture::new();
    let mut d = f.data();
    for (id, role, content) in [
        ("test", "test", "assert disabled"),
        ("diagram", "diagram", "intent -> implementation"),
        ("attempt", "attempt", "attempt-17 failed check-2"),
    ] {
        fs::write(f.0.join(format!("evidence/{id}.txt")), content).unwrap();
        d["references"].as_array_mut().unwrap().push(json!({"id":id,"role":role,"path":format!("{id}.txt"),"sha256":hash(content.as_bytes()),"revision":"rev-2","authority":"accepted","start":1,"end":1}));
    }
    d["considerations"][0]["tests"] = json!(["test"]);
    d["considerations"][0]["diagrams"] = json!(["diagram"]);
    d["considerations"][0]["observed"] = json!("attempt");
    f.install(&d);
    let out = f.run("b1 summary r feature");
    for s in [
        "tests=test diagrams=diagram",
        "attempt-17 failed check-2",
        "source=test.txt:1-1",
        "source=diagram.txt:1-1",
        "revision=rev-2",
        "no execution outcome inferred",
    ] {
        assert!(out.contains(s), "{out}");
    }
}
