//! Exercise the normal CLI with disposable history and pinned evidence.
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
};

struct Fixture(PathBuf);

impl Fixture {
    fn new(name: &str) -> Self {
        let root =
            std::env::temp_dir().join(format!("aide-local-decision-{}-{name}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let fixture = Self(root);
        fs::create_dir(fixture.0.join("evidence")).unwrap();
        fs::write(fixture.0.join("source"), b"original").unwrap();
        let manifest = json!({
            "version": 1,
            "workspace": fixture.0.canonicalize().unwrap(),
            "baseline": "b1",
            "files": [{"path": "source", "sha256": format!("{:x}", Sha256::digest(b"original"))}],
            "reports": [],
        });
        fs::write(fixture.0.join("evidence/b1.json"), manifest.to_string()).unwrap();
        fixture
    }

    fn run(&self, commands: &str) -> String {
        let mut cli = Command::new(env!("CARGO_BIN_EXE_aide-cli"))
            .current_dir(&self.0)
            .args([
                "--workbench",
                "--data",
                "notes",
                "--entries",
                "entries",
                "--evidence",
                "evidence",
            ])
            .env("USERNAME", "claimed-owner")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut input = cli.stdin.take().unwrap();
        input.write_all(commands.as_bytes()).unwrap();
        input.write_all(b"quit\n").unwrap();
        drop(input);
        let output = cli.wait_with_output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

const PREPARE: &str = "work new 1 Review release evidence | independently verified proof\n\
notebook new 1\n\
notebook line Deliverable: review-decision\n\
notebook line Goal: Review the missing proof\n\
notebook line Done when: Record and accept the local review decision\n\
notebook line Not in scope: Implementation, production, release, merge, push, remote approval\n\
notebook line Scope: b1\n\
notebook line Evidence gap: proof-unverified\n\
notebook save\n";

#[test]
fn saved_preview_discloses_scope_but_script_never_confirms_or_accepts() {
    let fixture = Fixture::new("script");
    let output = fixture.run(&format!(
        "disposition decision-template b1 proof-unverified\n\
         {PREPARE}review evidence b1 proofs\n\
         disposition declare 1 2 b1 local-review-v1 proof-unverified | request-producer-evidence\n\
         disposition confirm-decision\n\
         disposition accept-decision 3\n\
         disposition list 1\n"
    ));
    for expected in [
        "LOCAL REVIEW DECISION PREVIEW",
        "Goal: Review the documented evidence gap",
        "Not recorded: no compatible producer report",
        "revision=2",
        "policy=local-review-v1",
        "Goal: Review the missing proof",
        "independently verified proof",
        "fan-out=0",
        if cfg!(windows) {
            "DISPOSITION_TERMINAL_REQUIRED"
        } else {
            "DISPOSITION_PLATFORM_UNSUPPORTED"
        },
        "DISPOSITION_LOCAL_NO_RECEIPT",
        "Not recorded",
    ] {
        assert!(output.contains(expected), "missing {expected}\n{output}");
    }
    let reopened = fixture.run("disposition list 1\n");
    assert!(reopened.contains("Not recorded"), "{reopened}");
}

#[test]
fn rejects_unknown_policy_actor_and_contradictory_or_stale_intent() {
    let fixture = Fixture::new("binding");
    let output = fixture.run(&format!(
        "{PREPARE}disposition declare 1 2 b1 future-v2 proof-unverified | request-producer-evidence\n\
         disposition declare 1 2 b1 local-review-v1 proof-unverified --actor owner | request-producer-evidence\n\
         disposition declare 1 2 b1 local-review-v1 eval-unadjudicated | request-producer-evidence\n\
         notebook branch 1 2\n\
         notebook line Deliverable: implementation\n\
         notebook save\n\
         disposition declare 1 2 b1 local-review-v1 proof-unverified | request-producer-evidence\n\
         disposition declare 1 3 b1 local-review-v1 proof-unverified | request-producer-evidence\n\
         disposition list 1\n"
    ));
    for expected in [
        "DISPOSITION_LOCAL_POLICY",
        "DISPOSITION_LOCAL_USAGE",
        "DISPOSITION_LOCAL_INTENT",
        "DISPOSITION_LOCAL_REVISION_STALE",
        "Not recorded",
    ] {
        assert!(output.contains(expected), "missing {expected}\n{output}");
    }
    assert!(
        !output.contains("LOCAL REVIEW DECISION PREVIEW"),
        "{output}"
    );
}
