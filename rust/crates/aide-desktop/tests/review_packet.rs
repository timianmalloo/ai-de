//! W4 receipts: local retained packets never grant remote or acceptance authority.
//! Class -> sweep -> derive -> prevent: credential screening must not reject
//! risk-category metadata. Swept value inspection and artifact rendering; the
//! credentials-category regression and credential-bearing artifact refusal below
//! distinguish a human judgment label from secret-bearing input. Primary owns
//! the canonical defect register, audit and Proof Pack.
//! Residual: assignments and policy-authorized resolution belong to main/entries;
//! producer-declared base/head, analysis and judgments are not Git attestation.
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
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let p = std::env::temp_dir().join(format!(
            "aide-packet-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(p.join("evidence")).unwrap();
        fs::write(p.join("source.rs"), "new source").unwrap();
        Self(p)
    }
    fn packet(&self) -> Value {
        json!({"version":1,"base":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","head":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","pr":"local-17","groups":[{"id":"routing","boundary":"local dispatch","before":"no packet","after":"packet is readable","intent":"AC-P01","production":["source.rs"],"tests":[],"evidence":["diff"]}],"omissions":["remote checks"],"artifacts":[{"id":"diff","path":"change.diff","sha256":hash(b"-old\n+new"),"kind":"diff"}],"questions":[{"id":"how","question":"how is routing implemented?","answer":"dispatches locally","evidence":["diff"],"inference":"author intent not recorded","absence":"tests not recorded"}],"concerns":[{"id":"privacy","category":"privacy","reason":"boundary changed"}],"judgments":[]})
    }
    fn save(&self, packet: Value) {
        fs::write(self.0.join("evidence/change.diff"), "-old\n+new").unwrap();
        let bytes = serde_json::to_vec(&packet).unwrap();
        fs::write(self.0.join("evidence/packet.json"), &bytes).unwrap();
        let m = json!({"version":1,"workspace":self.0.canonicalize().unwrap(),"baseline":"b1","files":[{"path":"source.rs","sha256":hash(b"new source")}],"reports":[{"id":"pr","kind":"packet","path":"packet.json","sha256":hash(&bytes),"baseline":"b1","producer":"local-reviewer","scope":"src","cohort":"pr-17"}]});
        fs::write(self.0.join("evidence/b1.json"), m.to_string()).unwrap();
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
fn run(r: &mut Review, args: &str) -> String {
    let mut b = Vec::new();
    r.handle(args, &mut b).unwrap();
    String::from_utf8(b).unwrap()
}
#[test]
fn packet_questions_readiness_and_exact_lineage() {
    let f = Fixture::new();
    f.save(f.packet());
    let mut r = f.open();
    let packet = run(&mut r, "b1 packet pr");
    assert!(
        packet.contains("local dispatch")
            && packet.contains("no packet")
            && packet.contains("remote checks"),
        "{packet}"
    );
    assert!(packet.contains("assignment=Not recorded"), "{packet}");
    let q = run(&mut r, "b1 question pr how");
    assert!(
        q.contains("dispatches locally") && q.contains("inference=") && q.contains("diff"),
        "{q}"
    );
    let ready = run(&mut r, "b1 readiness pr");
    assert!(
        ready.contains("privacy")
            && ready.contains("blocked")
            && ready.contains("boundary changed"),
        "{ready}"
    );
    fs::write(f.0.join("source.rs"), "next head").unwrap();
    assert!(run(&mut r, "b1 packet pr").contains("historical/stale"));
    assert!(run(&mut r, "b1 readiness pr").contains("blocked"));
}
#[test]
fn refuses_bad_lineage_links_secrets_and_missing_judgment_actor() {
    let f = Fixture::new();
    for case in 0..5 {
        let mut p = f.packet();
        match case {
            0 => p["head"] = json!("latest"),
            1 => p["questions"][0]["evidence"] = json!(["missing"]),
            2 => p["groups"][0]["after"] = json!("Authorization: Bearer secret-value"),
            3 => {
                p["judgments"] = json!([{"concern":"privacy","outcome":"fixed","actor":"","reason":"done","base":p["base"],"head":p["head"],"owner":null,"follow_up":null}])
            }
            _ => p["artifacts"][0]["path"] = json!("../source.rs"),
        }
        f.save(p);
        let output = run(&mut f.open(), "b1 packet pr");
        assert!(
            output.starts_with("REFUSED review:"),
            "case={case} {output}"
        );
        assert!(!output.contains("secret-value"));
    }
}

#[test]
fn trusted_lookup_refuses_stale_tampered_and_cross_workspace() {
    let f = Fixture::new();
    f.save(f.packet());
    let mut r = f.open();
    let pin = r.packet_baseline(&f.0, "b1", "pr").unwrap();
    assert_eq!(pin.head, "b".repeat(40));
    assert_eq!(pin.base, "a".repeat(40));
    assert_eq!(
        pin.manifest_sha256,
        hash(&fs::read(f.0.join("evidence/b1.json")).unwrap())
    );
    assert_eq!(
        pin.packet_sha256,
        hash(&fs::read(f.0.join("evidence/packet.json")).unwrap())
    );
    assert!(
        r.packet_baseline(&f.0.join("evidence"), "b1", "pr")
            .is_err()
    );
    fs::write(f.0.join("evidence/change.diff"), "tampered").unwrap();
    assert!(r.packet_baseline(&f.0, "b1", "pr").is_err());
    assert!(run(&mut r, "b1 packet pr diff").contains("digest mismatch"));
    f.save(f.packet());
    fs::write(f.0.join("source.rs"), "newer").unwrap();
    assert!(r.packet_baseline(&f.0, "b1", "pr").is_err());
}

#[test]
fn judgments_are_historical_producer_records_and_never_approval() {
    let f = Fixture::new();
    let mut p = f.packet();
    p["concerns"][0]["category"] = json!("credentials");
    p["judgments"] = json!([{"concern":"privacy","outcome":"deferred","actor":"alice","reason":"requires owner","base":p["base"],"head":p["head"],"owner":"bob","follow_up":"ticket-7"}]);
    f.save(p.clone());
    let text = run(&mut f.open(), "b1 readiness pr");
    assert!(
        text.contains("actor=alice")
            && text.contains("ticket-7")
            && text.contains("acceptance=blocked"),
        "{text}"
    );
    p["judgments"][0]["head"] = json!("c".repeat(40));
    f.save(p);
    assert!(run(&mut f.open(), "b1 readiness pr").starts_with("REFUSED"));
}

#[test]
fn packet_read_does_not_create_an_entry_store() {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };
    let f = Fixture::new();
    f.save(f.packet());
    let mut child = Command::new(env!("CARGO_BIN_EXE_aide-cli"))
        .current_dir(&f.0)
        .args(["--workbench", "--evidence", "evidence", "--data", "notes"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"review evidence b1 packet pr\nreview evidence b1 question pr how\nreview evidence b1 readiness pr\nreview evidence b1 packet pr diff\nquit\n").unwrap();
    let output = child.wait_with_output().unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(
        output.status.success(),
        "{text} {}",
        String::from_utf8_lossy(&output.stderr)
    );
    for expected in [
        "local dispatch",
        "dispatches locally",
        "category=privacy",
        "acceptance=blocked",
        "-old",
        "+new",
        "assignment=Not recorded",
    ] {
        assert!(text.contains(expected), "missing {expected}: {text}");
    }
    assert!(!text.contains("REFUSED"), "{text}");
    assert!(!f.0.join("entries").exists());
    println!(
        "CLI receipt: exact base/head packet, cited question, mandatory privacy judgment, blocked acceptance, full retained diff; no assignment created"
    );
}

#[test]
fn real_cli_packet_question_readiness_and_source_drill() {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };
    let f = Fixture::new();
    f.save(f.packet());
    let mut child = Command::new(env!("CARGO_BIN_EXE_aide-cli"))
        .current_dir(&f.0)
        .args([
            "--workbench",
            "--evidence",
            "evidence",
            "--data",
            "notes",
            "--entries",
            "entries",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"investigate new 7 scope\ninvestigate open 7\nreview evidence b1 packet pr\nwork list\nreview assign 8 b1 pr\nwork open 8\nreview assignment\nreview evidence b1 question pr how\nreview evidence b1 readiness pr\nreview evidence b1 packet pr diff\nquit\n").unwrap();
    let output = child.wait_with_output().unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(
        output.status.success(),
        "{text} {}",
        String::from_utf8_lossy(&output.stderr)
    );
    for expected in [
        "local dispatch",
        "dispatches locally",
        "No saved work entries.",
        "Review assignment 8",
        "source=7",
        "base=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "head=bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
        "Packet current",
        "category=privacy",
        "acceptance=blocked",
        "-old",
        "+new",
        "assignment=Not recorded",
    ] {
        assert!(text.contains(expected), "missing {expected}: {text}");
    }
    assert!(!text.contains("REFUSED"), "{text}");
    let mut changed = f.packet();
    changed["head"] = json!("c".repeat(40));
    f.save(changed);
    let mut check = Command::new(env!("CARGO_BIN_EXE_aide-cli"))
        .current_dir(&f.0)
        .args([
            "--workbench",
            "--evidence",
            "evidence",
            "--data",
            "notes",
            "--entries",
            "entries",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    check.stdin.take().unwrap().write_all(b"work open 8\nreview assignment\ndisposition preview 8 b1 HOLD reason | followup\nquit\n").unwrap();
    let result = check.wait_with_output().unwrap();
    let text = String::from_utf8(result.stdout).unwrap();
    assert!(
        result.status.success()
            && text.contains("Historical or unavailable")
            && text.contains("ASSIGNMENT_CHANGED")
            && !text.contains("PREVIEW work=8"),
        "{text}"
    );
    fs::write(f.0.join("source.rs"), "dirty at same head").unwrap();
    let mut reopened = Command::new(env!("CARGO_BIN_EXE_aide-cli"))
        .current_dir(&f.0)
        .args([
            "--workbench",
            "--evidence",
            "evidence",
            "--data",
            "notes",
            "--entries",
            "entries",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    reopened
        .stdin
        .take()
        .unwrap()
        .write_all(b"work open 8\nreview assignment\nreview assign 9 b1 pr\nwork list\nquit\n")
        .unwrap();
    let result = reopened.wait_with_output().unwrap();
    let text = String::from_utf8(result.stdout).unwrap();
    assert!(
        result.status.success()
            && text.contains("Historical or unavailable")
            && text.contains("source=7")
            && !text.contains("work 9:"),
        "{text}"
    );
}

#[test]
fn credential_artifacts_and_unbounded_or_ambiguous_packets_refuse() {
    let f = Fixture::new();
    for case in 0..6 {
        let mut p = f.packet();
        match case {
            0 => {
                p["groups"] = json!(vec![p["groups"][0].clone(); 257]);
            }
            1 => p["groups"][0]["production"] = json!(["uninspected.rs"]),
            2 => p["concerns"][0]["category"] = json!("low-confidence"),
            3 => p["questions"][0]["evidence"] = json!([]),
            4 => p["version"] = json!(2),
            _ => {
                p["artifacts"][0]["sha256"] = json!(hash(b"Authorization: Bearer never-print"));
            }
        }
        f.save(p);
        if case == 5 {
            fs::write(
                f.0.join("evidence/change.diff"),
                "Authorization: Bearer never-print",
            )
            .unwrap();
        }
        let text = run(&mut f.open(), "b1 packet pr");
        assert!(text.starts_with("REFUSED"), "case={case}: {text}");
        assert!(!text.contains("never-print"));
    }
}

#[test]
fn all_mandatory_risk_categories_and_outcomes_keep_actor_reason_and_lineage() {
    let f = Fixture::new();
    let categories = [
        "authority",
        "credentials",
        "destructive-persistence",
        "privacy",
        "release",
        "domain-invariant",
        "architecture",
        "contradictory-intent",
        "incomplete-analysis",
    ];
    for outcome in [
        "fixed",
        "false-positive",
        "intentional",
        "deferred",
        "needs-decision",
    ] {
        let mut p = f.packet();
        p["concerns"] = json!(
            categories
                .iter()
                .map(|c| json!({"id":c,"category":c,"reason":"human review required"}))
                .collect::<Vec<_>>()
        );
        p["judgments"] = json!([{"concern":"authority","outcome":outcome,"actor":"alice","reason":"human reasoning","base":p["base"],"head":p["head"],"owner":"bob","follow_up":"ticket-7"}]);
        f.save(p);
        let text = run(&mut f.open(), "b1 readiness pr");
        assert!(
            text.contains("actor=alice")
                && text.contains(&format!("outcome={outcome}"))
                && text.contains("acceptance=blocked"),
            "{text}"
        );
        for category in categories {
            assert!(text.contains(&format!("category={category}")), "{text}");
        }
    }
}
