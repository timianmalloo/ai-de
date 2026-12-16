//! Real offline oracle → retained TRX → public Review projection.
//! Primary owns audit/graph/proof registration and independent acceptance.
//!
//! Receipt (Windows, 2026-12-16): locked offline Cargo command below ran
//! 21 passing tests; two ignored entries are the child oracle (executed twice
//! by this journey) and the pre-existing opt-in Core capture. No .NET required.
//! cargo test --manifest-path rust/Cargo.toml --locked --offline -p aide-desktop
//! --test assertion_trace --test worthiness --test review_artifacts -- --nocapture
//! Red: original adapter refused authorization JSON (0 passed, 1 failed).
//! Rendered-surface red: authorization-shaped output was wholly redacted by
//! the CLI privacy boundary. Control: actual CLI output must contain the
//! observed assertion and its measurements. Use producer-policy for the label;
//! do not relax the credential scanner. Primary should register this defect
//! class: diagnostic policy labels can accidentally resemble credentials.
//! Latest observed oracle runtime: 1900 ns; no actual monetary cost recorded.
//! The 7 microUSD case is synthetic display coverage, never measured spend.
//! Gaps: producer signing/attestation, environment attestation, independent
//! review and real application-suite instrumentation remain outside this test.
//! Policy is explicit pinned producer authorization within the opt-in root.
//! Plan/actual: ground → red → implement → CLI regression; zero agent fan-out.
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Write,
    process::{Command, Stdio},
    time::Instant,
};
fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}

#[test]
#[ignore = "child oracle invoked explicitly by assertion_trace_journey"]
fn trace_oracle() {
    let mut trace: Value =
        serde_json::from_str(&std::env::var("ASSERTION_TRACE_INPUT").unwrap()).unwrap();
    let actual: i32 = std::env::var("ORACLE_ACTUAL").unwrap().parse().unwrap();
    let start = Instant::now();
    let result = std::panic::catch_unwind(|| assert_eq!(actual, 4));
    trace["result"] = json!(if result.is_ok() { "Passed" } else { "Failed" });
    trace["runtime_ns"] = json!(start.elapsed().as_nanos() as u64);
    println!("AIDE_ASSERTION_V1 {trace}");
}

#[test]
fn assertion_trace_journey() {
    let root = std::env::temp_dir().join(format!("assertion-trace-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::create_dir(root.join("evidence")).unwrap();
    // Pin the actual oracle source, including its executed assertion line.
    let source = include_bytes!("assertion_trace.rs");
    fs::write(root.join("oracle.rs"), source).unwrap();
    let line = std::str::from_utf8(source)
        .unwrap()
        .lines()
        .position(|s| s.contains("catch_unwind(|| assert_eq!"))
        .unwrap()
        + 1;
    let base = json!({"producer":"local-rust-oracle","run_id":"run","assertion_id":"sum","test_id":"test","execution_id":"attempt","source":"oracle.rs","sha256":hash(source),"line":line,"oracle":"actual equals four","environment":"local-offline","window":"invocation-1","result":"Passed"});
    let execute = |actual: &str| {
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", "trace_oracle", "--nocapture"])
            .env("ASSERTION_TRACE_INPUT", base.to_string())
            .env("ORACLE_ACTUAL", actual)
            .output()
            .unwrap();
        assert!(output.status.success());
        let stdout = String::from_utf8(output.stdout).unwrap();
        serde_json::from_str::<Value>(
            stdout
                .lines()
                .find_map(|l| l.strip_prefix("AIDE_ASSERTION_V1 "))
                .unwrap(),
        )
        .unwrap()
    };
    let observed = execute("4");
    let failed = execute("5");
    assert_eq!(failed["result"], "Failed");
    let worth = json!({"trx_report":"tests","environment":"local-offline","window":"invocation-1","authorized_trace_producers":["local-rust-oracle"],"considerations":[{"id":"target","reason":"real equality oracle","assertions":[{"id":"sum","test_id":"test","source":"oracle.rs","line":line,"oracle":"actual equals four","executions":["attempt"]}]}]});
    let project_raw = |text: &str, assessment: &Value, outcome: &str, channel: &str| {
        let trx = format!(
            "<TestRun id=\"run\"><Results><UnitTestResult testId=\"test\" testName=\"oracle\" executionId=\"attempt\" outcome=\"{outcome}\"><Output><{channel}><![CDATA[{text}]]></{channel}></Output></UnitTestResult></Results></TestRun>"
        );
        let w = assessment.to_string();
        fs::write(root.join("evidence/run.trx"), &trx).unwrap();
        fs::write(root.join("evidence/worth.json"), &w).unwrap();
        let manifest = json!({"version":1,"workspace":root.canonicalize().unwrap(),"baseline":"b1","files":[{"path":"oracle.rs","sha256":hash(source)}],"reports":[{"id":"tests","kind":"trx","path":"run.trx","sha256":hash(trx.as_bytes()),"baseline":"b1","producer":"local-rust-oracle","scope":"component","cohort":"one"},{"id":"worth","kind":"worthiness","path":"worth.json","sha256":hash(w.as_bytes()),"baseline":"b1","producer":"local-rust-oracle","scope":"component","cohort":"one"}]});
        fs::write(root.join("evidence/b1.json"), manifest.to_string()).unwrap();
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
            .write_all(b"review evidence b1 worthiness worth\nquit\n")
            .unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout).unwrap()
    };
    let project = |trace: Option<&Value>, assessment: &Value, outcome: &str| {
        let text = trace
            .map(|t| format!("AIDE_ASSERTION_V1 {t}"))
            .unwrap_or_default();
        project_raw(&text, assessment, outcome, "StdOut")
    };
    let positive = project(Some(&observed), &worth, "Passed");
    assert!(
        positive.contains("observed assertion=sum execution=attempt result=Passed"),
        "{positive}"
    );
    assert!(
        positive.contains("runtime_ns=") && positive.contains("cost=Not recorded"),
        "{positive}"
    );
    println!(
        "oracle runtime_ns={} (measured); cost not recorded",
        observed["runtime_ns"]
    );
    let trace_text = format!("AIDE_ASSERTION_V1 {observed}");
    assert!(
        !project_raw(&trace_text, &worth, "Passed", "Message").contains("observed assertion=sum")
    );
    assert!(
        project_raw(
            &format!("{trace_text}\n{trace_text}"),
            &worth,
            "Passed",
            "StdOut"
        )
        .contains("duplicate qualifying assertion trace")
    );
    assert!(
        project_raw("AIDE_ASSERTION_V1 {}", &worth, "Passed", "StdOut")
            .contains("invalid assertion trace")
    );
    assert!(
        project_raw(
            &format!("AIDE_ASSERTION_V1 {}", "x".repeat(4097)),
            &worth,
            "Passed",
            "StdOut"
        )
        .contains("assertion trace bound exceeded")
    );
    assert!(
        project_raw(
            &vec![trace_text.as_str(); 4097].join("\n"),
            &worth,
            "Passed",
            "StdOut"
        )
        .contains("assertion trace bound exceeded")
    );
    let negative = project(Some(&failed), &worth, "Failed");
    assert!(
        negative.contains("observed assertion=sum execution=attempt result=Failed"),
        "{negative}"
    );
    for field in [
        "producer",
        "run_id",
        "assertion_id",
        "test_id",
        "execution_id",
        "source",
        "sha256",
        "line",
        "oracle",
        "environment",
        "window",
        "result",
    ] {
        let mut substituted = observed.clone();
        substituted[field] = if field == "line" {
            json!(99999)
        } else {
            json!("substitute")
        };
        let text = project(Some(&substituted), &worth, "Passed");
        assert!(!text.contains("observed assertion=sum"), "{field}: {text}");
    }
    let mut unauthorized = worth.clone();
    unauthorized
        .as_object_mut()
        .unwrap()
        .remove("authorized_trace_producers");
    assert!(!project(Some(&observed), &unauthorized, "Passed").contains("observed assertion=sum"));
    assert!(!project(None, &worth, "Passed").contains("observed assertion=sum"));
    let mut measured = observed.clone();
    measured["cost_microusd"] = json!(7);
    assert!(project(Some(&measured), &worth, "Passed").contains("cost=7 microUSD"));
    measured.as_object_mut().unwrap().remove("runtime_ns");
    assert!(project(Some(&measured), &worth, "Passed").contains("runtime_ns=Not recorded"));
    measured["runtime_ns"] = json!(-1);
    assert!(project(Some(&measured), &worth, "Passed").contains("invalid assertion trace"));
    fs::remove_dir_all(root).unwrap();
}
