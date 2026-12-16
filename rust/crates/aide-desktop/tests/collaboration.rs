//! W4 acceptance through the real workbench dispatcher and copied producer records.

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "aide-coord-{}-{}-{}",
            std::process::id(),
            now(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        Self(root)
    }

    fn write(&self, path: &str, body: impl AsRef<[u8]>) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
    }

    fn json(&self, path: &str, row: Value) {
        self.write(path, format!("{row}\n"));
    }

    fn log(&self, path: &str, rows: &[Value]) {
        let content: String = rows.iter().map(|row| format!("{row}\n")).collect();
        self.write(path, content);
    }

    fn git(&self, args: &[&str]) -> String {
        let out = Command::new("git")
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap().trim().into()
    }

    fn leader(&self, epoch: u64, expires_at: u64) {
        self.json(
            "leader-fixture.json",
            json!({"leader":"lead","epoch":epoch,
            "pinned_at":now()-5,"expires_at":expires_at,"host":"codex","worktree":"primary"}),
        );
        let oid = self.git(&["hash-object", "-w", "--no-filters", "leader-fixture.json"]);
        self.git(&["update-ref", "refs/coord/leader", &oid]);
    }

    fn cli(&self, lines: &str) -> String {
        let mut cli = Command::new(env!("CARGO_BIN_EXE_aide-cli"))
            .current_dir(&self.0)
            .args(["--workbench", "--data", "notes"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut input = cli.stdin.take().unwrap();
        writeln!(input, "{lines}\nexit").unwrap();
        drop(input);
        let out = cli.wait_with_output().unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap()
    }

    fn runner(&self, started: bool) {
        let base = "7890abcdef1234567890abcdef1234567890abcd";
        let prompt = concat!(
            "launcher text is not a rendered field\n\nGoal state\nGoal: Inspect the parser\n",
            "Done when: Receipts supplied\nNot in scope: Network\nTier: T1\nFan-out cap: 0\n",
            "Context ceiling: 400000\nMain-line budget: 40\n\n",
            "Contract slot\nwidth_cap: 1\ntermination: Three files remaining\n",
            "deadline: 600\nfallback: Return findings\n"
        );
        let manifest = json!({"schema":"coord-prepared/1","run_id":"run-x","owner":"lead",
            "parallelism":1,"base":base,"contract_sha256":"0".repeat(64),"created_at":now()-60,
            "workers":[{"session":"worker","harness":"codex","branch":"work-parser",
                "worktree":"C:/private/FIXTURE-WORKTREE",
                "argv":["C:/private/host.exe","--token","SUPPRESSED-ARGV"],
                "transport":"acp","deadline_seconds":600,"output_limit":16384,"fallback":"Return findings",
                "binding_files":["AGENTS.md"],"required_capabilities":{"worktree_isolation":"enforced",
                   "instructions":"observed-only","hooks":"enforced","permissions":"enforced"},
                "evidence":[{"kind":"file","path":"docs/proof.md","max_bytes":4096},{"kind":"commit"}],
                "prompts":["al-fixture"],"prompt_texts":[prompt]}]});
        let hash = format!("{:x}", Sha256::digest(manifest.to_string().as_bytes()));
        self.json(".git/coord-runs/run-x/manifest.json", manifest);
        let event = |seq, at, state, worker| {
            json!({"kind":"runner","session":"lead","agent":"lead",
            "wi":"run-x","path":"-","at":at,"seq":seq,"run_id":"run-x","state":state,"worker":worker,
            "usage":"not recorded","cost":"not recorded"})
        };
        let mut prepared = event(1, now() - 40, "prepared", None::<&str>);
        prepared["manifest_sha256"] = json!(hash);
        prepared["base"] = json!(base);
        let mut rows = vec![prepared];
        if started {
            let qualification = "1".repeat(64);
            self.json(
                ".git/coord-runs/run-x/started.json",
                json!({"owner":"lead","epoch":6,
                "at":now()-30,"qualification_sha256":qualification}),
            );
            let mut admission = event(2, now() - 30, "started", None);
            admission["epoch"] = json!(6);
            admission["qualification_sha256"] = json!(qualification);
            rows.push(admission);
            let mut started = event(3, now() - 29, "worker_started", Some("worker"));
            started["harness"] = json!("codex");
            rows.push(started);
            let mut finished = event(4, now() - 20, "worker_finished", Some("worker"));
            finished["result"] = json!({"session":"worker","state":"ready_for_review",
                "transport":{"outcome":"complete","session_id":"observed-transport",
                    "stdout":"SUPPRESSED-TRANSCRIPT"},
                "receipts":[{"kind":"file","path":"docs/proof.md","bytes":15,"sha256":"2".repeat(64)},
                    {"kind":"commit","commit":"3".repeat(40)}]});
            rows.push(finished);
        }
        self.log(".agents/log/lead.jsonl", &rows);
        for id in ["worker", "peer"] {
            self.log(
                &format!(".agents/log/{id}.jsonl"),
                &[
                    json!({"kind":"session-start","session":id,"agent":id,"wi":"WI-0",
                    "at":now()-50,"seq":1,"path":"-","worktree":"w","tree":"worktree"}),
                    json!({"kind":"heartbeat","session":id,"agent":id,"wi":"WI-1",
                    "at":now()-10,"seq":2,"path":"-","host":"codex","calls":0,"files":0,
                    "tokens":"not recorded","since":null,"leader_renewed":null}),
                ],
            );
        }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn includes(output: &str, expected: &[&str]) {
    for item in expected {
        assert!(output.contains(item), "missing {item:?} in {output}");
    }
}

#[test]
fn presence_and_stop_distinguish_owned_peer_native_and_unknown() {
    let f = Fixture::new();
    f.git(&["init"]);
    f.leader(7, now() + 180);
    f.runner(true);
    f.json(
        "copied/subagents/agent-child.meta.json",
        json!({
            "agentType":"general-purpose","parentAgentId":"native-parent","toolUseId":"tool-123"
        }),
    );
    let result = f.cli("coord leader\ncoord status peer\ncoord stop peer\ncoord stop worker run-x\ncoord stop missing\ncoord native copied/subagents/agent-child.meta.json");
    includes(
        &result,
        &[
            "Leader: lead | epoch 7 | live",
            "Presence: fresh heartbeat",
            "Progress: stalled",
            "Tokens: Not recorded",
            "registered session (peer view)",
            "peer stop request",
            "runner-owned cross-harness child",
            "owned-process control",
            "Stop acknowledgment: Not recorded",
            "Relationship: Not recorded",
            "native sub-agent",
            "native-parent",
            "tool-123",
        ],
    );
    assert!(!result.contains("FIXTURE-WORKTREE"));
}

#[test]
fn dispatch_exposes_contract_but_blocks_qualification_stale_epoch_and_ack() {
    let f = Fixture::new();
    f.git(&["init"]);
    f.leader(7, now() + 180);
    f.runner(false);
    f.write("brief.md", "before\n");
    let pinned = f.git(&["hash-object", "--no-filters", "brief.md"]);
    f.log(".agents/requests.jsonl", &[
        json!({"kind":"request-add","id":"req-seam","at":now()-40,"session":"lead","agent":"lead",
            "from":"lead","to":"worker","text":"Inspect the brief","path":"brief.md","contract":"Inspect parser",
            "deadline_at":now()+60,"fallback":"Return findings"}),
        json!({"kind":"request-receive","id":"req-seam","at":now()-39,"session":"worker","agent":"worker"}),
        json!({"kind":"request-ack","id":"req-seam","at":now()-38,"session":"worker","agent":"worker","blob":pinned}),
        json!({"kind":"request-add","id":"req-decision","at":now()-37,"session":"worker","agent":"worker",
            "from":"worker","to":"lead","text":"Choose the parser","reason":"decision-request","path":"",
            "deadline_at":now()+60,"fallback":"Return findings"}),
        json!({"kind":"request-resolve","id":"req-decision","at":now()-36,"session":"lead","agent":"lead",
            "resolution":"Ruling 42"}),
        json!({"kind":"request-resolve","id":"req-seam","at":now()-35,"session":"lead","agent":"lead",
            "resolution":"Reviewed the previous brief"}),
    ]);
    f.write("docs/notes/rulings.md",
        "### Ruling 42 — Use the parser\n\nBody stays private.\n\n- request: req-decision · ruled by: lead · at: 2026-12-16T00:00:00Z\n");
    includes(
        &f.cli("coord request req-seam"),
        &["ACK currentness: current"],
    );
    f.write("brief.md", "after\n");
    let result = f.cli("coord dispatch run-x 6\ncoord request req-decision");
    includes(
        &result,
        &[
            "Inspect the parser",
            "Network",
            "Fan-out cap: 0",
            "Context ceiling: 400000",
            "Output limit: 16384 bytes",
            "Deadline: 600 s",
            "Three files remaining",
            "Return findings",
            "docs/proof.md",
            "commit",
            "Allowed tools: Not recorded",
            "Qualification: Not checked",
            "COORD-STALE-EPOCH",
            "COORD-STALE-ACK",
            "Dispatch blocked",
            "Ruling 42",
            "docs/notes/rulings.md:1",
            "Human consent: Not recorded",
        ],
    );
    assert!(!result.contains("SUPPRESSED-ARGV"));
    f.leader(7, now() - 1);
    includes(
        &f.cli("coord dispatch run-x 7"),
        &["COORD-LEADER-EXPIRED", "Dispatch blocked"],
    );
}

#[test]
fn intent_to_start_and_inconsistent_results_do_not_become_observed_spawn_or_readiness() {
    let f = Fixture::new();
    f.git(&["init"]);
    f.runner(true);
    let path = f.0.join(".agents/log/lead.jsonl");
    let before = fs::read_to_string(&path).unwrap();
    f.write(
        ".agents/log/lead.jsonl",
        before.replace(
            "\"session_id\":\"observed-transport\"",
            "\"session_id\":null",
        ),
    );
    let result = f.cli("coord run run-x\ncoord stop worker run-x");
    includes(
        &result,
        &["Spawn: Not recorded", "Review-ready: Not checked"],
    );
    assert!(!result.contains("runner-owned cross-harness child"));
    assert!(!result.contains("Transport-complete: recorded"));
    assert!(!result.contains("Review-ready: recorded"));
    let after = fs::read_to_string(path).unwrap();
    assert_eq!(
        after,
        before.replace(
            "\"session_id\":\"observed-transport\"",
            "\"session_id\":null",
        )
    );
}

#[test]
fn copied_git_pointer_cannot_select_another_checkouts_ledger() {
    let outside = Fixture::new();
    outside.git(&["init"]);
    outside.log(
        ".agents/log/worker.jsonl",
        &[json!({
            "kind":"session-start","session":"worker","agent":"worker","wi":"WI-0","path":"-",
            "at":now(),"seq":1
        })],
    );
    let f = Fixture::new();
    f.write(
        ".git",
        format!("gitdir: {}\n", outside.0.join(".git").display()),
    );
    let result = f.cli("coord status worker");
    includes(&result, &["COORD-SCOPE", "Relationship: Not recorded"]);
    assert!(!result.contains("registered session"));
}

#[test]
fn genuine_linked_checkout_can_find_the_primary_coordination_records() {
    let primary = Fixture::new();
    primary.git(&["init", "-b", "main"]);
    primary.git(&[
        "-c",
        "user.name=fixture",
        "-c",
        "user.email=fixture@example.invalid",
        "commit",
        "--allow-empty",
        "-m",
        "fixture",
    ]);
    primary.runner(false);
    primary.leader(7, now() + 180);
    let linked = Fixture::new();
    primary.git(&["worktree", "add", "--detach", linked.0.to_str().unwrap()]);
    let result = linked.cli("coord leader\ncoord status peer\ncoord run run-x");
    includes(
        &result,
        &[
            "Leader: lead | epoch 7 | live",
            "Registration: .agents/log/peer.jsonl:1",
            "Preparation hash matched",
            "Expected artifact: docs/proof.md",
        ],
    );
}

#[test]
fn reparse_or_link_ancestors_and_unbound_manifests_are_refused() {
    let f = Fixture::new();
    let outside = Fixture::new();
    outside.json(
        "subagents/agent-child.meta.json",
        json!({"parentAgentId":"OUTSIDE-PARENT"}),
    );
    let link = f.0.join("linked");
    #[cfg(windows)]
    assert!(
        Command::new("cmd.exe")
            .args(["/d", "/c", "mklink", "/J"])
            .arg(&link)
            .arg(&outside.0)
            .output()
            .unwrap()
            .status
            .success()
    );
    #[cfg(unix)]
    std::os::unix::fs::symlink(&outside.0, &link).unwrap();
    f.git(&["init"]);
    f.runner(true);
    let manifest = ".git/coord-runs/run-x/manifest.json";
    let mut data: Value = serde_json::from_slice(&fs::read(f.0.join(manifest)).unwrap()).unwrap();
    data["workers"][0]["fallback"] = json!("UNBOUND-FALLBACK");
    f.json(manifest, data);
    let result =
        f.cli("coord native linked/subagents/agent-child.meta.json\ncoord dispatch run-x 6");
    includes(
        &result,
        &["COORD-SCOPE", "COORD-BINDING", "Dispatch blocked"],
    );
    for withheld in ["OUTSIDE-PARENT", "UNBOUND-FALLBACK"] {
        assert!(!result.contains(withheld));
    }
    #[cfg(windows)]
    fs::remove_dir(&link).unwrap();
    #[cfg(unix)]
    fs::remove_file(&link).unwrap();
}

#[test]
fn recorded_join_head_can_be_checked_without_accepting_the_work() {
    let f = Fixture::new();
    f.git(&["init", "-b", "main"]);
    f.git(&[
        "-c",
        "user.name=fixture",
        "-c",
        "user.email=fixture@example.invalid",
        "commit",
        "--allow-empty",
        "-m",
        "fixture",
    ]);
    let head = f.git(&["rev-parse", "HEAD"]);
    f.json(
        ".agents/joins/join-x.json",
        json!({
            "shortname":"join-x","session":"lead","branch":"main","merging":"worker","pid":50,
            "started":"2026-12-16T00:00:00Z","steps":[{
                "step":7,"what":"commit","status":"ok","exit_code":0,"command":[],
                "started":"2026-12-16T00:00:01Z","ended":"2026-12-16T00:00:02Z"}],
            "complete":{"status":"ok","branch":"main","head":head,"built":false,"pushed":false,
                "at":"2026-12-16T00:00:03Z"}
        }),
    );
    let result = f.cli("coord recover join-x");
    includes(
        &result,
        &[
            "Join completion: recorded",
            &head,
            "Integrated: recorded join HEAD reaches refs/heads/main",
            "Accepted: Not recorded",
        ],
    );
}

#[test]
fn interrupted_join_and_runner_receipts_keep_evidence_separate_from_acceptance() {
    let f = Fixture::new();
    f.git(&["init"]);
    f.leader(7, now() + 180);
    f.runner(true);
    let step = |number, label, status, exit_code| {
        json!({"step":number,"what":label,
        "status":status,"exit_code":exit_code,"command":["SUPPRESSED-COMMAND"],
        "started":"2026-12-16T00:00:00Z","ended":null})
    };
    let original = json!({"shortname":"join-x","session":"lead","branch":"main","merging":"work-parser",
        "pid":33,"started":"2026-12-16T00:00:00Z","steps":[step(2,"merge","ok",Some(0)),
           step(7,"commit","ok",Some(0)),step(8,"gates","running",None)]});
    f.json(
        ".agents/joins/join-x.20261216T000000Z.json",
        original.clone(),
    );
    let mut recovery = original;
    recovery["previous"] = json!("join-x.20261216T000000Z.json");
    recovery["steps"] = json!([step(0, "leader fence", "ok", Some(0))]);
    f.json(".agents/joins/join-x.json", recovery);
    let result =
        f.cli("coord run run-x\ncoord recover join-x\ncoord recover join-x.20261216T000000Z");
    includes(
        &result,
        &[
            "Transport-complete: recorded",
            "Evidence-present: recorded",
            "Review-ready: recorded",
            "Accepted: Not recorded",
            "Integrated: Not checked",
            "Join completion: Not recorded",
            "step 8 | gates | running",
            "step 7 | commit | ok",
            "join-x.20261216T000000Z",
            ".agents/log/lead.jsonl:4",
            "No action replayed",
        ],
    );
    for secret in ["SUPPRESSED-COMMAND", "SUPPRESSED-TRANSCRIPT"] {
        assert!(!result.contains(secret));
    }
    assert!(!f.0.join(".git/coord-runs/run-x/finished.json").exists());
}

#[test]
fn absent_malformed_oversize_and_unsafe_sources_fail_without_disclosure() {
    let f = Fixture::new();
    includes(
        &f.cli("coord status nobody\ncoord request ../outside"),
        &["Relationship: Not recorded", "COORD-USAGE"],
    );
    f.write(
        ".agents/log/worker.jsonl",
        "{invalid payload SUPPRESSED-RAW\n",
    );
    f.write(".agents/requests.jsonl", vec![b'x'; 8 * 1024 * 1024 + 1]);
    f.json(
        "copied/subagents/agent-child.meta.json",
        json!({
            "parentAgentId":"p\u{001b}SUPPRESSED","toolUseId":"token=SECRET"
        }),
    );
    let result = f.cli("coord status worker\ncoord request req-x\ncoord native copied/subagents/agent-child.meta.json");
    includes(
        &result,
        &["COORD-BAD-RECORD", "COORD-LIMIT", "Parent: Not recorded"],
    );
    for secret in ["SUPPRESSED", "SECRET", "\u{001b}"] {
        assert!(!result.contains(secret));
    }
}
