#![cfg(windows)]

use rusqlite::{Connection, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};
use windows_sys::Win32::Storage::FileSystem::{SECURITY_ANONYMOUS, SECURITY_IDENTIFICATION};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetNamedPipeInfo(
        pipe: windows_sys::Win32::Foundation::HANDLE,
        flags: *mut u32,
        out_size: *mut u32,
        in_size: *mut u32,
        max_instances: *mut u32,
    ) -> windows_sys::core::BOOL;
}

const WORKSPACE: &str = r"C:\Synthetic Labs\Wire Fixture";
const WRONG: &str = r"C:\Synthetic Labs\Wrong Fixture";
const DDL: &str = include_str!("../../../../src/AiDe.Core/Store/WorkspaceSchema.cs");

#[test]
fn legacy_cli_rejects_unrecognized_major_without_connecting() {
    let output = Command::new(env!("CARGO_BIN_EXE_aide-daemon"))
        .args([
            "legacy-client",
            "1",
            "aide-legacy-qa-never-opened",
            "1",
            WORKSPACE,
            "ping",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("ipc.unsupported_version"), "{stderr}");
}

struct Fixture {
    root: PathBuf,
    endpoint: String,
}

impl Fixture {
    fn new() -> Self {
        let id = fixture::stamp();
        let endpoint = format!("wire-{}-{id}", std::process::id());
        let root = std::env::temp_dir().join(format!("aide-recovery-{endpoint}"));
        fs::create_dir(&root).unwrap();
        let fixture = Self { root, endpoint };
        seed(&fixture.root.join("legacy.db"));
        successful(
            Command::new(env!("CARGO_BIN_EXE_aide-recover"))
                .arg("import")
                .arg(&fixture.root)
                .arg(WORKSPACE)
                .output()
                .unwrap(),
        );
        fixture
    }

    fn serve(&self, endpoint: &str) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_aide-daemon"));
        command
            .arg("legacy-serve")
            .arg(&self.root)
            .args([WORKSPACE, endpoint]);
        command
    }

    fn start(&self) -> Server {
        let mut process = self
            .serve(&self.endpoint)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let output = process.stdout.take().unwrap();
        let server = Server {
            process,
            name: format!("aide-legacy-qa-{}", self.endpoint),
        };
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let mut line = String::new();
            BufReader::new(output).read_line(&mut line).unwrap();
            let _ = tx.send(line);
        });
        let line = rx.recv_timeout(Duration::from_secs(8)).unwrap();
        let ready: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(ready["pid"], server.process.id());
        assert_eq!(ready["pipeName"], server.name);
        assert!(ready.get("capability").is_none());
        server
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}

struct Server {
    process: Child,
    name: String,
}

impl Server {
    fn connect(&self) -> File {
        self.connect_with_qos(SECURITY_IDENTIFICATION)
    }

    fn connect_with_qos(&self, qos: u32) -> File {
        let deadline = Instant::now() + Duration::from_secs(8);
        loop {
            let result = OpenOptions::new()
                .read(true)
                .write(true)
                .security_qos_flags(qos)
                .open(format!(r"\\.\pipe\{}", self.name));
            match result {
                Ok(pipe) => return pipe,
                Err(err) if Instant::now() >= deadline => panic!("connect failed: {err}"),
                _ => thread::sleep(Duration::from_millis(20)),
            }
        }
    }

    fn client(&self, pid: u32, workspace: &str, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_aide-daemon"))
            .args([
                "legacy-client",
                "3",
                &self.name,
                &pid.to_string(),
                workspace,
            ])
            .args(args)
            .output()
            .unwrap()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

fn successful(output: Output) -> Value {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn denied(output: Output, code: &str) {
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains(code));
}

fn workspace_id() -> String {
    let hash = Sha256::digest(WORKSPACE.to_ascii_lowercase());
    format!(
        "aide.{:032x}",
        u128::from_be_bytes(hash[..16].try_into().unwrap())
    )
}

fn seed(path: &Path) {
    let db = Connection::open(path).unwrap();
    for (schema, facts) in [("CreateSql", "V1FactTables"), ("V2Sql", "V2FactTables")] {
        let sql = DDL
            .split_once(&format!("const string {schema} = \"\"\""))
            .unwrap()
            .1
            .split_once("\"\"\"")
            .unwrap()
            .0;
        db.execute_batch(sql).unwrap();
        let list = DDL
            .split_once(&format!("string[] {facts} ="))
            .unwrap()
            .1
            .split_once("];")
            .unwrap()
            .0;
        for table in list.split('"').skip(1).step_by(2) {
            for operation in ["UPDATE", "DELETE"] {
                db.execute_batch(&format!(
                    "CREATE TRIGGER trg_{table}_no_{suffix} BEFORE {operation} ON {table}
                     BEGIN SELECT RAISE(ABORT, 'AIDE-STORE-IMMUTABLE-VIOLATION'); END;",
                    suffix = operation.to_ascii_lowercase(),
                ))
                .unwrap();
            }
        }
    }
    db.execute_batch(
        "
        INSERT INTO schema_version VALUES (2,'2026-07-02T00:00:00Z');
        INSERT INTO core_state VALUES (1,4,1);
    ",
    )
    .unwrap();
    db.execute(
        "INSERT INTO command_receipt_fact VALUES
         (?1,'fixture','Seed','original','Completed',NULL,'2026-07-02T00:00:00Z',1)",
        params![workspace_id()],
    )
    .unwrap();
}

fn message(version: i32, kind: &str, operation: &str, epoch: i64, grant: Option<&str>) -> Value {
    json!({"kind": kind, "request": {"version": version, "operation": operation,
        "commandId": "fixture-command", "workspaceId": workspace_id(), "workspaceEpoch": epoch,
        "capability": grant, "payload": null}})
}

fn frame(pipe: &mut File, data: &[u8]) -> Value {
    pipe.write_all(&(data.len() as u32).to_be_bytes()).unwrap();
    pipe.write_all(data).unwrap();
    let mut size = [0; 4];
    pipe.read_exact(&mut size).unwrap();
    let size = u32::from_be_bytes(size) as usize;
    assert!(size <= 1024 * 1024);
    let mut payload = vec![0; size];
    pipe.read_exact(&mut payload).unwrap();
    serde_json::from_slice(&payload).unwrap()
}

fn exchange(pipe: &mut File, msg: Value) -> Value {
    frame(pipe, &serde_json::to_vec(&msg).unwrap())
}

#[test]
fn connection_pins_wire_workspace_epoch_and_capability_and_keeps_reads_available() {
    let fixture = Fixture::new();
    let before = fs::read(fixture.root.join("recovery.db")).unwrap();
    let server = fixture.start();
    let mut pipe = server.connect();
    let mut wrong = message(3, "open", "open", 0, None);
    wrong["request"]["workspaceId"] = json!("different");
    assert_eq!(
        exchange(&mut pipe, wrong)["errorCode"],
        "ipc.workspace_mismatch"
    );
    assert_eq!(
        frame(&mut pipe, b"{")["errorCode"],
        "ipc.malformed_envelope"
    );
    let refused = exchange(&mut pipe, message(1, "open", "open", 0, None));
    assert_eq!(refused["ok"], false);
    assert_eq!(refused["errorCode"], "ipc.unsupported_version");
    assert_eq!(refused["supportedVersions"], json!([2, 3]));
    assert!(refused["payload"].is_null());
    let opened = exchange(&mut pipe, message(3, "open", "open", 0, None));
    let capability = opened["payload"]["capability"].as_str().unwrap();
    let epoch = opened["payload"]["epoch"].as_i64().unwrap();
    assert_eq!(epoch, 1);
    for (major, operation, fence, code) in [
        (2, "ping", epoch, "ipc.unsupported_version"),
        (3, "ping", epoch + 1, "ipc.epoch_stale"),
        (3, "notebook.open", epoch, "ipc.not_authorized"),
        (3, "attempt.outcome", epoch, "ipc.not_authorized"),
        (3, "describe", epoch, "ipc.malformed_envelope"),
    ] {
        let reply = exchange(
            &mut pipe,
            message(major, "invoke", operation, fence, Some(capability)),
        );
        assert_eq!(reply["errorCode"], code);
        assert!(reply["payload"].is_null());
        assert!(!reply.to_string().contains(capability));
        if code == "ipc.unsupported_version" {
            assert_eq!(reply["supportedVersions"], json!([2, 3]));
        } else {
            assert!(reply["supportedVersions"].is_null());
        }
    }
    assert_eq!(
        exchange(
            &mut pipe,
            message(3, "invoke", "ping", epoch, Some(capability))
        )["payload"],
        "pong"
    );
    drop(pipe);
    let mut pipe = server.connect();
    assert_eq!(
        exchange(
            &mut pipe,
            message(3, "invoke", "ping", epoch, Some(capability))
        )["errorCode"],
        "ipc.capability_unknown"
    );
    drop(pipe);
    // Oversized prefix is refused before allocation or body reads. A fresh
    // client must be able to use the same endpoint afterward.
    let mut pipe = server.connect();
    pipe.write_all(&(1024_u32 * 1024 + 1).to_be_bytes())
        .unwrap();
    assert!(pipe.read_exact(&mut [0]).is_err());
    drop(pipe);
    let ping = successful(server.client(server.process.id(), WORKSPACE, &["ping"]));
    assert_eq!(ping["payload"], "pong");
    assert!(!ping.to_string().contains(capability));
    drop(server);
    assert_eq!(fs::read(fixture.root.join("recovery.db")).unwrap(), before);
}

#[test]
fn private_pipe_refuses_wrong_pid_competing_listener_and_foreign_names() {
    let fixture = Fixture::new();
    let other = Fixture::new();
    let server = fixture.start();
    denied(
        other.serve(&fixture.endpoint).output().unwrap(),
        "PIPE_LISTEN_FAILED",
    );
    denied(
        server.client(std::process::id(), WORKSPACE, &["ping"]),
        "PEER_IDENTITY",
    );
    denied(
        server.client(server.process.id(), WRONG, &["ping"]),
        "ipc.workspace_mismatch",
    );
    let output = Command::new(env!("CARGO_BIN_EXE_aide-daemon"))
        .args([
            "legacy-client",
            "3",
            r"\\.\pipe\foreign",
            &server.process.id().to_string(),
            WORKSPACE,
            "ping",
        ])
        .output()
        .unwrap();
    denied(output, "INVALID_ENDPOINT");
    let mut anonymous = server.connect_with_qos(SECURITY_ANONYMOUS);
    let mut instances = 0;
    // SAFETY: the pipe and writable max-instances output are live. Other outputs are optional.
    let ok = unsafe {
        GetNamedPipeInfo(
            anonymous.as_raw_handle(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut instances,
        )
    };
    assert_ne!(ok, 0);
    assert_eq!(instances, 1);

    let bytes = serde_json::to_vec(&message(3, "open", "open", 0, None)).unwrap();
    let mut hello = (bytes.len() as u32).to_be_bytes().to_vec();
    hello.extend(bytes);
    anonymous.write_all(&hello).unwrap();
    assert!(anonymous.read_exact(&mut [0]).is_err());
    drop(anonymous);
    let response = successful(server.client(server.process.id(), WORKSPACE, &["epoch"]));
    assert_eq!(response["payload"], 1);
}

#[test]
fn a_partial_frame_times_out_and_releases_the_single_listener() {
    let fixture = Fixture::new();
    let server = fixture.start();
    let mut pipe = server.connect();
    pipe.write_all(&[0, 0]).unwrap();
    assert!(pipe.read_exact(&mut [0]).is_err());
    let reply = successful(server.client(server.process.id(), WORKSPACE, &["ping"]));
    assert_eq!(reply["payload"], "pong");
}

#[path = "support/fixture.rs"]
mod fixture;
