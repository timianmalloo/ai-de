#![cfg(windows)]

use rusqlite::{Connection, OpenFlags};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::process::{Child, Command, Output, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_SHARE_READ, SECURITY_ANONYMOUS, SECURITY_IDENTIFICATION,
};

const WORKSPACE: &str = r"C:\Synthetic Labs\Legacy Write Fixture";
const DDL: &str = include_str!("../../../../src/AiDe.Core/Store/WorkspaceSchema.cs");

struct Fixture {
    root: PathBuf,
    endpoint: String,
    workspace: String,
    source: Vec<u8>,
}

impl Fixture {
    fn new() -> Self {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let endpoint = format!("writes-{}-{}", std::process::id(), now.as_nanos());
        let root = std::env::temp_dir().join(format!("aide-recovery-{endpoint}"));
        fs::create_dir(&root).unwrap();
        let sum = Sha256::digest(WORKSPACE.to_ascii_lowercase());
        let workspace = format!(
            "aide.{:032x}",
            u128::from_be_bytes(sum[..16].try_into().unwrap())
        );
        let source = root.join("legacy.db");
        let db = Connection::open(&source).unwrap();
        for (schema, facts) in [("CreateSql", "V1FactTables"), ("V2Sql", "V2FactTables")] {
            let sql = ddl_block("const string", schema, "\"\"\"", "\"\"\"");
            db.execute_batch(sql).unwrap();
            let list = ddl_block("string[]", facts, "[", "];");
            for table in list.split('"').skip(1).step_by(2) {
                for op in ["UPDATE", "DELETE"] {
                    db.execute_batch(&format!(
                        "CREATE TRIGGER trg_{table}_no_{} BEFORE {op} ON {table}
                         BEGIN SELECT RAISE(ABORT, 'AIDE-STORE-IMMUTABLE-VIOLATION'); END;",
                        op.to_ascii_lowercase(),
                    ))
                    .unwrap();
                }
            }
        }
        db.execute_batch(
            "INSERT INTO core_state VALUES (1, 4, 3);
             INSERT INTO journey_dim (journey_id, version_no, purpose, title, recorded_at, ingress_seq)
             VALUES ('journey-terminal-drafts', 1, 'work', 'Reserved', '2026-07-02T00:00:00Z', 1);
             INSERT INTO notebook_dim VALUES ('legacy', 1, NULL, 1, '2026-07-02T00:00:00Z', 2);
             INSERT INTO schema_version VALUES (2, '2026-07-02T00:00:00Z');"
        ).unwrap();
        db.execute(
            "INSERT INTO command_receipt_fact VALUES
             (?1, 'fixture', 'Seed', 'original', 'Completed', NULL, '2026-07-02T00:00:00Z', 3);",
            [&workspace],
        )
        .unwrap();
        drop(db);
        let fixture = Self {
            source: fs::read(source).unwrap(),
            root,
            endpoint,
            workspace,
        };
        ok(fixture.recover("import", None));
        fixture
    }

    fn recover(&self, operation: &str, token: Option<&str>) -> Output {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_aide-recover"));
        cmd.arg(operation).arg(&self.root).arg(WORKSPACE);
        if let Some(token) = token {
            cmd.arg(token);
        }
        cmd.output().unwrap()
    }

    fn phase(&self, operation: &str) {
        let status = ok(self.recover("read", None));
        ok(self.recover(operation, status["token"].as_str()));
    }

    fn command(&self, mode: &str) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_aide-daemon"));
        cmd.arg(mode)
            .arg(&self.root)
            .args([WORKSPACE, &self.endpoint]);
        cmd
    }

    fn bytes(&self) -> Vec<u8> {
        fs::read(self.root.join("recovery.db")).unwrap()
    }

    fn start(&self, mode: &str, prefix: &str) -> Server {
        let child = self
            .command(mode)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut server = Server {
            child,
            name: format!("{prefix}{}", self.endpoint),
        };
        let stdout = server.child.stdout.take().unwrap();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let mut line = String::new();
            BufReader::new(stdout).read_line(&mut line).unwrap();
            let _ = tx.send(line);
        });
        let line = rx.recv_timeout(Duration::from_secs(8)).unwrap();
        if line.is_empty() {
            let mut stderr = String::new();
            server
                .child
                .stderr
                .as_mut()
                .unwrap()
                .read_to_string(&mut stderr)
                .unwrap();
            panic!("no readiness line: {stderr}");
        }
        let ready: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(ready["pid"], server.child.id());
        assert_eq!(ready["pipeName"], server.name);
        if mode == "legacy-write-serve" {
            assert_eq!(ready["versions"], json!([3]));
        }
        server
    }

    fn unchanged_source(&self) {
        assert_eq!(fs::read(self.root.join("legacy.db")).unwrap(), self.source);
        for leaf in [
            "pending.db",
            "recovery.db-wal",
            "recovery.db-journal",
            "recovery.db-shm",
        ] {
            assert!(!self.root.join(leaf).exists(), "{leaf} remains");
        }
    }
}

fn ddl_block(kind: &str, name: &str, start: &str, end: &str) -> &'static str {
    DDL.split_once(&format!("{kind} {name} ="))
        .unwrap()
        .1
        .split_once(start)
        .unwrap()
        .1
        .split_once(end)
        .unwrap()
        .0
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}

struct Server {
    child: Child,
    name: String,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Server {
    fn connect(&self, qos: u32) -> File {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            match OpenOptions::new()
                .read(true)
                .write(true)
                .security_qos_flags(qos)
                .open(format!(r"\\.\pipe\{}", self.name))
            {
                Ok(file) => return file,
                Err(error) if Instant::now() >= deadline => panic!("connect: {error}"),
                Err(_) => std::thread::sleep(Duration::from_millis(20)),
            }
        }
    }
}

fn ok(output: Output) -> Value {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn startup_refused(output: Output, code: &str) {
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains(code), "{stderr}");
}

fn frame(pipe: &mut File, message: Value) -> std::io::Result<Value> {
    let data = serde_json::to_vec(&message)?;
    pipe.write_all(&(data.len() as u32).to_be_bytes())?;
    pipe.write_all(&data)?;
    let mut len = [0; 4];
    pipe.read_exact(&mut len)?;
    let len = u32::from_be_bytes(len) as usize;
    assert!(len <= 1024 * 1024);
    let mut body = vec![0; len];
    pipe.read_exact(&mut body)?;
    Ok(serde_json::from_slice(&body)?)
}

struct Peer {
    file: File,
    workspace: String,
    epoch: i64,
    token: String,
}

impl Peer {
    fn open(server: &Server, fixture: &Fixture) -> Self {
        let mut file = server.connect(SECURITY_IDENTIFICATION);
        let open = Self::hello(&fixture.workspace, 3);
        let result = payload(frame(&mut file, open).unwrap());
        Self {
            file,
            workspace: fixture.workspace.clone(),
            epoch: result["epoch"].as_i64().unwrap(),
            token: result["capability"].as_str().unwrap().to_owned(),
        }
    }

    fn hello(workspace: &str, major: u32) -> Value {
        json!({"kind":"open","request":{"version":major,"operation":"open","commandId":"hello",
              "workspaceId":workspace,"workspaceEpoch":0}})
    }

    fn request(&self, op: &str, id: &str, input: Value) -> Value {
        json!({"kind":"invoke","request":{"version":3,"operation":op,"commandId":id,
              "workspaceId":self.workspace,"workspaceEpoch":self.epoch,
              "capability":self.token,"payload":input}})
    }

    fn invoke(&mut self, op: &str, id: &str, input: Value) -> Value {
        let message = self.request(op, id, input);
        frame(&mut self.file, message).unwrap()
    }

    fn save(&mut self, id: &str, body: &str, parent: Option<i32>) -> Value {
        self.invoke(
            "notebook.revision.save",
            id,
            json!({
                "notebookId":"fixture-notebook", "body":body, "parentRevisionNo":parent,
            }),
        )
    }
}

fn payload(reply: Value) -> Value {
    assert_eq!(reply["ok"], true, "{reply}");
    assert!(reply["errorCode"].is_null());
    assert!(reply["reason"].is_null());
    reply["payload"].clone()
}

fn refused(reply: Value, code: &str) {
    assert_eq!(reply["ok"], false, "{reply}");
    assert_eq!(reply["errorCode"], code, "{reply}");
    assert!(reply["payload"].is_null(), "{reply}");
}

#[test]
fn write_mode_requires_candidate_and_keeps_read_mode_read_only() {
    let fixture = Fixture::new();
    let before = fixture.bytes();
    startup_refused(
        fixture.command("legacy-write-serve").output().unwrap(),
        "INVALID_PHASE",
    );
    assert_eq!(fixture.bytes(), before);
    fixture.phase("upgrade");
    let before = fixture.bytes();
    {
        let server = fixture.start("legacy-serve", "aide-legacy-qa-");
        let mut peer = Peer::open(&server, &fixture);
        refused(
            peer.invoke(
                "notebook.open",
                "open",
                json!({"notebookId":"new","journeyTitle":"test"}),
            ),
            "ipc.not_authorized",
        );
    }
    assert_eq!(fixture.bytes(), before);
    fixture.phase("rollback");
    let before = fixture.bytes();
    startup_refused(
        fixture.command("legacy-write-serve").output().unwrap(),
        "INVALID_PHASE",
    );
    assert_eq!(fixture.bytes(), before);
    fixture.unchanged_source();
}

#[test]
fn v3_writes_round_trip_and_retry_after_restart() {
    let fixture = Fixture::new();
    fixture.phase("upgrade");
    let before = fixture.bytes();
    let server = fixture.start("legacy-write-serve", "aide-legacy-write-qa-");
    startup_refused(
        fixture.command("legacy-write-serve").output().unwrap(),
        "WRITER_BUSY",
    );
    let hello = Peer::hello(&fixture.workspace, 3);
    assert!(frame(&mut server.connect(SECURITY_ANONYMOUS), hello).is_err());
    let mut peer = Peer::open(&server, &fixture);
    assert_eq!(peer.epoch, 2);
    let op = "notebook.open";
    let notebook = json!({"notebookId":"fixture-notebook", "journeyTitle":"Original title"});
    let id = json!({"notebookId":"fixture-notebook"});
    let mut bad = peer.request(op, "wrong-epoch", notebook.clone());
    bad["request"]["workspaceEpoch"] = json!(1);
    refused(frame(&mut peer.file, bad).unwrap(), "ipc.epoch_stale");
    let mut bad = peer.request(op, "wrong-scope", notebook.clone());
    bad["request"]["workspaceId"] = json!("aide.wrong");
    refused(
        frame(&mut peer.file, bad).unwrap(),
        "ipc.workspace_mismatch",
    );
    let mut bad = peer.request(op, "wrong-cap", notebook.clone());
    bad["request"]["capability"] = json!("wrong");
    refused(
        frame(&mut peer.file, bad).unwrap(),
        "ipc.capability_unknown",
    );
    refused(
        peer.invoke("attempt.begin", "dispatch", json!({})),
        "ipc.not_authorized",
    );
    refused(
        peer.invoke(
            op,
            "collision",
            json!({"notebookId":"terminal-drafts","journeyTitle":"Reserved"}),
        ),
        "AIDE-STORE-JOURNEY-ID-COLLISION",
    );
    refused(
        peer.save("missing", "missing notebook", None),
        "AIDE-STORE-REFERENCE-VIOLATION",
    );
    assert_eq!(fixture.bytes(), before);
    refused(
        peer.invoke(
            op,
            "malformed",
            json!({"notebookId":"malformed","journeyTitle":4}),
        ),
        "ipc.malformed_envelope",
    );
    assert_eq!(
        payload(peer.invoke(
            op,
            "existing-legacy",
            json!({"notebookId":"legacy","journeyTitle":"Unused"})
        )),
        json!({"notebookId":"legacy","journeyId":null}),
    );
    let opened = payload(peer.invoke(op, "open", notebook.clone()));
    assert_eq!(
        opened,
        json!({"notebookId":"fixture-notebook","journeyId":"journey-fixture-notebook"})
    );
    let after_open = fixture.bytes();
    refused(
        peer.invoke(
            op,
            "open",
            json!({"notebookId":"different","journeyTitle":"Surprise"}),
        ),
        "LEGACY_COMMAND_CONFLICT",
    );
    assert_eq!(after_open, fixture.bytes());
    assert_eq!(
        payload(peer.invoke(
            op,
            "new-id",
            json!({"notebookId":"fixture-notebook",
        "journeyTitle":"Can't rewrite title"})
        )),
        opened
    );
    assert_eq!(
        payload(peer.invoke("notebook.revision.latest", "read", id.clone())),
        json!({"revision":null})
    );
    let body = "first\r\n雪";
    let first = payload(peer.save("save-1", body, None));
    assert_eq!(first["revisionNo"], 1);
    assert_eq!(first["bodySha"], format!("{:x}", Sha256::digest(body)));
    assert!(first["savedAt"].as_str().unwrap().ends_with("+00:00"));
    let after_save = fixture.bytes();
    let pending = fixture.root.join("pending.db");
    fs::write(&pending, b"unpublished").unwrap();
    let pin = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .open(&pending)
        .unwrap();
    assert_eq!(payload(peer.invoke(op, "open", notebook.clone())), opened);
    refused(
        peer.invoke(
            op,
            "interrupted",
            json!({"notebookId":"interrupted","journeyTitle":"New"}),
        ),
        "LEGACY_WRITE_FAILED",
    );
    assert_eq!(after_save, fixture.bytes());
    assert_eq!(payload(peer.save("save-1", body, None)), first);
    assert_eq!(fixture.bytes(), after_save);
    assert_eq!(fs::read(&pending).unwrap(), b"unpublished");
    drop(pin);
    fs::remove_file(&pending).unwrap();
    refused(
        peer.save("save-1", "different body", Some(1)),
        "LEGACY_COMMAND_CONFLICT",
    );
    refused(
        peer.save("stale", "different body", None),
        "AIDE-STORE-REFERENCE-VIOLATION",
    );
    refused(
        peer.save("future", "different body", Some(8)),
        "AIDE-STORE-REFERENCE-VIOLATION",
    );
    assert_eq!(fixture.bytes(), after_save);
    assert_eq!(payload(peer.save("fresh-transport-id", body, None)), first);
    let second = payload(peer.save("save-2", "second", Some(1)));
    assert_eq!(second["revisionNo"], 2);
    let latest = payload(peer.invoke("notebook.revision.latest", "read", id.clone()));
    assert_eq!(latest["revision"]["body"], "second");
    assert_eq!(latest["revision"]["parentRevisionNo"], 1);
    assert_eq!(latest["revision"]["bodySha"], second["bodySha"]);
    assert_eq!(latest["revision"]["savedAt"], second["savedAt"]);
    refused(
        peer.save("old-parent", "third", Some(1)),
        "AIDE-STORE-REFERENCE-VIOLATION",
    );
    let old_token = peer.token.clone();
    drop(peer);
    drop(server);

    let saved = fixture.bytes();
    let server = fixture.start("legacy-write-serve", "aide-legacy-write-qa-");
    let mut peer = Peer::open(&server, &fixture);
    assert_eq!(payload(peer.invoke(op, "open", notebook.clone())), opened);
    let mut bad = peer.request(
        "notebook.revision.save",
        "wrong-connection",
        json!({
            "notebookId":"fixture-notebook","body":"third","parentRevisionNo":2,
        }),
    );
    bad["request"]["capability"] = json!(old_token);
    refused(
        frame(&mut peer.file, bad).unwrap(),
        "ipc.capability_unknown",
    );
    assert_eq!(payload(peer.save("save-1", body, None)), first);
    assert_eq!(payload(peer.save("fresh-transport-id", body, None)), first);
    assert_eq!(
        payload(peer.invoke("notebook.revision.latest", "read", id)),
        latest
    );
    assert_eq!(fixture.bytes(), saved);
    drop(peer);
    drop(server);

    #[allow(clippy::type_complexity)]
    let facts: (i64, i64, i64, String, i64, String, i64) = Connection::open_with_flags(
        fixture.root.join("recovery.db"), OpenFlags::SQLITE_OPEN_READ_ONLY,
    ).unwrap().query_row(
        "SELECT (SELECT count(*) FROM journey_dim WHERE journey_id='journey-fixture-notebook'),
                (SELECT count(*) FROM notebook_dim WHERE notebook_id='fixture-notebook'),
                (SELECT count(*) FROM prompt_revision_fact WHERE draft_id='fixture-notebook'),
                (SELECT title FROM journey_dim WHERE journey_id='journey-fixture-notebook'),
                (SELECT count(*) FROM command_receipt_fact WHERE command_type='aide.daemon.legacy.notebook.revision.save/3'),
                (SELECT body FROM prompt_revision_fact WHERE draft_id='fixture-notebook' AND revision_no=1),
                (SELECT ingress_seq FROM core_state WHERE id=1)", [],
        |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?)),
    ).unwrap();
    assert_eq!(
        facts,
        (1, 1, 2, "Original title".into(), 3, body.into(), 13)
    );
    fixture.unchanged_source();
}

#[test]
fn write_listener_advertises_only_v3() {
    let fixture = Fixture::new();
    fixture.phase("upgrade");
    let before = fixture.bytes();
    let server = fixture.start("legacy-write-serve", "aide-legacy-write-qa-");
    let mut file = server.connect(SECURITY_IDENTIFICATION);
    for major in [2, 4] {
        let reply = frame(&mut file, Peer::hello(&fixture.workspace, major)).unwrap();
        assert_eq!(reply["supportedVersions"], json!([3]));
        refused(reply, "ipc.unsupported_version");
    }
    drop(file);
    let mut peer = Peer::open(&server, &fixture);
    assert_eq!(payload(peer.invoke("ping", "ping", Value::Null)), "pong");
    assert_eq!(fixture.bytes(), before);
}

#[test]
fn open_existing_reserves_request_and_replays_without_staging() {
    let fixture = Fixture::new();
    fixture.phase("upgrade");
    let before = fixture.bytes();
    let server = fixture.start("legacy-write-serve", "aide-legacy-write-qa-");
    let mut peer = Peer::open(&server, &fixture);
    let op = "notebook.open";
    let command = "existing-legacy";
    let request = json!({"notebookId":"legacy","journeyTitle":"Unused"});
    let changed_title = json!({"notebookId":"legacy","journeyTitle":"Different"});
    let result = json!({"notebookId":"legacy","journeyId":null});

    let pending = fixture.root.join("pending.db");
    fs::write(&pending, b"unpublished").unwrap();
    let pin = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .open(&pending)
        .unwrap();
    refused(
        peer.invoke(op, command, request.clone()),
        "LEGACY_WRITE_FAILED",
    );
    assert_eq!(before, fixture.bytes());
    drop(pin);
    fs::remove_file(&pending).unwrap();

    assert_eq!(payload(peer.invoke(op, command, request.clone())), result);
    let reserved = fixture.bytes();
    assert_ne!(reserved, before);
    refused(
        peer.invoke(op, command, changed_title.clone()),
        "LEGACY_COMMAND_CONFLICT",
    );
    assert_eq!(payload(peer.invoke(op, command, request.clone())), result);
    assert_eq!(fixture.bytes(), reserved);
    drop(peer);
    drop(server);

    // Append a later owner to the synthetic copy between daemon lifetimes.
    // An exact replay must still read the version recorded by the first open.
    let db = Connection::open(fixture.root.join("recovery.db")).unwrap();
    db.execute_batch(
        "BEGIN IMMEDIATE;
         UPDATE core_state SET ingress_seq=ingress_seq+1 WHERE id=1;
         INSERT INTO notebook_dim
         SELECT 'legacy', 2, 'journey-terminal-drafts', 1, '2026-07-03T00:00:00Z', ingress_seq
         FROM core_state WHERE id=1;
         COMMIT;",
    )
    .unwrap();
    drop(db);
    let changed = fixture.bytes();
    fs::write(&pending, b"unpublished").unwrap();
    let pin = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .open(&pending)
        .unwrap();
    let server = fixture.start("legacy-write-serve", "aide-legacy-write-qa-");
    let mut peer = Peer::open(&server, &fixture);
    refused(
        peer.invoke(op, command, changed_title),
        "LEGACY_COMMAND_CONFLICT",
    );
    refused(
        peer.invoke(
            op,
            command,
            json!({"notebookId":"other","journeyTitle":"Unused"}),
        ),
        "LEGACY_COMMAND_CONFLICT",
    );
    assert_eq!(payload(peer.invoke(op, command, request.clone())), result);
    assert_eq!(fixture.bytes(), changed);
    assert_eq!(fs::read(&pending).unwrap(), b"unpublished");
    drop(pin);
    fs::remove_file(&pending).unwrap();

    assert_eq!(
        payload(peer.invoke(op, "fresh-open", request)),
        json!({"notebookId":"legacy","journeyId":"journey-terminal-drafts"}),
    );
    fixture.unchanged_source();
}
