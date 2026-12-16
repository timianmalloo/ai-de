#![cfg(windows)]

use rusqlite::{Connection, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const DDL: &str = include_str!("../../../../src/AiDe.Core/Store/WorkspaceSchema.cs");
const WORKSPACE: &str = r"C:\Synthetic Labs\Daemon Fixture";
const WRONG: &str = r"C:\Synthetic Labs\Other Fixture";
const BODY: &str = "line\r\n🧪\0雪\nend";
const COMMAND: &str = "operator-command-1";

struct Fixture {
    root: PathBuf,
    endpoint: String,
    token: String,
    legacy: Vec<u8>,
}

impl Fixture {
    fn new() -> Self {
        Self::with_ingress(4)
    }

    fn with_ingress(ingress: i64) -> Self {
        let endpoint = format!(
            "test-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let root = std::env::temp_dir().join(format!("aide-recovery-{endpoint}"));
        fs::create_dir(&root).unwrap();
        let legacy_path = root.join("legacy.db");
        seed(&legacy_path, ingress);
        let mut fixture = Self {
            root,
            endpoint,
            token: String::new(),
            legacy: fs::read(legacy_path).unwrap(),
        };
        let imported = result(fixture.recover("import", WORKSPACE, &[]));
        let upgraded = result(fixture.recover("upgrade", WORKSPACE, &[token(&imported)]));
        fixture.token = token(&upgraded).to_owned();
        fixture
    }

    fn recover(&self, verb: &str, workspace: &str, tail: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_aide-recover"))
            .arg(verb)
            .arg(&self.root)
            .arg(workspace)
            .args(tail)
            .output()
            .unwrap()
    }

    fn serve(&self, workspace: &str) -> Command {
        let mut cmd = daemon();
        cmd.arg("serve")
            .arg(&self.root)
            .arg(workspace)
            .arg(&self.endpoint);
        cmd
    }

    fn start(&self) -> Server {
        let mut child = self
            .serve(WORKSPACE)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let ready_out = child.stdout.take().unwrap();
        let events_out = child.stderr.take().unwrap();
        let (ready_send, ready) = channel();
        thread::spawn(move || {
            let mut line = String::new();
            BufReader::new(ready_out).read_line(&mut line).unwrap();
            let _ = ready_send.send(line);
        });
        let (event_send, events) = channel();
        thread::spawn(move || {
            for line in BufReader::new(events_out).lines() {
                if event_send.send(line.unwrap()).is_err() {
                    break;
                }
            }
        });
        let server = Server { child, events };
        let ready = ready.recv_timeout(Duration::from_secs(8)).unwrap();
        let ready: Value = serde_json::from_str(&ready).unwrap_or_else(|_| {
            panic!(
                "startup: {ready:?}, {:?}",
                server.events.try_iter().collect::<Vec<_>>()
            )
        });
        assert_eq!(ready["pid"], server.child.id());
        assert_eq!(ready["endpoint"], self.endpoint);
        server
    }

    fn client(&self, pid: u32, workspace: &str, args: &[&str], body: Option<&[u8]>) -> Output {
        let mut command = daemon();
        command
            .args(["client", &self.endpoint, &pid.to_string(), workspace])
            .args(args);
        if let Some(body) = body {
            let mut child = command
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            child.stdin.take().unwrap().write_all(body).unwrap();
            child.wait_with_output().unwrap()
        } else {
            command.stdin(Stdio::null()).output().unwrap()
        }
    }

    fn save(&self, pid: u32, token: &str, id: &str, parent: &str, body: &str) -> Output {
        self.client(
            pid,
            WORKSPACE,
            &["notebook.save", token, id, "notebook", parent],
            Some(body.as_bytes()),
        )
    }

    fn published(&self) -> Vec<u8> {
        fs::read(self.root.join("recovery.db")).unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        assert_eq!(fs::read(self.root.join("legacy.db")).unwrap(), self.legacy);
        fs::remove_dir_all(&self.root).unwrap();
    }
}

struct Server {
    child: Child,
    events: Receiver<String>,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn daemon() -> Command {
    Command::new(env!("CARGO_BIN_EXE_aide-daemon"))
}

fn token(value: &Value) -> &str {
    value["token"].as_str().unwrap()
}

fn result(out: Output) -> Value {
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}

fn refused(out: Output, code: &str) {
    assert!(!out.status.success(), "expected {code}, got {:?}", out);
    assert!(out.stdout.is_empty());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains(code), "expected {code}, got {err}");
    assert!(!err.contains(WORKSPACE) && !err.contains(BODY));
}

fn seed(path: &Path, ingress: i64) {
    let db = Connection::open(path).unwrap();
    for name in ["CreateSql", "V2Sql"] {
        let sql = DDL
            .split_once(&format!("const string {name} = \"\"\""))
            .unwrap()
            .1
            .split_once("\"\"\"")
            .unwrap()
            .0;
        let sql = sql
            .lines()
            .map(|line| line.strip_prefix("        ").unwrap_or(line))
            .collect::<Vec<_>>()
            .join(
                "
",
            );
        db.execute_batch(&sql).unwrap();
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
    let hash = Sha256::digest(WORKSPACE.to_ascii_lowercase());
    let workspace = format!(
        "aide.{:032x}",
        u128::from_be_bytes(hash[..16].try_into().unwrap())
    );
    db.execute_batch(
        "INSERT INTO schema_version VALUES (2,'2026-07-02T00:00:00Z');

         INSERT INTO journey_dim (journey_id,version_no,purpose,title,recorded_at,ingress_seq)
             VALUES ('journey',1,'work','Synthetic','2026-07-02T00:00:00Z',1);
         INSERT INTO notebook_dim VALUES ('notebook',1,'journey',0,'2026-07-02T00:00:00Z',2);
",
    )
    .unwrap();
    db.execute("INSERT INTO core_state VALUES (1,4,?1)", [ingress])
        .unwrap();
    db.execute(
        "INSERT INTO prompt_revision_fact VALUES
           ('notebook',1,'legacy','2026-07-02T00:00:00Z',3,NULL,?1)",
        [format!("{:x}", Sha256::digest(b"legacy"))],
    )
    .unwrap();
    db.execute(
        "INSERT INTO command_receipt_fact VALUES
          (?1,'operator','Save','old','Completed',NULL,'2026-07-02T00:00:00Z',4)",
        params![workspace],
    )
    .unwrap();
}

#[test]
fn replays_one_atomic_revision_and_receipt_and_keeps_both_after_rollback() {
    let fixture = Fixture::new();
    let server = fixture.start();
    let pid = server.child.id();
    assert_eq!(
        result(fixture.client(pid, WORKSPACE, &["status"], None))["phase"],
        "candidate"
    );
    let first = result(fixture.save(pid, &fixture.token, COMMAND, "1", BODY));
    assert_eq!(first["revision"], 2);
    assert_eq!(first["revision_sequence"], 5);
    assert_eq!(first["receipt_sequence"], 6);
    assert_eq!(first["command_id"], COMMAND);
    let persisted = fixture.published();
    assert_eq!(
        result(fixture.save(pid, &fixture.token, COMMAND, "1", BODY)),
        first
    );
    assert_eq!(
        result(fixture.client(pid, WORKSPACE, &["command.get", COMMAND], None)),
        first
    );
    refused(
        fixture.save(pid, &fixture.token, COMMAND, "1", "changed"),
        "COMMAND_CONFLICT",
    );
    refused(
        fixture.save(pid, &fixture.token, "different", "1", BODY),
        "STALE_PARENT",
    );
    refused(
        fixture.save(pid, "stale", "different", "2", BODY),
        "STALE_TOKEN",
    );
    assert_eq!(fixture.published(), persisted);
    let latest = result(fixture.client(
        pid,
        WORKSPACE,
        &["notebook.open", "notebook", "latest"],
        None,
    ));
    assert_eq!(latest["body"], BODY);
    assert_eq!(latest["parent"], 1);
    assert_eq!(latest["body_sha"], format!("{:x}", Sha256::digest(BODY)));
    assert_eq!(
        result(fixture.client(pid, WORKSPACE, &["notebook.open", "notebook", "2"], None)),
        latest
    );
    assert_eq!(
        result(fixture.client(pid, WORKSPACE, &["notebook.open", "notebook", "1"], None))["body"],
        "legacy"
    );
    refused(
        fixture.recover("rollback", WORKSPACE, &[&fixture.token]),
        "WRITER_BUSY",
    );
    drop(server);

    let candidate = fixture.recover("export", WORKSPACE, &[]);
    assert!(candidate.status.success());
    let rolled = result(fixture.recover("rollback", WORKSPACE, &[&fixture.token]));
    assert_eq!(rolled["phase"], "recovered");
    let server = fixture.start();
    let pid = server.child.id();
    assert_eq!(
        result(fixture.client(pid, WORKSPACE, &["command.get", COMMAND], None)),
        first
    );
    assert_eq!(
        result(fixture.client(
            pid,
            WORKSPACE,
            &["notebook.open", "notebook", "latest"],
            None
        )),
        latest
    );
    refused(
        fixture.save(pid, &fixture.token, COMMAND, "1", BODY),
        "STALE_TOKEN",
    );
    refused(
        fixture.save(pid, token(&rolled), "different", "2", BODY),
        "INVALID_PHASE",
    );
    drop(server);

    let exported = fixture.recover("export", WORKSPACE, &[]);
    assert!(exported.status.success());
    let body_lines = |bytes: Vec<u8>| {
        String::from_utf8(bytes)
            .unwrap()
            .lines()
            .skip(1)
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        body_lines(candidate.stdout),
        body_lines(exported.stdout.clone())
    );
    let db = Connection::open(fixture.root.join("recovery.db")).unwrap();
    for statement in [
        "UPDATE command_receipt_fact SET outcome='changed' WHERE command_id=?1",
        "DELETE FROM command_receipt_fact WHERE command_id=?1",
    ] {
        let error = db.execute(statement, [COMMAND]).unwrap_err();
        assert!(error.to_string().contains("AIDE-STORE-IMMUTABLE-VIOLATION"));
    }
    drop(db);
    let lines: Vec<Value> = String::from_utf8(exported.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(lines[0]["phase"], "recovered");
    assert_eq!(lines[0]["ingress_sequence"], 6);
    assert_eq!(lines[5]["values"]["body"], BODY);
    assert_eq!(lines[5]["sequence"], 5);
    assert_eq!(lines[6]["table"], "command_receipt_fact");
    assert_eq!(lines[6]["sequence"], 6);
    assert_eq!(lines[6]["values"]["command_id"], COMMAND);
    assert_eq!(lines[6]["values"]["workspace_id"], lines[0]["workspace"]);
    assert!(
        lines[6]["values"]["caller_principal"]
            .as_str()
            .unwrap()
            .starts_with("windows-sid:")
    );
    assert_eq!(*lines.last().unwrap(), json!({"kind":"end","count":6}));
}

#[test]
fn refuses_wrong_workspace_wrong_process_outside_root_and_competing_writer() {
    let fixture = Fixture::new();
    let before = fixture.published();
    let help = daemon().arg("--help").output().unwrap();
    assert!(help.status.success());
    for operation in [
        "serve",
        "client",
        "command.get",
        "notebook.save",
        "notebook.open",
    ] {
        assert!(String::from_utf8_lossy(&help.stdout).contains(operation));
    }
    refused(
        daemon()
            .arg("serve")
            .arg(fixture.root.parent().unwrap())
            .args([WORKSPACE, &fixture.endpoint])
            .output()
            .unwrap(),
        "UNSAFE_PATH",
    );
    refused(fixture.serve(WRONG).output().unwrap(), "WRONG_WORKSPACE");
    let server = fixture.start();
    let pid = server.child.id();
    refused(fixture.serve(WORKSPACE).output().unwrap(), "WRITER_BUSY");
    refused(
        fixture.recover("append", WORKSPACE, &[&fixture.token, "notebook", "2"]),
        "WRITER_BUSY",
    );
    let other = Fixture::new();
    let other_before = other.published();
    refused(
        daemon()
            .arg("serve")
            .arg(&other.root)
            .args([WORKSPACE, &fixture.endpoint])
            .output()
            .unwrap(),
        "PIPE_LISTEN_FAILED",
    );
    assert_eq!(other_before, other.published());
    refused(
        fixture.save(pid, &other.token, COMMAND, "1", BODY),
        "STALE_TOKEN",
    );
    refused(
        fixture.client(std::process::id(), WORKSPACE, &["status"], None),
        "PEER_IDENTITY",
    );
    refused(
        fixture.client(pid, WRONG, &["status"], None),
        "WRONG_WORKSPACE",
    );
    refused(
        fixture.client(pid, WORKSPACE, &["command.get", COMMAND], None),
        "COMMAND_NOT_FOUND",
    );
    assert_eq!(before, fixture.published());
}

// These cases speak the wire directly so the CLI's reply and validation paths
// cannot make the interruption or malformed-frame tests pass accidentally.
#[allow(
    dead_code,
    reason = "Reuse only the bounded Windows transport in the direct wire fixture"
)]
#[path = "../src/bin/aide-daemon/pipe.rs"]
mod pipe;
type Result<T> = std::result::Result<T, &'static str>;

const WIRE_TIMEOUT: Duration = Duration::from_secs(8);
const HELLO_ID: &str = "0123456789abcdef0123456789abcdef";

fn packet(value: &Value) -> Vec<u8> {
    let payload = serde_json::to_vec(value).unwrap();
    let mut frame = (payload.len() as u32).to_le_bytes().to_vec();
    frame.extend_from_slice(&payload);
    frame
}

fn hello(id: &str, workspace: &str, version: u32) -> Vec<u8> {
    let hash = Sha256::digest(workspace.to_ascii_lowercase());
    let workspace = format!(
        "aide.{:032x}",
        u128::from_be_bytes(hash[..16].try_into().unwrap())
    );
    packet(&json!({"id":id,"version":version,"workspace":workspace}))
}

fn raw(fixture: &Fixture, server: &Server) -> pipe::Pipe {
    pipe::Pipe::connect(
        &fixture.endpoint,
        server.child.id(),
        &pipe::Sid::current().unwrap(),
    )
    .unwrap()
}

fn grant(pipe: &mut pipe::Pipe, id: &str) -> String {
    let deadline = Instant::now() + WIRE_TIMEOUT;
    pipe.write_all(&hello(id, WORKSPACE, 1), deadline).unwrap();
    let mut header = [0; 4];
    pipe.read_exact(&mut header, deadline).unwrap();
    let size = u32::from_le_bytes(header) as usize;
    assert!((1..=4096).contains(&size));
    let mut bytes = vec![0; size];
    pipe.read_exact(&mut bytes, deadline).unwrap();
    let frame: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(frame["id"], id);
    assert_eq!(frame["result"]["Ok"]["version"], 1);
    assert_eq!(frame["result"]["Ok"]["epoch"], 2);
    assert_eq!(
        frame["result"]["Ok"]["workspace"],
        serde_json::from_slice::<Value>(&hello(id, WORKSPACE, 1)[4..]).unwrap()["workspace"],
    );
    let grant = frame["result"]["Ok"]["grant"].as_str().unwrap();
    assert_eq!(grant.len(), 32);
    pipe.write_all(&[0x06], deadline).unwrap();
    grant.to_owned()
}

fn wire_save(fixture: &Fixture, correlation: &str, grant: &str, body: &str) -> Vec<u8> {
    packet(&json!({
        "id": correlation, "grant": grant, "epoch": 2, "command": {
            "op": "notebook.save",
            "args": {"token": fixture.token, "command_id": COMMAND, "notebook": "notebook",
                     "parent": 1, "body": body}
        }
    }))
}

impl Server {
    fn event(&self, expected: &Value) {
        let deadline = Instant::now() + WIRE_TIMEOUT;
        loop {
            let line = self
                .events
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .unwrap_or_else(|err| panic!("missing daemon event {expected}: {err}"));
            let observed: Value = serde_json::from_str(&line).unwrap();
            if expected
                .as_object()
                .unwrap()
                .iter()
                .all(|(k, v)| observed[k] == *v)
            {
                break;
            }
        }
    }
}

#[test]
fn kills_during_partial_request_and_after_commit_before_reply_ack() {
    let fixture = Fixture::new();
    let before = fixture.published();
    let mut server = fixture.start();
    let mut wire = raw(&fixture, &server);
    let first_grant = grant(&mut wire, HELLO_ID);
    let frame = wire_save(&fixture, HELLO_ID, &first_grant, BODY);
    // Header and bytes only. No complete payload means no command was admitted.
    wire.write_all(&frame[..frame.len() - 1], Instant::now() + WIRE_TIMEOUT)
        .unwrap();
    server.child.kill().unwrap();
    assert!(!server.child.wait().unwrap().success());
    drop(wire);
    drop(server);
    assert_eq!(fixture.published(), before);

    let mut server = fixture.start();
    let mut wire = raw(&fixture, &server);
    let second_grant = grant(&mut wire, HELLO_ID);
    assert_ne!(first_grant, second_grant);
    wire.write_all(
        &wire_save(&fixture, HELLO_ID, &second_grant, BODY),
        Instant::now() + WIRE_TIMEOUT,
    )
    .unwrap();
    // Observe completion of the normal store publication while the socket reply
    // is still unread. Then kill the process, forcing a different connection and PID.
    server.event(&json!({"event":"daemon_command", "request_id":HELLO_ID,
                         "operation":"notebook.save", "code":"OK"}));
    server.child.kill().unwrap();
    assert!(!server.child.wait().unwrap().success());
    drop(wire);
    drop(server);
    assert_ne!(fixture.published(), before);
    let committed = fixture.published();

    let server = fixture.start();
    let pid = server.child.id();
    let found = result(fixture.client(pid, WORKSPACE, &["command.get", COMMAND], None));
    assert_eq!(found["revision_sequence"], 5);
    assert_eq!(found["receipt_sequence"], 6);
    assert_eq!(
        result(fixture.save(pid, &fixture.token, COMMAND, "1", BODY)),
        found
    );
    assert_eq!(fixture.published(), committed);
}

#[test]
fn rejects_invalid_grants_correlations_and_frame_lengths_without_effects() {
    let fixture = Fixture::new();
    let before = fixture.published();
    let server = fixture.start();
    let mut pipe = raw(&fixture, &server);
    let stale = grant(&mut pipe, HELLO_ID);
    drop(pipe);
    server.event(&json!({"event":"daemon_connection","code":"PIPE_IO_FAILED"}));

    let mut pipe = raw(&fixture, &server);
    let current = grant(&mut pipe, HELLO_ID);
    assert_ne!(stale, current);
    pipe.write_all(
        &wire_save(&fixture, HELLO_ID, &stale, BODY),
        Instant::now() + WIRE_TIMEOUT,
    )
    .unwrap();
    server.event(&json!({"event":"daemon_connection","code":"INVALID_GRANT"}));

    let mut pipe = raw(&fixture, &server);
    let current = grant(&mut pipe, HELLO_ID);
    pipe.write_all(
        &wire_save(&fixture, "ffffffffffffffffffffffffffffffff", &current, BODY),
        Instant::now() + WIRE_TIMEOUT,
    )
    .unwrap();
    server.event(&json!({"event":"daemon_connection","code":"INVALID_CORRELATION"}));

    let mut pipe = raw(&fixture, &server);
    let current = grant(&mut pipe, HELLO_ID);
    let request = wire_save(&fixture, HELLO_ID, &current, BODY);
    let mut stale_epoch: Value = serde_json::from_slice(&request[4..]).unwrap();
    stale_epoch["epoch"] = json!(1);
    pipe.write_all(&packet(&stale_epoch), Instant::now() + WIRE_TIMEOUT)
        .unwrap();
    server.event(&json!({"event":"daemon_connection","code":"INVALID_GRANT"}));

    for length in [0_u32, 6 * 1024 * 1024 + 4097, u32::MAX] {
        let mut pipe = raw(&fixture, &server);
        let _ = grant(&mut pipe, HELLO_ID);
        pipe.write_all(&length.to_le_bytes(), Instant::now() + WIRE_TIMEOUT)
            .unwrap();
        server.event(&json!({"event":"daemon_connection","code":"FRAME_LIMIT"}));
    }

    let mut pipe = raw(&fixture, &server);
    let _ = grant(&mut pipe, HELLO_ID);
    pipe.write_all(&[1, 0, 0, 0, b'{'], Instant::now() + WIRE_TIMEOUT)
        .unwrap();
    server.event(&json!({"event":"daemon_connection","code":"INVALID_FRAME"}));
    assert_eq!(fixture.published(), before);
    assert_eq!(
        result(fixture.client(server.child.id(), WORKSPACE, &["status"], None))["ingress_sequence"],
        4
    );
}

#[test]
fn windows_pipe_denies_generic_write_and_anonymous_connection_identity() {
    use std::fs::OpenOptions;
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_READ_ATTRIBUTES, FILE_READ_DATA, FILE_WRITE_DATA, SECURITY_ANONYMOUS,
        SECURITY_SQOS_PRESENT, SYNCHRONIZE,
    };

    let fixture = Fixture::new();
    let server = fixture.start();
    let name = format!(r"\\.\pipe\aide-recovery-daemon-{}", fixture.endpoint);
    let err = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&name)
        .unwrap_err();
    assert_eq!(
        err.raw_os_error(),
        Some(5),
        "generic write includes pipe instance creation"
    );
    let mut anonymous = OpenOptions::new()
        .access_mode(FILE_READ_DATA | FILE_WRITE_DATA | FILE_READ_ATTRIBUTES | SYNCHRONIZE)
        .security_qos_flags(SECURITY_SQOS_PRESENT | SECURITY_ANONYMOUS)
        .open(&name)
        .unwrap();
    anonymous.write_all(&hello(HELLO_ID, WORKSPACE, 1)).unwrap();
    server.event(&json!({"event":"daemon_connection","code":"PEER_IDENTITY","bytes_out":0}));
    drop(anonymous);
    assert_eq!(
        result(fixture.client(server.child.id(), WORKSPACE, &["status"], None))["phase"],
        "candidate"
    );
}

#[test]
fn a_failed_receipt_allocation_rolls_back_the_staged_revision() {
    let fixture = Fixture::with_ingress(i64::MAX - 1);
    let before = fixture.published();
    let server = fixture.start();
    let pid = server.child.id();
    refused(
        fixture.save(pid, &fixture.token, COMMAND, "1", BODY),
        "SEQUENCE_EXHAUSTED",
    );
    refused(
        fixture.client(pid, WORKSPACE, &["command.get", COMMAND], None),
        "COMMAND_NOT_FOUND",
    );
    assert_eq!(
        result(fixture.client(
            pid,
            WORKSPACE,
            &["notebook.open", "notebook", "latest"],
            None
        ))["revision"],
        1
    );
    assert_eq!(before, fixture.published());
    assert!(!fixture.root.join("pending.db").exists());
}

#[test]
fn publish_refusal_leaves_both_facts_unpublished_and_retry_commits_both() {
    use std::fs::OpenOptions;
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ;

    let fixture = Fixture::new();
    let before = fixture.published();
    let server = fixture.start();
    let pid = server.child.id();
    let pin = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .open(fixture.root.join("recovery.db"))
        .unwrap();
    refused(
        fixture.save(pid, &fixture.token, COMMAND, "1", BODY),
        "PUBLISH_FAILED",
    );
    assert_eq!(before, fixture.published());
    refused(
        fixture.client(pid, WORKSPACE, &["command.get", COMMAND], None),
        "COMMAND_NOT_FOUND",
    );
    drop(pin);
    let saved = result(fixture.save(pid, &fixture.token, COMMAND, "1", BODY));
    assert_eq!(saved["revision_sequence"], 5);
    assert_eq!(saved["receipt_sequence"], 6);
}

#[test]
fn exact_replay_survives_staging_unavailability() {
    use std::fs::OpenOptions;
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ;

    let fixture = Fixture::new();
    let server = fixture.start();
    let pid = server.child.id();
    let first = result(fixture.save(pid, &fixture.token, COMMAND, "1", BODY));
    let published = fixture.published();
    let pending = fixture.root.join("pending.db");
    fs::write(&pending, b"unpublished").unwrap();
    let pin = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .open(&pending)
        .unwrap();
    assert_eq!(
        result(fixture.save(pid, &fixture.token, COMMAND, "1", BODY)),
        first
    );
    assert_eq!(fixture.published(), published);
    assert_eq!(fs::read(&pending).unwrap(), b"unpublished");
    drop(pin);
}

#[test]
fn stalled_pipe_input_expires_and_leaves_the_daemon_available() {
    let fixture = Fixture::new();
    let before = fixture.published();
    let server = fixture.start();
    let mut pipe = raw(&fixture, &server);
    let grant = grant(&mut pipe, HELLO_ID);
    let frame = wire_save(&fixture, HELLO_ID, &grant, BODY);
    pipe.write_all(&frame[..frame.len() - 1], Instant::now() + WIRE_TIMEOUT)
        .unwrap();
    server.event(&json!({"event":"daemon_connection","code":"PIPE_TIMEOUT"}));
    assert_eq!(fixture.published(), before);
    assert_eq!(
        result(fixture.client(server.child.id(), WORKSPACE, &["status"], None))["ingress_sequence"],
        4
    );
}

#[test]
fn opens_a_maximum_size_body_and_refuses_a_byte_more() {
    let fixture = Fixture::new();
    let server = fixture.start();
    let pid = server.child.id();
    // NUL takes six JSON bytes; this exercises both pipe direction limits and
    // makes the body size distinct from the JSON frame size.
    let oversized = "\0".repeat(1024 * 1024 + 1);
    let before = fixture.published();
    refused(
        fixture.save(pid, &fixture.token, COMMAND, "1", &oversized),
        "INVALID_BODY",
    );
    assert_eq!(fixture.published(), before);
    let maximum = &oversized[..oversized.len() - 1];
    let saved = result(fixture.save(pid, &fixture.token, COMMAND, "1", maximum));
    assert_eq!(saved["revision"], 2);
    let opened = result(fixture.client(pid, WORKSPACE, &["notebook.open", "notebook", "2"], None));
    assert_eq!(
        opened["body"].as_str().unwrap().as_bytes(),
        maximum.as_bytes()
    );
}
