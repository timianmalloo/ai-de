#[path = "../src/bin/aide-cli/clients.rs"]
mod clients;
#[path = "../src/bin/aide-cli/command_line.rs"]
mod command_line;

use clients::Clients;
use rusqlite::Connection;
use serde_json::{Value, json};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let path = std::env::temp_dir().join(format!(
            "aide-recovery-tool-clients-{}-{}-{}",
            std::process::id(),
            now.as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        fs::write(path.join("source.rs"), "fn fixture() {}\n").unwrap();
        Self(path)
    }

    fn clients(&self) -> Clients {
        Clients::for_test(
            &self.0,
            Path::new(env!("CARGO_BIN_EXE_aide-mcp")).parent().unwrap(),
        )
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn call(clients: &mut Clients, service: &str, command: &str) -> String {
    let mut output = Vec::new();
    clients.handle(service, command, &mut output).unwrap();
    String::from_utf8(output).unwrap()
}

fn read(clients: &mut Clients, service: &str, command: &str) -> Value {
    let output = call(clients, service, command);
    serde_json::from_str(&output).unwrap_or_else(|err| panic!("{command}: {err}: {output}"))
}

fn refusal(clients: &mut Clients, service: &str, command: &str, code: &str) {
    assert_eq!(call(clients, service, command).trim(), code);
}

fn run(command: &mut Command, input: Option<&[u8]>) -> Output {
    let mut child = command
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    if let Some(bytes) = input {
        child.stdin.take().unwrap().write_all(bytes).unwrap();
    }
    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    out
}

#[test]
fn mcp_real_discovery_identity_board_and_local_mutation_refusal() {
    let fixture = Fixture::new();
    let folder = fixture.0.join("isolated store");
    let session = "fixture-identity";
    run(
        Command::new(env!("CARGO_BIN_EXE_aide-mcp"))
            .arg("--init-local")
            .arg(&folder)
            .args(["--session", session]),
        None,
    );
    let post = json!({
        "jsonrpc":"2.0", "id":71, "method":"tools/call",
        "params":{"name":"aide_board_post","arguments":{"kind":"question","content":"source \u{1b}[2J\u{202e}"}}
    });
    let seeded = run(
        Command::new(env!("CARGO_BIN_EXE_aide-mcp"))
            .arg("--local")
            .arg(&folder)
            .args(["--session", session, "--generation", "1", "--allow-write"]),
        Some(post.to_string().as_bytes()),
    );
    assert!(
        String::from_utf8(seeded.stdout)
            .unwrap()
            .contains("Accepted into isolated local board")
    );
    let db = folder.join("local-mcp.sqlite");
    let before = fs::read(&db).unwrap();
    let mut clients = fixture.clients();

    let tools = read(&mut clients, "mcp", "tools");
    let names: Vec<_> = tools["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["aide_whoami", "aide_board_read"]);
    refusal(&mut clients, "mcp", "whoami", "NOT_ATTACHED");
    assert_eq!(
        read(
            &mut clients,
            "mcp",
            "attach \"isolated store\" fixture-identity 1"
        )["generation"],
        1
    );
    let identity = read(&mut clients, "mcp", "whoami");
    assert_eq!(identity["session_id"], session);
    assert_eq!(identity["trust"], "LocalOnly");
    let rendered = call(&mut clients, "mcp", "board");
    assert!(!rendered.contains(['\u{1b}', '\u{202e}']));
    let board: Value = serde_json::from_str(&rendered).unwrap();
    assert_eq!(board["messages"][0]["content"], "source \u{1b}[2J\u{202e}");
    assert_eq!(board["messages"][0]["from"], session);
    refusal(&mut clients, "mcp", "call aide_board_post {}", "READ_ONLY");
    refusal(&mut clients, "mcp", "aide_episode_open", "READ_ONLY");
    refusal(
        &mut clients,
        "mcp",
        "attach \"isolated store\" --help 1",
        "INVALID_ARGUMENTS",
    );
    refusal(
        &mut clients,
        "mcp",
        "board --allow-write",
        "INVALID_ARGUMENTS",
    );
    assert_eq!(fs::read(db).unwrap(), before);
    assert_eq!(
        fs::read(fixture.0.join("source.rs")).unwrap(),
        b"fn fixture() {}\n"
    );
    assert!(call(&mut clients, "mcp", "detach").contains("detached"));
    refusal(&mut clients, "mcp", "board", "NOT_ATTACHED");
}

#[test]
fn mcp_generation_change_discards_board_and_requires_explicit_reattach() {
    let fixture = Fixture::new();
    let folder = fixture.0.join("store");
    run(
        Command::new(env!("CARGO_BIN_EXE_aide-mcp"))
            .arg("--init-local")
            .arg(&folder)
            .args(["--session", "current"]),
        None,
    );
    let mut clients = fixture.clients();
    refusal(&mut clients, "mcp", "attach store wrong 1", "WRONG_SESSION");
    refusal(
        &mut clients,
        "mcp",
        "attach store current 2",
        "STALE_GENERATION",
    );
    assert_eq!(
        read(&mut clients, "mcp", "attach store current 1")["generation"],
        1
    );
    assert_eq!(read(&mut clients, "mcp", "board")["messages"], json!([]));

    let db = Connection::open(folder.join("local-mcp.sqlite")).unwrap();
    db.execute("UPDATE authority SET generation = 2", [])
        .unwrap();
    refusal(&mut clients, "mcp", "board", "STALE_GENERATION");
    refusal(&mut clients, "mcp", "whoami", "NOT_ATTACHED");
    assert_eq!(
        read(&mut clients, "mcp", "attach store current 2")["generation"],
        2
    );
    db.execute("UPDATE authority SET session = 'replacement'", [])
        .unwrap();
    refusal(&mut clients, "mcp", "whoami", "WRONG_SESSION");
    refusal(&mut clients, "mcp", "board", "NOT_ATTACHED");
}

#[test]
fn mcp_rejects_store_aliases_and_keeps_boundaries_closed() {
    let fixture = Fixture::new();
    let original = fixture.0.join("private");
    let alias = fixture.0.join("alias");
    run(
        Command::new(env!("CARGO_BIN_EXE_aide-mcp"))
            .arg("--init-local")
            .arg(&original)
            .args(["--session", "current"]),
        None,
    );
    fs::create_dir(&alias).unwrap();
    fs::hard_link(
        original.join("local-mcp.sqlite"),
        alias.join("local-mcp.sqlite"),
    )
    .unwrap();
    let mut clients = fixture.clients();

    refusal(&mut clients, "mcp", "attach . current 1", "UNSAFE_STORE");
    refusal(
        &mut clients,
        "mcp",
        "attach ../private current 1",
        "UNSAFE_STORE",
    );
    refusal(
        &mut clients,
        "mcp",
        "attach alias current 1",
        "UNSAFE_STORE",
    );
    refusal(&mut clients, "mcp", "board", "NOT_ATTACHED");
}

#[test]
fn telemetry_on_real_queries_contains_only_operation_metrics() {
    let mut cases = vec![(
        "mcp_real_discovery_identity_board_and_local_mutation_refusal",
        "mcp",
    )];
    if cfg!(windows) {
        cases.push((
            "daemon::real_daemon_reads_revisions_and_receipt_and_refuses_stale_delivery",
            "daemon",
        ));
    }
    for (case, service) in cases {
        let capture = run(
            Command::new(std::env::current_exe().unwrap()).args(["--exact", case, "--nocapture"]),
            None,
        );
        let stderr = String::from_utf8(capture.stderr).unwrap();
        let records: Vec<Value> = stderr
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert!(!records.is_empty());
        for record in records {
            assert_eq!(record.as_object().unwrap().len(), 6);
            assert_eq!(record["event"], "tool_client.request");
            assert_eq!(record["service"], service);
            assert!(matches!(
                record["operation"].as_str(),
                Some(
                    "attach"
                        | "detach"
                        | "tools"
                        | "whoami"
                        | "board"
                        | "status"
                        | "notebook"
                        | "receipt"
                        | "denied"
                )
            ));
            assert!(matches!(
                record["code"].as_str(),
                Some(
                    "OK" | "NOT_ATTACHED"
                        | "READ_ONLY"
                        | "INVALID_ARGUMENTS"
                        | "WRONG_WORKSPACE"
                        | "PEER_IDENTITY"
                        | "COMMAND_NOT_FOUND"
                        | "INVALID_REVISION"
                        | "STALE_DAEMON"
                )
            ));
            assert!(record["elapsed_ms"].is_u64());
            assert!(
                record["output_bytes"]
                    .as_u64()
                    .is_some_and(|bytes| bytes > 0)
            );
        }
    }
}

#[test]
fn real_stdio_worker_refuses_excess_bytes_and_expires_a_pending_read() {
    use clients::process::{self, Tool};
    use std::sync::mpsc;
    use std::time::Duration;

    let directory = Path::new(env!("CARGO_BIN_EXE_aide-mcp")).parent();
    let overflow = process::run(
        directory,
        Tool::Mcp,
        &[],
        Duration::from_secs(5),
        |stdin, stdout| {
            let mut stdin = stdin.unwrap();
            writeln!(
                stdin,
                "{}",
                json!({"jsonrpc":"2.0","id":1,"method":"tools/list"})
            )
            .unwrap();
            drop(stdin);
            process::bounded(stdout, 32)
        },
    );
    assert!(matches!(overflow, Err("OUTPUT_LIMIT")));

    let (eof, observed) = mpsc::channel();
    let stalled = process::run(
        directory,
        Tool::Mcp,
        &[],
        Duration::from_millis(500),
        move |stdin, stdout| {
            // Keep stdin open without sending a request, so the real server
            // and the stdout worker can release one another only on cleanup.
            let result = process::bounded(stdout, 32);
            drop(stdin);
            eof.send(result.as_ref().is_ok_and(Vec::is_empty)).unwrap();
            result
        },
    );
    assert!(matches!(stalled, Err("TOOL_TIMEOUT")));
    assert!(observed.recv_timeout(Duration::from_secs(3)).unwrap());
}

#[cfg(windows)]
mod daemon {
    use super::*;
    use sha2::{Digest, Sha256};
    use std::io::{BufRead, BufReader};
    use std::process::Child;
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    const DDL: &str = include_str!("../../../../src/AiDe.Core/Store/WorkspaceSchema.cs");
    const WORKSPACE: &str = r"C:\Synthetic Labs\Tool Clients Fixture";
    const WRONG: &str = r"C:\Synthetic Labs\Other Fixture";
    const SAVED: &str = "new revision \r\n🧪\0";
    const COMMAND_ID: &str = "client-fixture-save";

    struct Server(Child);

    impl Server {
        fn start(root: &Path, endpoint: &str) -> Self {
            let mut server = Self(
                Command::new(env!("CARGO_BIN_EXE_aide-daemon"))
                    .args(["serve"])
                    .arg(root)
                    .args([WORKSPACE, endpoint])
                    .stdin(Stdio::null())
                    .stderr(Stdio::null())
                    .stdout(Stdio::piped())
                    .spawn()
                    .unwrap(),
            );
            let out = server.0.stdout.take().unwrap();
            let (tx, rx) = mpsc::channel();
            thread::spawn(move || {
                let mut line = String::new();
                BufReader::new(out).read_line(&mut line).unwrap();
                let _ = tx.send(line);
            });
            let ready: Value =
                serde_json::from_str(&rx.recv_timeout(Duration::from_secs(8)).unwrap()).unwrap();
            assert_eq!(ready["pid"], server.0.id());
            assert_eq!(ready["endpoint"], endpoint);
            server
        }
    }

    impl Drop for Server {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    fn seed_source(path: &Path) {
        let db = Connection::open(path).unwrap();
        for name in ["CreateSql", "V2Sql"] {
            let sql = DDL
                .split_once(&format!("const string {name} = \"\"\""))
                .unwrap()
                .1
                .split_once("\"\"\"")
                .unwrap()
                .0;
            db.execute_batch(sql).unwrap();
        }
        for list in ["V1FactTables", "V2FactTables"] {
            let names = DDL
                .split_once(&format!("string[] {list} ="))
                .unwrap()
                .1
                .split_once("];")
                .unwrap()
                .0;
            for table in names.split('"').skip(1).step_by(2) {
                for (suffix, operation) in [("update", "UPDATE"), ("delete", "DELETE")] {
                    db.execute_batch(&format!(
                        "CREATE TRIGGER trg_{table}_no_{suffix} BEFORE {operation} ON {table}
                         BEGIN SELECT RAISE(ABORT, 'AIDE-STORE-IMMUTABLE-VIOLATION'); END;"
                    ))
                    .unwrap();
                }
            }
        }
        db.execute_batch(
            "INSERT INTO schema_version VALUES (2,'2026-07-02T00:00:00Z');
             INSERT INTO journey_dim (journey_id,version_no,purpose,title,recorded_at,ingress_seq)
                 VALUES ('journey',1,'work','Synthetic','2026-07-02T00:00:00Z',1);
             INSERT INTO notebook_dim VALUES ('notebook',1,'journey',0,'2026-07-02T00:00:00Z',2);
             INSERT INTO core_state VALUES (1,4,4);",
        )
        .unwrap();
        let hash = Sha256::digest(WORKSPACE.to_ascii_lowercase());
        let workspace = format!(
            "aide.{:032x}",
            u128::from_be_bytes(hash[..16].try_into().unwrap())
        );
        db.execute(
            "INSERT INTO command_receipt_fact VALUES
                (?1,'operator','Save','old','Completed',NULL,'2026-07-02T00:00:00Z',4)",
            [workspace],
        )
        .unwrap();
        db.execute(
            "INSERT INTO prompt_revision_fact VALUES
                ('notebook',1,'original fixture','2026-07-02T00:00:00Z',3,NULL,?1)",
            [format!("{:x}", Sha256::digest(b"original fixture"))],
        )
        .unwrap();
    }

    #[test]
    fn real_daemon_reads_revisions_and_receipt_and_refuses_stale_delivery() {
        let fixture = Fixture::new();
        let source = fixture.0.join("legacy.db");
        seed_source(&source);
        let source_bytes = fs::read(&source).unwrap();
        let mut recover = Command::new(env!("CARGO_BIN_EXE_aide-recover"));
        let import = run(recover.arg("import").arg(&fixture.0).arg(WORKSPACE), None);
        let imported: Value = serde_json::from_slice(&import.stdout).unwrap();
        let upgrade = run(
            Command::new(env!("CARGO_BIN_EXE_aide-recover"))
                .arg("upgrade")
                .arg(&fixture.0)
                .arg(WORKSPACE)
                .arg(imported["token"].as_str().unwrap()),
            None,
        );
        let upgraded: Value = serde_json::from_slice(&upgrade.stdout).unwrap();
        let token = upgraded["token"].as_str().unwrap();
        let body = format!("{SAVED}{}", "\0".repeat(1024 * 1024 - SAVED.len()));
        let endpoint = format!("client-test-{}", std::process::id());
        let server = Server::start(&fixture.0, &endpoint);
        let pid = server.0.id();
        let save = run(
            Command::new(env!("CARGO_BIN_EXE_aide-daemon")).args([
                "client",
                &endpoint,
                &pid.to_string(),
                WORKSPACE,
                "notebook.save",
                token,
                COMMAND_ID,
                "notebook",
                "1",
            ]),
            Some(body.as_bytes()),
        );
        let expected: Value = serde_json::from_slice(&save.stdout).unwrap();
        let recovery = fixture.0.join("recovery.db");
        let before = fs::read(&recovery).unwrap();
        let mut clients = fixture.clients();

        refusal(
            &mut clients,
            "daemon",
            &format!("attach {endpoint} {pid} '{WRONG}'"),
            "WRONG_WORKSPACE",
        );
        refusal(
            &mut clients,
            "daemon",
            &format!("attach {endpoint} {} '{WORKSPACE}'", std::process::id()),
            "PEER_IDENTITY",
        );
        let attach = format!("attach {endpoint} {pid} '{WORKSPACE}'");
        let status = read(&mut clients, "daemon", &attach);
        assert_eq!(status["phase"], "candidate");
        assert_eq!(status["epoch"], upgraded["epoch"]);
        assert!(status.get("token").is_none());
        assert!(!status.to_string().contains(token));
        assert_eq!(read(&mut clients, "daemon", "status"), status);
        let latest = read(&mut clients, "daemon", "notebook notebook latest");
        assert!(latest["body"] == body.as_str());
        assert_eq!(latest["revision"], expected["revision"]);
        assert_eq!(latest["sequence"], expected["revision_sequence"]);
        assert_eq!(
            read(&mut clients, "daemon", "notebook notebook 1")["body"],
            "original fixture"
        );
        assert_eq!(
            read(&mut clients, "daemon", &format!("receipt {COMMAND_ID}")),
            expected
        );
        refusal(
            &mut clients,
            "daemon",
            "receipt unknown",
            "COMMAND_NOT_FOUND",
        );
        refusal(
            &mut clients,
            "daemon",
            "notebook notebook 0",
            "INVALID_REVISION",
        );
        refusal(
            &mut clients,
            "daemon",
            "notebook.save whatever",
            "READ_ONLY",
        );
        refusal(
            &mut clients,
            "daemon",
            &format!("client {endpoint} {pid} '{WORKSPACE}' notebook.save"),
            "READ_ONLY",
        );
        assert_eq!(fs::read(recovery).unwrap(), before);
        assert_eq!(fs::read(source).unwrap(), source_bytes);

        drop(server);
        let replacement = Server::start(&fixture.0, &endpoint);
        assert_ne!(replacement.0.id(), pid);
        refusal(
            &mut clients,
            "daemon",
            &format!("receipt {COMMAND_ID}"),
            "STALE_DAEMON",
        );
        refusal(&mut clients, "daemon", "status", "NOT_ATTACHED");
        assert_eq!(
            read(
                &mut clients,
                "daemon",
                &format!("attach {endpoint} {} '{WORKSPACE}'", replacement.0.id())
            ),
            status
        );
        assert!(call(&mut clients, "daemon", "detach").contains("detached"));
        refusal(&mut clients, "daemon", "status", "NOT_ATTACHED");
    }
}
