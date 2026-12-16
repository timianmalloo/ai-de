//! F5 adapter proof record (2026-12-15, Windows, offline committed lock).
//! Scope: retained producer files -> assurance projections -> Review::handle text.
//! Initial four contract tests were observed red against the placeholder. Further
//! red observations: parameterized-case identity, foreign proof identity, store.lock.
//! Correction class -> sweep -> derive -> prevent: file-size guesses excluded the
//! real suite; all reader bounds were swept; 16 MiB plus depth/row bounds replaces
//! 4 MiB; the >4 MiB regression and opt-in exact Core capture check prevent recurrence.
//! Identity class: testId alone collapsed parameter cases; same-ID names now form
//! distinct cases, while repeated same-ID/name rows remain attempts (regression).
//! Display ordinal class: global result position mislabeled a single attempt as
//! attempt 246. Sweep covered both emitted text and core occurrence_ordinal; both
//! now use a per-case counter starting at 1. The focused regression was red/green.
//! Actual hosted App capture (scratch copy, SHA256
//! 34ab1546c5dd3df138deb61425929ccb22069fea332813eb490dcdc0dd76a5dd):
//! 1279 cases = 1274 passed + 3 failed + 2 NotExecuted. Case
//! 320ffd79-08ff-4c23-4cfc-83884d2b39dd showed attempt=1, execution
//! 0a4cba24-c57b-4522-9cdb-3aa54cf7aad6 and the actual failure text
//! "the STA thread did not finish within 60s" through Review::handle.
//! Proof identity class: never inherit current identity into an observation; the
//! adapter checks workspace/artifact/verifier/policy and digest (negative regression).
//! Real Core capture: 4,240,636 bytes, SHA256
//! b10a245a29e0169634f0e43c5e1055eceda299eef17db9ca38a2290989289f53.
//! 3123 result rows/cases = 3122 passed + 1 NotExecuted, 0 missing, 0 failed.
//! Producer Counters says notExecuted=0; raw rows say 1; both remain visible.
//! Actual capture has no failed assertion. XML fixture below independently proves
//! failed message drilldown, retries, missing versus not-run, and ESC escaping.
//! Direct contract: review evidence trx Core.trx [testId]; select --evidence scratch.
//! Residual/owner gates: main routing, native journey, qualified producer admission,
//! complete obligation census, authorized dispositions, independent review and release.
//! No adapter test or green gate authorizes those effects. No register/derived files
//! were changed. Integration owns the audit and canonical Proof Pack.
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

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let p = std::env::temp_dir().join(format!(
            "aide-review-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        fs::create_dir(p.join("evidence")).unwrap();
        fs::write(p.join("source.rs"), b"source v1").unwrap();
        Self(p)
    }
    fn report(&self, id: &str, kind: &str, text: &str) -> Value {
        let path = format!("{id}.dat");
        fs::write(self.0.join("evidence").join(&path), text).unwrap();
        json!({"id":id,"kind":kind,"path":path,"sha256":hex(text.as_bytes()),"baseline":"b1","producer":"fixture","scope":"src","cohort":"v1"})
    }
    fn manifest(&self, reports: Vec<Value>) {
        let value = json!({"version":1,"workspace":self.0.canonicalize().unwrap().to_str().unwrap(),"baseline":"b1","files":[{"path":"source.rs","sha256":hex(b"source v1")}],"reports":reports});
        fs::write(self.0.join("evidence/b1.json"), value.to_string()).unwrap();
    }
    fn open(&self) -> Review {
        Review::open(&self.0, &self.0.join("evidence")).unwrap()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn hex(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn run(r: &mut Review, args: &str) -> String {
    let mut o = Vec::new();
    r.handle(args, &mut o).unwrap();
    String::from_utf8(o).unwrap()
}

const TRX: &str = r#"<?xml version="1.0"?><TestRun xmlns="http://microsoft.com/schemas/VisualStudio/TeamTest/2010" id="run1"><TestDefinitions><UnitTest id="a"/><UnitTest id="b"/><UnitTest id="c"/></TestDefinitions><Results><UnitTestResult testId="a" testName="fails" executionId="1" outcome="Failed"><Output><ErrorInfo><Message>Expected 7 but got 3 &#27;[31m</Message></ErrorInfo></Output></UnitTestResult><UnitTestResult testId="a" testName="fails" executionId="2" outcome="Passed"/><UnitTestResult testId="b" testName="pending" executionId="3" outcome="NotExecuted"/></Results></TestRun>"#;

#[test]
fn trx_real_xml_has_retries_assertion_and_separate_not_run() {
    let f = Fixture::new();
    let rep = f.report("tests", "trx", TRX);
    f.manifest(vec![rep]);
    let mut r = f.open();
    let text = run(&mut r, "trx tests.dat a");
    assert!(text.contains("Expected 7 but got 3"), "{text}");
    assert!(!text.contains('\u{1b}'));
    let summary = run(&mut r, "b1 tests tests");
    assert!(summary.contains("not_run: 1"), "{summary}");
    assert!(summary.contains("not_recorded: 1"), "{summary}");
    assert!(
        summary.contains("first") && summary.contains("failed: 1") && summary.contains("passed: 1"),
        "{summary}"
    );
}

#[test]
fn producer_fields_and_cumulative_branch_expansion_are_bounded() {
    let f = Fixture::new();
    let coverage = r#"<coverage><class filename="a.rs"><lines><line number="1" hits="1" branch="true" condition-coverage="0% (0/1200)"/><line number="2" hits="1" branch="true" condition-coverage="0% (0/1200)"/></lines></class></coverage>"#;
    let mut report = f.report("cov", "cobertura", &coverage.replacen("0/1200", "0/0", 1));
    report["scope"] = json!("x".repeat(4096));
    f.manifest(vec![report]);
    assert!(run(&mut f.open(), "b1 coverage cov").contains("eligible: 1200"));
    for (key, size) in [("scope", 4096), ("cohort", 65536), ("producer", 65536)] {
        let mut report = f.report(
            "cov",
            "cobertura",
            if size == 4096 {
                coverage
            } else {
                "<coverage/>"
            },
        );
        report[key] = json!("x".repeat(size));
        f.manifest(vec![report]);
        let output = run(&mut f.open(), "b1 coverage cov");
        assert!(
            output.starts_with("REFUSED review:") && output.contains("bound"),
            "{key}"
        );
    }
}

#[test]
fn nested_results_cannot_multiply_assertion_storage() {
    let f = Fixture::new();
    let results = (0..18)
        .map(|i| {
            format!(
                r#"<UnitTestResult testId="a" testName="retry" executionId="{i}" outcome="Passed">"#
            )
        })
        .collect::<String>();
    f.report(
        "nested",
        "trx",
        &format!(
            r#"<TestRun id="run">{results}{}{}</TestRun>"#,
            "x".repeat(1_000_000),
            "</UnitTestResult>".repeat(18)
        ),
    );
    assert!(run(&mut f.open(), "trx nested.dat").starts_with("REFUSED review: projection"));
}

#[test]
fn projection_cost_is_checked_before_cloning_attempts() {
    let f = Fixture::new();
    let trx = format!(r#"<TestRun id="{}">{}</TestRun>"#, "i".repeat(4096),
        (0..2200).map(|i| format!(r#"<UnitTestResult testId="a" testName="retry" executionId="{i}" outcome="Passed"/>"#)).collect::<String>());
    f.report("attempts", "trx", &trx);
    assert!(run(&mut f.open(), "trx attempts.dat").starts_with("REFUSED review: projection"));
}

#[test]
fn sample_budget_precedes_external_evidence_reads() {
    let f = Fixture::new();
    let samples = (0..2200)
        .map(|i| json!({"id":i.to_string(),"cohort":"v1","result":"passed","evidence":"missing"}))
        .collect::<Vec<_>>();
    let report = f.report("eval","evals",&json!({"dataset":"d".repeat(4096),"input":"i","route":"local","rubric":"r","budget":"b","samples":samples}).to_string());
    f.manifest(vec![report]);
    assert!(run(&mut f.open(), "b1 evals eval").starts_with("REFUSED review: projection"));
}

#[test]
fn quadratic_case_projection_is_bounded_even_without_attempts() {
    let f = Fixture::new();
    let cases = (0..6000)
        .map(|i| format!(r#"<UnitTest id="{i}"/>"#))
        .collect::<String>();
    f.report(
        "declared",
        "trx",
        &format!(r#"<TestRun id="run">{cases}</TestRun>"#),
    );
    assert!(run(&mut f.open(), "trx declared.dat").starts_with("REFUSED review: projection"));
}

#[test]
fn all_metrics_drill_to_producers_and_never_authorize_release() {
    let f = Fixture::new();
    let cov=f.report("cov","cobertura",r#"<coverage><packages><package><classes><class filename="a.rs"><lines><line number="2" hits="1" branch="true" condition-coverage="50% (1/2)"/></lines></class></classes></package></packages></coverage>"#);
    let ev=f.report("eval","evals",r#"{"dataset":"ds","input":"i","route":"local","rubric":"r1","budget":"b","samples":[{"id":"s","result":"ungraded","cohort":"v1","evidence":"eval.dat"}]}"#);
    fs::write(f.0.join("evidence/artifact.txt"), "retained proof").unwrap();
    let proof=f.report("proof","proofs",&json!({"claim":"c","revision":1,"verifier":"local","version":"1","policy":"p","policy_revision":1,"artifact":{"path":"artifact.txt","sha256":hex(b"retained proof")},"observations":[]}).to_string());
    f.manifest(vec![cov, ev, proof]);
    let mut r = f.open();
    let c = run(&mut r, "b1 coverage cov");
    assert!(c.contains("covered: 1") && c.contains("eligible: 2"), "{c}");
    assert!(run(&mut r, "b1 coverage cov a.rs:2").contains("a.rs:2"));
    assert!(run(&mut r, "b1 evals eval s").contains("Ungraded"));
    assert!(run(&mut r, "b1 proofs proof").contains("PresentNotVerified"));
    assert!(run(&mut r, "b1 readiness").contains("Hold"));
    assert!(run(&mut r, "b1 accept").contains("REFUSED"));
    assert!(run(&mut r, "b1 hold").contains("Hold"));
}

#[test]
fn scope_digest_and_changed_baselines_refuse_without_replacing_history() {
    let f = Fixture::new();
    let rep = f.report("tests", "trx", TRX);
    f.manifest(vec![rep]);
    let mut r = f.open();
    assert!(run(&mut r, "b1 tests tests").contains("passed: 1"));
    fs::write(f.0.join("source.rs"), "changed").unwrap();
    let old = run(&mut r, "b1 tests tests");
    assert!(
        old.contains("historical") && old.contains("passed: 1"),
        "{old}"
    );
    assert!(run(&mut r, "b1 readiness").contains("Hold"));
    assert!(run(&mut r, "trx ../source.rs").contains("REFUSED"));
    fs::write(f.0.join("evidence/tests.dat"), "tampered").unwrap();
    assert!(run(&mut r, "b1 tests tests").contains("REFUSED"));
}

#[test]
fn wrong_workspace_incompatible_cohort_and_manifest_rewrite_refuse() {
    let f = Fixture::new();
    let ev=f.report("eval","evals",r#"{"dataset":"ds","input":"i","route":"local","rubric":"r1","budget":"b","samples":[{"id":"s","result":"passed","cohort":"foreign","evidence":"eval.dat"}]}"#);
    f.manifest(vec![ev]);
    let mut r = f.open();
    assert!(run(&mut r, "b1 evals eval").contains("REFUSED"));
    let path = f.0.join("evidence/b1.json");
    let original = fs::read_to_string(&path).unwrap();
    let mut v: Value = serde_json::from_str(&original).unwrap();
    v["workspace"] = json!("foreign");
    fs::write(&path, v.to_string()).unwrap();
    assert!(run(&mut r, "b1 tests").contains("REFUSED"));
    let mut fresh = f.open();
    assert!(run(&mut fresh, "b1 tests").contains("REFUSED"));
}

#[test]
fn trx_parameterized_names_are_cases_while_same_name_retries_stay_attempts() {
    let f = Fixture::new();
    let xml=TRX.replace("<UnitTestResult testId=\"b\"", "<UnitTestResult testId=\"a\" testName=\"other_parameter\" executionId=\"4\" outcome=\"Passed\"/><UnitTestResult testId=\"b\"");
    f.report("tests", "trx", &xml);
    let mut r = f.open();
    let text = run(&mut r, "trx tests.dat");
    assert!(text.contains("passed: 2"), "{text}");
    assert!(text.contains("raw_results=4"), "{text}");
}

#[test]
fn trx_attempt_number_is_per_case_not_position_among_unrelated_results() {
    let f = Fixture::new();
    f.report("tests", "trx", TRX);
    let mut r = f.open();
    let single = run(&mut r, "trx tests.dat b");
    assert!(single.contains("attempt=1 execution=3"), "{single}");
    assert!(!single.contains("attempt=3"));
    let retry = run(&mut r, "trx tests.dat a");
    assert!(
        retry.contains("attempt=1 execution=1") && retry.contains("attempt=2 execution=2"),
        "{retry}"
    );
    assert!(retry.contains("chronology Not recorded"));
    assert!(retry.contains("Expected 7 but got 3"));
}

#[test]
fn trx_suite_over_four_mib_is_bounded_but_supported() {
    let f = Fixture::new();
    let large = TRX.replace(
        "</TestRun>",
        &format!("<!--{}--></TestRun>", "x".repeat(4_240_636)),
    );
    f.report("large", "trx", &large);
    let mut r = f.open();
    assert!(run(&mut r, "trx large.dat").contains("passed: 1"));
}

#[test]
fn hostile_paths_xml_and_oversized_inputs_refuse_without_terminal_controls() {
    let f = Fixture::new();
    let mut r = f.open();
    for path in [
        "../source.rs",
        "C:/Windows/win.ini",
        "/etc/passwd",
        "NUL",
        "a:stream",
        "a\\b",
    ] {
        assert!(run(&mut r, &format!("trx {path}")).contains("REFUSED"));
    }
    for (name, body) in [
        (
            "dtd",
            "<!DOCTYPE TestRun [<!ENTITY e SYSTEM 'file:///secret'>]><TestRun id='x'>&e;</TestRun>",
        ),
        ("malformed", "<TestRun id='x'><Results></TestRun>"),
        (
            "deep",
            &format!("{}{}", "<a>".repeat(65), "</a>".repeat(65)),
        ),
    ] {
        f.report(name, "trx", body);
        assert!(run(&mut r, &format!("trx {name}.dat")).contains("REFUSED"));
    }
    f.report("huge", "trx", &"x".repeat(16 * 1024 * 1024 + 1));
    assert!(run(&mut r, "trx huge.dat").contains("16 MiB"));
}

#[test]
fn proof_foreign_verifier_or_artifact_cannot_become_current_verified() {
    let f = Fixture::new();
    fs::write(f.0.join("evidence/artifact.txt"), "proof").unwrap();
    let body=json!({"claim":"c","revision":1,"verifier":"v","version":"1","policy":"p","policy_revision":1,"artifact":{"path":"artifact.txt","sha256":hex(b"proof")},"observations":[{"id":"o","order":1,"baseline":"b1","workspace":"foreign","content_digest":hex(b"scope"),"artifact_sha256":hex(b"wrong"),"claim":"other","revision":1,"verifier":"foreign","version":"1","policy":"p","policy_revision":1,"outcome":"verified"}]}).to_string();
    let p = f.report("proof", "proofs", &body);
    f.manifest(vec![p]);
    let mut r = f.open();
    assert!(run(&mut r, "b1 proofs proof").contains("REFUSED"));
}

#[test]
fn proof_current_and_historical_observations_keep_distinct_states() {
    for baseline in ["b1", "old"] {
        let f = Fixture::new();
        fs::write(f.0.join("evidence/artifact.txt"), "proof").unwrap();
        let scope = hex(format!("source.rs={}\n", hex(b"source v1")).as_bytes());
        let body=json!({"claim":"c","revision":1,"verifier":"v","version":"1","policy":"p","policy_revision":1,"artifact":{"path":"artifact.txt","sha256":hex(b"proof")},"observations":[{"id":"o","order":1,"baseline":baseline,"workspace":f.0.canonicalize().unwrap(),"content_digest":scope,"artifact_sha256":hex(b"proof"),"claim":"c","revision":1,"verifier":"v","version":"1","policy":"p","policy_revision":1,"outcome":"verified"}]}).to_string();
        let p = f.report("proof", "proofs", &body);
        f.manifest(vec![p]);
        let mut r = f.open();
        let text = run(&mut r, "b1 proofs proof o");
        let expected = if baseline == "b1" {
            "state=Verified"
        } else {
            "state=StaleCompatibleHistorical"
        };
        assert!(text.contains(expected), "{text}");
        assert!(text.contains("observation=o"));
        assert!(run(&mut r, "b1 readiness").contains("Hold"));
        fs::write(f.0.join("evidence/artifact.txt"), "changed proof").unwrap();
        assert!(run(&mut r, "b1 proofs proof").contains("REFUSED"));
    }
}

#[test]
fn coverage_method_duplicates_do_not_inflate_class_census_and_absence_is_unmeasured() {
    let f = Fixture::new();
    let cov=f.report("cov","cobertura",r#"<coverage><class filename="a.rs"><methods><method><lines><line number="2" hits="1"/></lines></method></methods><lines><line number="2" hits="1"/></lines></class></coverage>"#);
    f.manifest(vec![cov]);
    let mut r = f.open();
    let text = run(&mut r, "b1 coverage cov");
    assert!(
        text.contains("eligible: 1") && text.contains("Branch NotMeasured"),
        "{text}"
    );
    assert!(run(&mut r, "b1 evals").contains("Not recorded"));
}

#[test]
fn all_four_signals_refuse_foreign_baseline_and_changed_producer_bytes() {
    for (kind, command) in [
        ("trx", "tests"),
        ("cobertura", "coverage"),
        ("evals", "evals"),
        ("proofs", "proofs"),
    ] {
        let f = Fixture::new();
        let mut report = f.report("r", kind, "{}");
        report["baseline"] = json!("foreign");
        f.manifest(vec![report]);
        let mut r = f.open();
        assert!(run(&mut r, &format!("b1 {command} r")).contains("REFUSED"));
        f.manifest(vec![f.report("r", kind, "{}")]);
        fs::write(f.0.join("evidence/r.dat"), "changed").unwrap();
        let mut r = f.open();
        assert!(run(&mut r, &format!("b1 {command} r")).contains("digest mismatch"));
    }
}

#[test]
fn local_state_lock_at_root_parent_or_nested_path_refuses_before_read() {
    let f = Fixture::new();
    f.report("tests", "trx", TRX);
    let mut r = f.open();
    fs::write(f.0.join("evidence/store.lock"), "not evidence").unwrap();
    assert!(Review::open(&f.0, &f.0.join("evidence")).is_err());
    assert!(run(&mut r, "trx tests.dat").contains("REFUSED"));
    fs::remove_file(f.0.join("evidence/store.lock")).unwrap();
    fs::create_dir(f.0.join("evidence/state")).unwrap();
    fs::create_dir(f.0.join("evidence/state/nested")).unwrap();
    fs::write(f.0.join("evidence/state/store.lock"), "lock").unwrap();
    fs::write(f.0.join("evidence/state/nested/results.trx"), TRX).unwrap();
    assert!(run(&mut r, "trx state/nested/results.trx").contains("REFUSED"));
    assert!(Review::open(&f.0, &f.0.join("evidence/state/nested")).is_err());
    assert!(run(&mut r, "trx tests.dat").contains("passed: 1"));
}

/// Run explicitly with AIDE_REVIEW_CORE_TRX_COPY pointing at the authorized scratch
/// copy, using --ignored --exact core_trx_capture_reconciles_all_cases --nocapture.
/// This dated external capture is intentionally not a default developer dependency.
#[test]
#[ignore = "requires explicit scratch copy of the dated Core producer capture"]
fn core_trx_capture_reconciles_all_cases() {
    let source = std::env::var_os("AIDE_REVIEW_CORE_TRX_COPY").expect("supply scratch copy path");
    let bytes = fs::read(source).unwrap();
    assert_eq!(bytes.len(), 4_240_636);
    assert_eq!(
        hex(&bytes),
        "b10a245a29e0169634f0e43c5e1055eceda299eef17db9ca38a2290989289f53"
    );
    let f = Fixture::new();
    fs::write(f.0.join("evidence/Core.trx"), bytes).unwrap();
    let mut r = f.open();
    let summary = run(&mut r, "trx Core.trx");
    println!("{summary}");
    assert!(summary.contains("raw_results=3123 cases=3123"));
    assert!(
        summary.contains("passed: 3122")
            && summary.contains("not_run: 1")
            && summary.contains("not_recorded: 0")
    );
    let detail = run(&mut r, "trx Core.trx bbc754cc-f116-26f8-5baa-e417741f0a41");
    println!("{detail}");
    assert!(detail.contains("enable Developer Mode or run elevated"));
}

#[test]
fn basis_for_a_disposition_requires_a_current_manifest_in_the_entry_workspace() {
    let f = Fixture::new();
    f.manifest(vec![]);
    let mut r = f.open();
    let root = f.0.canonicalize().unwrap();
    assert!(r.disposition_pin(&root, "b1").is_ok());
    assert!(r.disposition_pin(&root.join("evidence"), "b1").is_err());
    fs::write(root.join("source.rs"), "different").unwrap();
    assert!(r.disposition_pin(&root, "b1").is_err());
}
