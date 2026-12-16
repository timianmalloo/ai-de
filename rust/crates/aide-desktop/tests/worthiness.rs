//! W4 receipts: synthetic retained files, actual CLI, no live data.
//! Oracle: a passing retry must retain failure; an empty mapping must stay missing.
//! 2026-12-16 offline Windows receipt: the CLI test failed before the adapter
//! (unsupported report kind), then passed with the adapter. Command:
//! cargo test --manifest-path rust/Cargo.toml --locked --offline -p aide-desktop
//! --test worthiness --test review_artifacts (20 passed, 1 capture-only ignored).
//! Scope: AC-T01a/b/c producer mapping disclosure, not verified oracle execution.
//! Gaps: independent review, qualified assertion instrumentation, retained old
//! source bytes, actual environment/window attestation, and measured efficiency.
//! Correction class: nested module discovery differs when tests import by path;
//! explicit module path is the control, compiled by both product and adapter tests.
//! Primary owns canonical Proof Pack, audit, graph and defect-class registration.
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Write,
    process::{Command, Stdio},
};
fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}

#[test]
fn cli_worthiness_preserves_retry_missing_and_historical_scope() {
    let root = std::env::temp_dir().join(format!("worthiness-{}", std::process::id()));
    fs::create_dir_all(root.join("evidence")).unwrap();
    let source = b"assert_eq!(actual, expected);\n";
    fs::write(root.join("test.rs"), source).unwrap();
    let trx = r#"<TestRun id="run"><Results><UnitTestResult testId="a" testName="target" executionId="first" outcome="Failed"><Output><Message>expected target</Message></Output></UnitTestResult><UnitTestResult testId="a" testName="target" executionId="retry" outcome="Passed"/><UnitTestResult testId="b" testName="green_without_target" executionId="empty" outcome="Passed"/></Results></TestRun>"#;
    let worth = json!({"trx_report":"tests","environment":"windows-fixture","window":"run-1","considerations":[{"id":"target","reason":"target behavior","assertions":[{"id":"oracle","test_id":"a","source":"test.rs","line":1,"oracle":"actual equals expected","executions":["first","retry"]}]},{"id":"missing","reason":"green test b never asserts target","assertions":[]},{"id":"duplicate","reason":"same oracle candidate","assertions":[{"id":"duplicate-oracle","test_id":"a","source":"test.rs","line":1,"oracle":"actual equals expected","executions":["first","retry"]}]}]});
    let w = worth.to_string();
    fs::write(root.join("evidence/run.trx"), trx).unwrap();
    fs::write(root.join("evidence/worth.json"), &w).unwrap();
    let manifest = json!({"version":1,"workspace":root.canonicalize().unwrap(),"baseline":"b1","files":[{"path":"test.rs","sha256":hash(source)}],"reports":[{"id":"tests","kind":"trx","path":"run.trx","sha256":hash(trx.as_bytes()),"baseline":"b1","producer":"fixture","scope":"component","cohort":"one"},{"id":"worth","kind":"worthiness","path":"worth.json","sha256":hash(w.as_bytes()),"baseline":"b1","producer":"fixture","scope":"component","cohort":"one"}]});
    fs::write(root.join("evidence/b1.json"), manifest.to_string()).unwrap();
    let run = |commands: &str| {
        let mut child = Command::new(env!("CARGO_BIN_EXE_aide-cli"))
            .current_dir(&root)
            .args(["--workbench", "--evidence"])
            .arg(root.join("evidence"))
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
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout).unwrap()
    };
    let commands = "review evidence b1 worthiness worth\nquit\n";
    let text = run(commands);
    assert!(
        text.contains("consideration=target") && text.contains("source=test.rs:1"),
        "{text}"
    );
    assert!(
        text.contains("execution=first outcome=Failed")
            && text.contains("execution=retry outcome=Passed"),
        "{text}"
    );
    assert!(text.contains("missing consideration=missing"), "{text}");
    assert!(text.contains("redundant candidate="), "{text}");
    assert!(
        text.contains("passed=2 denominator=3")
            && text.contains("environment=windows-fixture window=run-1"),
        "{text}"
    );
    assert!(
        text.contains("verified assertion execution=Not recorded"),
        "{text}"
    );
    assert!(text.contains("unmapped execution=empty test=b"), "{text}");
    // Fail closed on forged joins, source ranges, cohorts and duplicate facts.
    for variant in 0..5 {
        let mut bad = worth.clone();
        let mut pins = manifest.clone();
        let expected = match variant {
            0 => {
                bad["considerations"][0]["assertions"][0]["executions"] = json!(["absent"]);
                "execution not recorded"
            }
            1 => {
                bad["considerations"][0]["assertions"][0]["test_id"] = json!("b");
                "test identity mismatch"
            }
            2 => {
                bad["considerations"][0]["assertions"][0]["line"] = json!(99);
                "line outside source"
            }
            3 => {
                pins["reports"][0]["cohort"] = json!("other");
                "incomparable worthiness"
            }
            _ => {
                bad["considerations"][1]["id"] = json!("target");
                "duplicate consideration"
            }
        };
        let bytes = bad.to_string();
        pins["reports"][1]["sha256"] = json!(hash(bytes.as_bytes()));
        fs::write(root.join("evidence/worth.json"), bytes).unwrap();
        fs::write(root.join("evidence/b1.json"), pins.to_string()).unwrap();
        let refusal = run(commands);
        assert!(
            refusal.contains("REFUSED review:") && refusal.contains(expected),
            "{refusal}"
        );
    }
    fs::write(root.join("evidence/worth.json"), &w).unwrap();
    fs::write(root.join("evidence/b1.json"), manifest.to_string()).unwrap();
    fs::write(root.join("test.rs"), "changed baseline").unwrap();
    let mut next = manifest.clone();
    next["baseline"] = json!("b2");
    next["files"][0]["sha256"] = json!(hash(b"changed baseline"));
    for report in next["reports"].as_array_mut().unwrap() {
        report["baseline"] = json!("b2");
    }
    fs::write(root.join("evidence/b2.json"), next.to_string()).unwrap();
    let historical = run(
        "review evidence b1 worthiness worth\nreview evidence b2 worthiness worth\nreview evidence b1 worthiness worth\nquit\n",
    );
    assert!(
        historical.contains("historical") && historical.contains("execution=first outcome=Failed"),
        "{historical}"
    );
    assert!(
        historical.contains("worthiness baseline=b2"),
        "{historical}"
    );
    assert!(
        historical.contains("historical source bytes unavailable"),
        "{historical}"
    );
    assert_eq!(
        historical.matches("worthiness baseline=b1").count(),
        2,
        "{historical}"
    );
    fs::remove_dir_all(root).unwrap();
}
