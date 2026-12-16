use serde_json::{Value, json};
use std::{
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
};
static NEXT: AtomicUsize = AtomicUsize::new(0);
fn dir() -> PathBuf {
    std::env::temp_dir().join(format!(
        "aide-mcp-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::SeqCst)
    ))
}
fn run(args: &[&str], input: &str) -> (bool, String) {
    let mut p = Command::new(env!("CARGO_BIN_EXE_aide-mcp"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    p.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let o = p.wait_with_output().unwrap();
    (o.status.success(), String::from_utf8(o.stdout).unwrap())
}
fn call(id: i32, name: &str, args: Value) -> String {
    format!(
        "{}\n",
        json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":{"name":name,"arguments":args}})
    )
}
#[test]
fn discovery_and_denied() {
    let (_, out) = run(
        &[],
        include_str!("../../../../tests/fixtures/rust-port/legacy/mcp-discovery/requests.ndjson"),
    );
    let v: Vec<Value> = out
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(v.len(), 2);
    assert_eq!(v[0]["result"]["protocolVersion"], "2024-11-05");
    assert_eq!(v[1]["result"]["tools"].as_array().unwrap().len(), 5);
    let (_, out) = run(
        &[],
        &call(
            3,
            "aide_board_post",
            json!({"kind":"question","content":"x"}),
        ),
    );
    assert!(out.contains("not an AI-DE session"));
}
#[test]
fn isolated_persistence_replay_and_refusals() {
    let d = dir();
    let ds = d.to_str().unwrap();
    assert!(run(&["--init-local", ds, "--session", "alice"], "").0);
    let args = [
        "--local",
        ds,
        "--session",
        "alice",
        "--generation",
        "1",
        "--allow-write",
    ];
    let post = call(
        1,
        "aide_board_post",
        json!({"kind":"question","content":"hello"}),
    );
    let first = run(&args, &post).1;
    assert!(first.contains("Accepted"));
    assert_eq!(first, run(&args, &post).1);
    assert!(
        run(
            &args,
            &call(
                1,
                "aide_board_post",
                json!({"kind":"question","content":"changed"})
            )
        )
        .1
        .contains("request ID reused")
    );
    let read = run(&args, &call(2, "aide_board_read", json!({}))).1;
    assert!(read.contains("hello"));
    assert!(read.contains("alice"));
    assert!(
        run(
            &args,
            &call(3, "aide_whoami", json!({"session_id":"mallory"}))
        )
        .1
        .contains("unknown argument")
    );
    assert!(
        run(
            &[
                "--local",
                ds,
                "--session",
                "alice",
                "--generation",
                "0",
                "--allow-write"
            ],
            &call(4, "aide_board_read", json!({}))
        )
        .1
        .contains("stale")
    );
    assert!(
        run(
            &[
                "--local",
                ds,
                "--session",
                "mallory",
                "--generation",
                "1",
                "--allow-write"
            ],
            &call(5, "aide_board_read", json!({}))
        )
        .1
        .contains("denied")
    );
    assert!(
        run(
            &args,
            &call(6, "aide_episode_open", json!({"goal":"g","done_when":"d"}))
        )
        .1
        .contains("Episode declared")
    );
    assert!(
        run(
            &args,
            &call(
                7,
                "aide_episode_close",
                json!({"outcome":"completed","artifacts":["docs/proof/x.md"]})
            )
        )
        .1
        .contains("Episode closed")
    );
    assert!(
        run(
            &args,
            &call(
                8,
                "aide_board_post",
                json!({"kind":"reply","content":"x","parent_message_id":"missing"})
            )
        )
        .1
        .contains("orphan")
    );
    let (_, malformed) = run(
        &[],
        "{bad\n{\"jsonrpc\":\"2.0\",\"id\":9,\"method\":\"unknown\"}\n",
    );
    assert!(malformed.contains("-32700"));
    assert!(malformed.contains("-32601"));
    std::fs::remove_dir_all(d).unwrap();
}
#[test]
fn concurrent_replay_isolation_bounds_and_crash_after_reply() {
    use std::io::{BufRead, BufReader};
    let d = dir();
    let ds = d.to_str().unwrap();
    assert!(run(&["--init-local", ds, "--session", "alice"], "").0);
    let post = call(
        20,
        "aide_board_post",
        json!({"kind":"breadcrumb","content":"exactly once"}),
    );
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let ds = ds.to_string();
            let post = post.clone();
            std::thread::spawn(move || {
                run(
                    &[
                        "--local",
                        &ds,
                        "--session",
                        "alice",
                        "--generation",
                        "1",
                        "--allow-write",
                    ],
                    &post,
                )
                .1
            })
        })
        .collect();
    let replies: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert!(replies[0].contains("Accepted"));
    assert!(replies.iter().all(|s| s == &replies[0]));
    let args = [
        "--local",
        ds,
        "--session",
        "alice",
        "--generation",
        "1",
        "--allow-write",
    ];
    let read = run(&args, &call(21, "aide_board_read", json!({}))).1;
    let v: Value = serde_json::from_str(&read).unwrap();
    let page: Value =
        serde_json::from_str(v["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(page["total"], 1);
    assert_eq!(page["messages"][0]["from"], "alice");
    let mut child = Command::new(env!("CARGO_BIN_EXE_aide-mcp"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let crash = call(
        22,
        "aide_episode_open",
        json!({"goal":"crash","done_when":"reply"}),
    );
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(crash.as_bytes())
        .unwrap();
    let mut line = String::new();
    BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    child.kill().unwrap();
    child.wait().unwrap();
    assert_eq!(line, run(&args, &crash).1);
    assert!(
        run(
            &["--local", ds, "--session", "alice", "--generation", "1"],
            &call(
                23,
                "aide_board_post",
                json!({"kind":"question","content":"denied"})
            )
        )
        .1
        .contains("denied")
    );
    assert!(
        run(
            &args,
            &call(
                24,
                "aide_episode_close",
                json!({"outcome":"completed","artifacts":["../escape"]})
            )
        )
        .1
        .contains("invalid evidence")
    );
    let huge = format!(
        "{}\n{}",
        "x".repeat(65537),
        call(25, "aide_whoami", json!({}))
    );
    let bounded = run(&args, &huge).1;
    assert_eq!(bounded.lines().count(), 2);
    assert!(bounded.contains("input frame exceeds"));
    let other = dir();
    assert!(
        run(
            &[
                "--init-local",
                other.to_str().unwrap(),
                "--session",
                "alice"
            ],
            ""
        )
        .0
    );
    assert!(
        run(
            &[
                "--local",
                other.to_str().unwrap(),
                "--session",
                "alice",
                "--generation",
                "1"
            ],
            &call(21, "aide_board_read", json!({}))
        )
        .1
        .contains("no messages")
    );
    std::fs::remove_dir_all(d).unwrap();
    std::fs::remove_dir_all(other).unwrap();
}
#[test]
fn duplicate_fields_refuse_and_supersession_is_durable() {
    let (_, out) = run(
        &[],
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"method\":\"tools/list\"}\n",
    );
    assert!(out.contains("-32700"));
    let d = dir();
    let ds = d.to_str().unwrap();
    assert!(run(&["--init-local", ds, "--session", "alice"], "").0);
    let args = [
        "--local",
        ds,
        "--session",
        "alice",
        "--generation",
        "1",
        "--allow-write",
    ];
    run(
        &args,
        &call(
            1,
            "aide_episode_open",
            json!({"goal":"first","done_when":"first"}),
        ),
    );
    run(
        &args,
        &call(
            2,
            "aide_episode_open",
            json!({"goal":"second","done_when":"second"}),
        ),
    );
    let db = rusqlite::Connection::open(d.join("local-mcp.sqlite")).unwrap();
    let n:i64=db.query_row("SELECT count(*) FROM events WHERE kind='episode-close' AND json_extract(body,'$.attrs.outcome')='superseded'",[],|r|r.get(0)).unwrap();
    assert_eq!(n, 1);
    drop(db);
    let (_, who) = run(&args, &call(3, "aide_whoami", json!({})));
    let who: Value = serde_json::from_str(&who).unwrap();
    let who: Value =
        serde_json::from_str(who["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(who["episode"]["kind"], "episode-open");
    assert_eq!(who["episode"]["record"]["attrs"]["goal"], "second");
    std::fs::remove_dir_all(d).unwrap();
}
#[test]
fn legacy_checker_accepts_real_capture_and_help_is_explicit() {
    let d = dir();
    std::fs::create_dir(&d).unwrap();
    let (_, out) = run(
        &[],
        include_str!("../../../../tests/fixtures/rust-port/legacy/mcp-discovery/requests.ndjson"),
    );
    let capture = d.join("stdout.ndjson");
    std::fs::write(&capture, out).unwrap();
    let check = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../tests/fixtures/rust-port/legacy/mcp-discovery/check_stdout.py");
    let result = Command::new("python")
        .arg(check)
        .arg(capture)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let (ok, help) = run(&["--help"], "");
    assert!(ok);
    assert!(help.contains("--allow-write"));
    assert!(help.contains("No environment/client identity is trusted"));
    std::fs::remove_dir_all(d).unwrap();
}
