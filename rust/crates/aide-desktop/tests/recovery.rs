#![cfg(windows)]

use rusqlite::{Connection, params};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const DDL: &str = include_str!("../../../../src/AiDe.Core/Store/WorkspaceSchema.cs");
const WORKSPACE: &str = r"C:\Synthetic Labs\Recovery Fixture";
const WRONG: &str = r"C:\Synthetic Labs\Other Fixture";
const LEGACY_BODY: &str = "first\r\n🧪\0end";
const CANDIDATE_BODY: &[u8] = "second\n雪\0end".as_bytes();

struct Root(PathBuf);

impl Root {
    fn new() -> Self {
        static COUNT: AtomicU64 = AtomicU64::new(0);
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "aide-recovery-{}-{now}-{}",
            std::process::id(),
            COUNT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    fn command(&self, verb: &str, workspace: &str, tail: &[&str]) -> Command {
        let mut command = executable();
        command.arg(verb).arg(&self.0).arg(workspace).args(tail);
        command
    }

    fn run(&self, verb: &str, workspace: &str, tail: &[&str]) -> Output {
        self.command(verb, workspace, tail).output().unwrap()
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn executable() -> Command {
    Command::new(env!("CARGO_BIN_EXE_aide-recover"))
}

fn workspace_id() -> String {
    let bytes = Sha256::digest(b"c:\\synthetic labs\\recovery fixture");
    format!(
        "aide.{:032x}",
        u128::from_be_bytes(bytes[..16].try_into().unwrap())
    )
}

fn literal(name: &str) -> String {
    let start = format!("const string {name} = \"\"\"");
    DDL.split_once(&start)
        .unwrap()
        .1
        .split_once("\"\"\"")
        .unwrap()
        .0
        .lines()
        .map(|line| line.strip_prefix("        ").unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n")
}

fn guards(db: &Connection, name: &str) {
    let tables = DDL
        .split_once(&format!("string[] {name} ="))
        .unwrap()
        .1
        .split_once("];")
        .unwrap()
        .0;
    for table in tables.split('"').skip(1).step_by(2) {
        db.execute_batch(&format!(
            "CREATE TRIGGER trg_{table}_no_update BEFORE UPDATE ON {table}
                BEGIN SELECT RAISE(ABORT, 'AIDE-STORE-IMMUTABLE-VIOLATION'); END;

             CREATE TRIGGER trg_{table}_no_delete BEFORE DELETE ON {table}
                BEGIN SELECT RAISE(ABORT, 'AIDE-STORE-IMMUTABLE-VIOLATION'); END;"
        ))
        .unwrap();
    }
}

// WorkspaceSchema's actual frozen DDL, with both creation paths and a migrated NULL body hash.
fn legacy(path: &Path, migrated: bool) {
    let db = Connection::open(path).unwrap();
    db.execute_batch(&literal("CreateSql")).unwrap();
    if migrated {
        db.execute_batch("INSERT INTO schema_version VALUES (1, '2026-07-01T00:00:00Z');")
            .unwrap();
        guards(&db, "V1FactTables");
        db.execute(
            "INSERT INTO prompt_revision_fact VALUES
            ('notebook', 1, ?1, '2026-08-01T00:00:00Z', 1)",
            [LEGACY_BODY],
        )
        .unwrap();
    }
    db.execute_batch(&literal("V2Sql")).unwrap();
    if !migrated {
        guards(&db, "V1FactTables");
        db.execute_batch(
            "INSERT INTO journey_dim (journey_id,version_no,purpose,title,recorded_at,ingress_seq)
            VALUES ('journey',1,'work','Synthetic','2026-07-02T00:00:00Z',1);
            INSERT INTO notebook_dim VALUES ('notebook',1,'journey',0,'2026-07-02T00:00:00Z',2);",
        )
        .unwrap();
        db.execute(
            "INSERT INTO prompt_revision_fact VALUES
            ('notebook',1,?1,'2026-08-01T00:00:00Z',3,NULL,?2)",
            params![
                LEGACY_BODY,
                format!("{:x}", Sha256::digest(LEGACY_BODY.as_bytes()))
            ],
        )
        .unwrap();
    } else {
        db.execute_batch(
            "INSERT INTO notebook_dim VALUES
            ('notebook',1,NULL,1,'2026-07-02T00:00:00Z',2);",
        )
        .unwrap();
    }
    guards(&db, "V2FactTables");
    db.execute_batch(
        "PRAGMA journal_mode=WAL;
        INSERT INTO schema_version VALUES (2, '2026-07-02T00:00:00Z');
        INSERT INTO core_state VALUES (1, 4, 9);",
    )
    .unwrap();
    // The real daemon may leave workspace_dim empty. Attempts and receipts bind these rows.
    db.execute(
        "INSERT INTO command_receipt_fact VALUES
         (?1,'operator','Save','saved','Completed',NULL,'2026-06-01T00:00:00Z',4)",
        [workspace_id()],
    )
    .unwrap();
    db.execute(
        "INSERT INTO dispatch_attempt_fact
         (dispatch_key, workspace_id, workspace_epoch, draft_id, revision_no, session_id,
          session_generation, attempted_at, ingress_seq, scope_snapshot)
         VALUES ('attempt',?1,4,'notebook',1,'session',1,'2026-05-01T00:00:00Z',5,'scope-A')",
        [workspace_id()],
    )
    .unwrap();
    db.execute_batch(
        "INSERT INTO dispatch_outcome_fact VALUES
         ('attempt',6,'DeliveryUnknown',NULL,'2026-04-01T00:00:00Z','relay_lost',NULL);
         INSERT INTO dispatch_attempt_fact
         (dispatch_key, workspace_id, workspace_epoch, draft_id, revision_no, session_id,
          session_generation, attempted_at, ingress_seq)
         SELECT 'unresolved',workspace_id,4,'notebook',1,'session',1,'2026-03-01T00:00:00Z',7
         FROM dispatch_attempt_fact WHERE dispatch_key='attempt';
         INSERT INTO permission_decision_fact VALUES
         ('session','run',1,'exec','scope-A','synthetic-hash','[\"deny\"]','deny','operator',
          NULL,'2026-02-01T00:00:00Z',8);
         INSERT INTO scope_generation_desired_fact VALUES
         ('scope-A',1,'baseline','2026-01-01T00:00:00Z',9);",
    )
    .unwrap();
}

fn success(out: Output) -> Vec<u8> {
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    out.stdout
}

fn refused(out: Output, code: &str) {
    assert!(!out.status.success());
    assert!(out.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains(code), "expected {code}, got {stderr}");
    assert!(
        !stderr.contains("first") && !stderr.contains(WORKSPACE),
        "{stderr}"
    );
}

fn json(out: Output) -> Value {
    serde_json::from_slice(&success(out)).unwrap()
}

fn token(value: &Value) -> &str {
    value["token"].as_str().unwrap()
}

fn export(root: &Root) -> Vec<Value> {
    String::from_utf8(success(root.run("export", WORKSPACE, &[])))
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn rows(export: &[Value]) -> impl Iterator<Item = &Value> {
    export.iter().filter(|row| row["kind"] == "record")
}

fn append(root: &Root, token: &str, revision: &str, body: &[u8]) -> Output {
    let mut child = root
        .command("append", WORKSPACE, &[token, "notebook", revision])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(body).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn round_trip_preserves_legacy_history_and_recovers_candidate_facts() {
    let help = success(executable().arg("--help").output().unwrap());
    for term in [
        "import",
        "upgrade",
        "append",
        "rollback",
        "export",
        "read",
        "disposable",
    ] {
        assert!(String::from_utf8_lossy(&help).contains(term));
    }

    for migrated in [false, true] {
        let root = Root::new();
        let source = root.path("legacy.db");
        legacy(&source, migrated);
        let bytes = fs::read(&source).unwrap();
        assert_eq!(
            &bytes[18..20],
            &[2, 2],
            "legacy WAL-mode header without sidecars"
        );
        let imported = json(root.run("import", WORKSPACE, &[]));
        assert_eq!(imported["workspace"], workspace_id());
        assert_eq!(
            imported["source_sha256"],
            format!("{:x}", Sha256::digest(&bytes))
        );
        assert_eq!(imported["phase"], "imported");
        let old = export(&root);
        let original_rows: Vec<_> = rows(&old).cloned().collect();
        assert_eq!(original_rows.len(), if migrated { 8 } else { 9 });
        let revisions = original_rows
            .iter()
            .find(|r| r["table"] == "prompt_revision_fact")
            .unwrap();
        assert_eq!(revisions["values"]["body"], LEGACY_BODY);
        assert_eq!(revisions["values"]["body_sha"].is_null(), migrated);
        let outcome = original_rows
            .iter()
            .find(|r| r["table"] == "dispatch_outcome_fact")
            .unwrap();
        assert_eq!(outcome["values"]["state"], "DeliveryUnknown");
        assert_eq!(outcome["values"]["cause"], "relay_lost");
        assert_eq!(
            original_rows
                .iter()
                .filter(|r| r["table"] == "dispatch_attempt_fact")
                .count(),
            2
        );
        let denied = original_rows
            .iter()
            .find(|r| r["table"] == "permission_decision_fact")
            .unwrap();
        assert_eq!(denied["values"]["option_chosen"], "deny");
        assert!(
            original_rows
                .windows(2)
                .all(|w| w[0]["sequence"].as_i64() < w[1]["sequence"].as_i64())
        );

        let candidate = json(root.run("upgrade", WORKSPACE, &[token(&imported)]));
        assert_eq!(candidate["phase"], "candidate");
        refused(
            root.run("upgrade", WORKSPACE, &[token(&imported)]),
            "STALE_TOKEN",
        );
        refused(
            root.run("rollback", WORKSPACE, &[token(&imported)]),
            "STALE_TOKEN",
        );
        refused(root.run("read", WRONG, &[]), "WRONG_WORKSPACE");
        let saved = json(append(&root, token(&candidate), "2", CANDIDATE_BODY));
        assert_eq!(saved["sequence"], 10);
        assert_eq!(saved["replayed"], false);
        let replay = json(append(&root, token(&candidate), "2", CANDIDATE_BODY));
        assert_eq!(replay["sequence"], 10);
        assert_eq!(replay["replayed"], true);
        refused(
            append(&root, token(&candidate), "2", b"different"),
            "REVISION_CONFLICT",
        );
        refused(
            append(&root, token(&candidate), "4", b"gap"),
            "REVISION_ORDER",
        );

        let recovered = json(root.run("rollback", WORKSPACE, &[token(&candidate)]));
        assert_eq!(recovered["phase"], "recovered");
        assert_eq!(json(root.run("read", WORKSPACE, &[])), recovered);
        refused(
            root.run("rollback", WORKSPACE, &[token(&candidate)]),
            "STALE_TOKEN",
        );
        refused(
            root.run("append", WORKSPACE, &[token(&candidate), "notebook", "3"]),
            "STALE_TOKEN",
        );
        refused(
            root.run("append", WORKSPACE, &[token(&recovered), "notebook", "3"]),
            "INVALID_PHASE",
        );
        refused(
            root.run("upgrade", WORKSPACE, &[token(&recovered)]),
            "INVALID_PHASE",
        );
        refused(root.run("import", WORKSPACE, &[]), "ALREADY_IMPORTED");

        let new = export(&root);
        let recovered_rows: Vec<_> = rows(&new).collect();
        assert_eq!(recovered_rows.len(), original_rows.len() + 1);
        assert!(
            recovered_rows
                .iter()
                .zip(&original_rows)
                .all(|(a, b)| *a == b)
        );
        let last = recovered_rows.last().unwrap();
        assert_eq!(last["sequence"], 10);
        assert_eq!(
            last["values"]["body"],
            std::str::from_utf8(CANDIDATE_BODY).unwrap()
        );
        assert_eq!(last["values"]["parent_revision_no"], 1);
        assert_eq!(
            last["values"]["body_sha"],
            format!("{:x}", Sha256::digest(CANDIDATE_BODY))
        );
        assert_eq!(new[0]["phase"], "recovered");
        assert_eq!(new.last().unwrap()["count"], recovered_rows.len());
        assert_eq!(
            rows(&new)
                .filter(|r| r["table"] == "dispatch_attempt_fact")
                .map(|r| &r["values"]["workspace_epoch"])
                .collect::<Vec<_>>(),
            vec![&Value::from(4), &Value::from(4)]
        );
        let notebook =
            String::from_utf8(success(root.run("read", WORKSPACE, &["notebook"]))).unwrap();
        let notebook: Vec<Value> = notebook
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(notebook[0]["phase"], "recovered");
        assert_eq!(notebook.last().unwrap()["count"], 2);
        assert_eq!(
            rows(&notebook).collect::<Vec<_>>(),
            rows(&new)
                .filter(|r| r["table"] == "prompt_revision_fact")
                .collect::<Vec<_>>()
        );

        // Independent SQL oracle, using neither the executable's query nor its JSON encoder.
        let copy = Connection::open_with_flags(
            root.path("recovery.db"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap();
        assert_eq!(
            copy.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
                .unwrap(),
            "ok"
        );
        let bodies: Vec<(i64, Vec<u8>)> = copy.prepare(
            "SELECT ingress_seq, CAST(body AS BLOB) FROM prompt_revision_fact ORDER BY ingress_seq"
        ).unwrap().query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap().collect::<rusqlite::Result<_>>().unwrap();
        assert_eq!(
            bodies,
            vec![
                (
                    if migrated { 1 } else { 3 },
                    LEGACY_BODY.as_bytes().to_vec()
                ),
                (10, CANDIDATE_BODY.to_vec())
            ]
        );
        assert_eq!(fs::read(&source).unwrap(), bytes);
        for leaf in [
            "legacy.db-wal",
            "legacy.db-shm",
            "legacy.db-journal",
            "recovery.db-wal",
            "recovery.db-shm",
            "recovery.db-journal",
            "pending.db",
        ] {
            assert!(!root.path(leaf).exists(), "unexpected {leaf}");
        }
    }
}

// Drop reaps the child even if a fencing assertion fails.
struct Held(Child);

impl Drop for Held {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn killed_writer_rolls_back_and_competing_process_cannot_enter() {
    let root = Root::new();
    legacy(&root.path("legacy.db"), false);
    let imported = json(root.run("import", WORKSPACE, &[]));
    let candidate = json(root.run("upgrade", WORKSPACE, &[token(&imported)]));
    let candidate_token = token(&candidate);
    let mut held = Held(
        root.command("append", WORKSPACE, &[candidate_token, "notebook", "2"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    );

    let before = fs::read(root.path("recovery.db")).unwrap();
    wait_for_body(&mut held);

    refused(
        root.run("rollback", WORKSPACE, &[candidate_token]),
        "WRITER_BUSY",
    );
    refused(
        root.run("append", WORKSPACE, &[candidate_token, "notebook", "2"]),
        "WRITER_BUSY",
    );
    assert!(root.path("pending.db-journal").is_file());
    held.0.kill().unwrap();
    assert!(!held.0.wait().unwrap().success());
    assert_eq!(fs::read(root.path("recovery.db")).unwrap(), before);
    assert_eq!(json(root.run("read", WORKSPACE, &[])), candidate);

    let resumed = json(append(&root, candidate_token, "2", CANDIDATE_BODY));
    assert_eq!(
        resumed["sequence"], 10,
        "uncommitted sequence must roll back"
    );
    assert_eq!(resumed["replayed"], false);
    assert!(!root.path("pending.db").exists());

    // With stdout disconnected before commit, the append commits but its reply fails.
    let mut missed = Held(
        root.command("append", WORKSPACE, &[candidate_token, "notebook", "3"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    wait_for_body(&mut missed);
    drop(missed.0.stdout.take().unwrap());
    missed
        .0
        .stdin
        .take()
        .unwrap()
        .write_all(b"lost reply")
        .unwrap();
    assert!(!missed.0.wait().unwrap().success());
    let replay = json(append(&root, candidate_token, "3", b"lost reply"));
    assert_eq!(replay["sequence"], 11);
    assert_eq!(replay["replayed"], true);

    let other = Root::new();
    legacy(&other.path("legacy.db"), false);
    let other_imported = json(other.run("import", WORKSPACE, &[]));
    let other_candidate = json(other.run("upgrade", WORKSPACE, &[token(&other_imported)]));
    assert_ne!(token(&other_candidate), candidate_token);
    refused(
        other.run("rollback", WORKSPACE, &[candidate_token]),
        "STALE_TOKEN",
    );
}

fn wait_for_body(held: &mut Held) {
    let stderr = held.0.stderr.take().unwrap();
    let (send, receive) = std::sync::mpsc::channel();
    let reader = std::thread::spawn(move || {
        let mut lines = BufReader::new(stderr).lines();
        let ready = lines.find_map(|line| {
            let line = line.unwrap();
            line.contains("awaiting_body").then_some(line)
        });
        let _ = send.send(ready);
    });
    let ready = receive
        .recv_timeout(Duration::from_secs(10))
        .unwrap()
        .expect("writer reached body input");
    reader.join().unwrap();
    assert!(ready.contains("awaiting_body"), "{ready}");
}

#[test]
fn refusals_do_not_publish_or_modify_a_source() {
    let root = Root::new();
    let original = root.path("legacy.db");
    legacy(&original, false);
    let bytes = fs::read(&original).unwrap();
    refused(root.run("import", WRONG, &[]), "WRONG_WORKSPACE");
    assert!(!root.path("recovery.db").exists());
    assert_eq!(fs::read(&original).unwrap(), bytes);

    for suffix in ["-wal", "-shm", "-journal"] {
        let sidecar = root.path(&format!("legacy.db{suffix}"));
        fs::write(&sidecar, b"sentinel").unwrap();
        refused(root.run("import", WORKSPACE, &[]), "SIDECAR");
        assert_eq!(fs::read(&sidecar).unwrap(), b"sentinel");
        fs::remove_file(sidecar).unwrap();
    }

    // An open writable handle is a live source even if its sidecars have not been created.
    let live = fs::OpenOptions::new().write(true).open(&original).unwrap();
    refused(root.run("import", WORKSPACE, &[]), "FILE_BUSY");
    drop(live);
    assert_eq!(fs::read(&original).unwrap(), bytes);

    let alias = root.path("alias");
    fs::hard_link(&original, &alias).unwrap();
    refused(root.run("import", WORKSPACE, &[]), "UNSAFE_PATH");
    fs::remove_file(alias).unwrap();
    // A sibling junction with a permitted leaf name still cannot alias the disposable root.
    let junction = root.0.with_file_name(format!(
        "{}-link",
        root.0.file_name().unwrap().to_str().unwrap()
    ));
    let link = Command::new("cmd.exe")
        .args(["/d", "/c", "mklink", "/J"])
        .arg(&junction)
        .arg(&root.0)
        .output()
        .unwrap();
    assert!(link.status.success(), "{link:?}");
    let attempt = executable()
        .arg("import")
        .arg(&junction)
        .arg(WORKSPACE)
        .output()
        .unwrap();
    fs::remove_dir(&junction).unwrap();
    refused(attempt, "UNSAFE_PATH");
    let nested = root.path("nested");
    fs::create_dir(&nested).unwrap();
    refused(
        executable()
            .args(["import"])
            .arg(nested)
            .arg(WORKSPACE)
            .output()
            .unwrap(),
        "UNSAFE_PATH",
    );
    refused(root.run("cutover", WORKSPACE, &[]), "USAGE");

    // V2 version rows alone must not let a malformed or unexpected SQLite shape through.
    let db = Connection::open(&original).unwrap();
    db.execute_batch("CREATE TABLE extra(data TEXT);").unwrap();
    drop(db);
    let changed = fs::read(&original).unwrap();
    refused(root.run("import", WORKSPACE, &[]), "UNSUPPORTED_SCHEMA");
    assert_eq!(fs::read(&original).unwrap(), changed);
    fs::write(&original, &bytes).unwrap();

    let db = Connection::open(&original).unwrap();
    db.execute_batch("INSERT INTO schema_version VALUES (3, '2026-10-01T00:00:00Z');")
        .unwrap();
    drop(db);
    refused(root.run("import", WORKSPACE, &[]), "UNSUPPORTED_SCHEMA");
    fs::write(&original, &bytes).unwrap();

    let db = Connection::open(&original).unwrap();
    db.execute_batch(
        "INSERT INTO command_receipt_fact VALUES
        ('aide.foreign','operator','Save','foreign','Completed',NULL,'2026-06-01T00:00:00Z',9);",
    )
    .unwrap();
    drop(db);
    refused(root.run("import", WORKSPACE, &[]), "WRONG_WORKSPACE");
    fs::write(&original, &bytes).unwrap();

    // An interrupted copy never becomes authoritative and import can recover it.
    fs::write(root.path("pending.db"), b"incomplete copy").unwrap();
    let imported = json(root.run("import", WORKSPACE, &[]));
    assert!(!root.path("pending.db").exists());
    assert_eq!(fs::read(&original).unwrap(), bytes);
    for suffix in ["-wal", "-shm", "-journal"] {
        let sidecar = root.path(&format!("recovery.db{suffix}"));
        fs::write(&sidecar, b"sentinel").unwrap();
        refused(root.run("read", WORKSPACE, &[]), "SIDECAR");
        refused(
            root.run("upgrade", WORKSPACE, &[token(&imported)]),
            "SIDECAR",
        );
        assert_eq!(fs::read(&sidecar).unwrap(), b"sentinel");
        fs::remove_file(sidecar).unwrap();
    }
    let candidate = json(root.run("upgrade", WORKSPACE, &[token(&imported)]));
    refused(
        append(&root, token(&candidate), "2", &[0xff]),
        "INVALID_BODY",
    );
    assert_eq!(
        json(append(&root, token(&candidate), "2", CANDIDATE_BODY))["sequence"],
        10
    );
}

#[test]
fn rejects_malformed_history_even_when_the_schema_and_scope_match() {
    let root = Root::new();
    let source = root.path("legacy.db");
    legacy(&source, false);
    let db = Connection::open(&source).unwrap();
    db.execute_batch(
        "INSERT INTO evidence_link_fact VALUES
         ('link','claim','claim-1',1,'synthetic','local','baseline',
          CAST(X'ff' AS TEXT),'unverified','2026-01-01T00:00:00Z',9);",
    )
    .unwrap();
    drop(db);
    let bytes = fs::read(&source).unwrap();
    refused(root.run("import", WORKSPACE, &[]), "INVALID_HISTORY");
    assert_eq!(fs::read(&source).unwrap(), bytes);
    assert!(!root.path("recovery.db").exists());
}
