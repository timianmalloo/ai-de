#[cfg(windows)]
mod legacy;
#[cfg(windows)]
#[allow(
    dead_code,
    reason = "Shared with the offline recovery CLI, which owns import and transitions"
)]
#[path = "../aide-recover/paths.rs"]
mod paths;
#[cfg(windows)]
mod pipe;
#[cfg(windows)]
mod protocol;
#[cfg(windows)]
mod records;
#[cfg(windows)]
#[allow(
    dead_code,
    reason = "Shared with the offline recovery CLI, which owns import and transitions"
)]
#[path = "../aide-recover/store.rs"]
mod store;

use std::ffi::OsString;
use std::io::{self, Write};
use std::process::ExitCode;
use std::time::Instant;

type Result<T> = std::result::Result<T, &'static str>;

const HELP: &str = "\
aide-daemon — local Windows notebook IPC for a disposable aide-recover copy

  aide-daemon legacy-serve ROOT WORKSPACE_PATH ENDPOINT
  aide-daemon legacy-write-serve ROOT WORKSPACE_PATH ENDPOINT
  aide-daemon legacy-client MAJOR PIPE_NAME SERVER_PID WORKSPACE_PATH OPERATION [JSON_PAYLOAD]
  aide-daemon serve ROOT WORKSPACE_PATH ENDPOINT
  aide-daemon client ENDPOINT SERVER_PID WORKSPACE_PATH status
  aide-daemon client ENDPOINT SERVER_PID WORKSPACE_PATH notebook.save TOKEN COMMAND_ID NOTEBOOK PARENT < BODY
  aide-daemon client ENDPOINT SERVER_PID WORKSPACE_PATH command.get COMMAND_ID
  aide-daemon client ENDPOINT SERVER_PID WORKSPACE_PATH notebook.open NOTEBOOK latest|REVISION

Legacy clients use wire 2 or 3 on a separate pipe. legacy-serve uses
aide-legacy-qa-ENDPOINT and accepts only reads on a verified recovery copy.
Both majors offer ping, epoch and describe. Wire 3 also offers
notebook.revision.latest and attempt.read. JSON_PAYLOAD uses native JSON.
legacy-write-serve uses the separate aide-legacy-write-qa-ENDPOINT pipe (v3 only)
for notebook.open and notebook.revision.save on an owned, upgraded recovery copy.
The Windows owner, connection capability and current copy epoch guard writes.

Use aide-recover import and upgrade on a closed disposable v2 copy before saving.
Start serve and use its readiness line for ENDPOINT and SERVER_PID. WORKSPACE_PATH
is the original absolute ASCII drive path used to derive the workspace identity.
ENDPOINT accepts 1–80 ASCII letters, digits or hyphens. The daemon serves one
connection at a time for the owner Windows account and holds the recovery lock
until it exits. Successful client commands print JSON. Refusals go to stderr.

Save uses the current copy fence TOKEN from status. Give each logical save a stable
COMMAND_ID (up to 128 ASCII letters, digits, dots, hyphens or underscores). PARENT
is the latest positive revision number, or 'none' for the first revision. Send
1–1048576 UTF-8 bytes on stdin, then EOF. After a lost reply, use command.get or
resubmit the same save with its original ID, token and payload. A later phase
fences saves, and command.get and notebook.open still read committed history.

Stop the daemon before an offline aide-recover rollback, then restart it to read
the recovered copy. This endpoint never imports, upgrades or rolls back a store.
";

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if matches!(args.as_slice(), [flag] if flag == "--help" || flag == "-h") {
        return match io::stdout().lock().write_all(HELP.as_bytes()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        };
    }

    let started = Instant::now();
    let mode = match args.first().and_then(|arg| arg.to_str()) {
        Some("serve") => "serve",
        Some("client") => "client",
        Some("legacy-serve") => "legacy-serve",
        Some("legacy-write-serve") => "legacy-write-serve",
        Some("legacy-client") => "legacy-client",
        _ => "usage",
    };
    let result = run(mode, args.get(1..).unwrap_or_default());
    let _ = writeln!(
        io::stderr().lock(),
        r#"{{"event":"daemon_cli","mode":"{mode}","code":"{}","elapsed_ms":{}}}"#,
        result.as_ref().err().map(String::as_str).unwrap_or("OK"),
        started.elapsed().as_millis()
    );
    match result.as_ref().map_err(String::as_str) {
        Ok(()) => ExitCode::SUCCESS,
        Err("USAGE") => ExitCode::from(2),
        Err(_) => ExitCode::FAILURE,
    }
}

#[cfg(not(windows))]
fn run(_: &str, _: &[OsString]) -> std::result::Result<(), String> {
    Err("WINDOWS_REQUIRED".into())
}

#[cfg(windows)]
fn run(mode: &str, args: &[OsString]) -> protocol::ClientResult<()> {
    use protocol::{Command, Selector};
    use std::io::Read;
    use std::path::Path;

    fn text(arg: &OsString) -> Result<&str> {
        arg.to_str().ok_or("USAGE")
    }

    fn positive(arg: &str) -> Result<i64> {
        arg.parse()
            .ok()
            .filter(|n| *n > 0)
            .ok_or("INVALID_REVISION")
    }

    match (mode, args) {
        ("legacy-serve" | "legacy-write-serve", [root, workspace, endpoint]) => Ok(legacy::serve(
            Path::new(root),
            &store::workspace_id(text(workspace)?)?,
            text(endpoint)?,
            mode == "legacy-write-serve",
        )?),
        ("legacy-client", [major, name, pid, workspace, operation, tail @ ..])
            if tail.len() <= 1 =>
        {
            let major = legacy::Major::parse(text(major)?)?;
            let pid = text(pid)?
                .parse::<u32>()
                .ok()
                .filter(|pid| *pid != 0)
                .ok_or("USAGE")?;
            let payload = tail.first().map(text).transpose()?;
            legacy::client(
                major,
                text(name)?,
                pid,
                &store::workspace_id(text(workspace)?)?,
                text(operation)?,
                payload,
            )
        }
        ("serve", [root, workspace, endpoint]) => Ok(protocol::serve(
            Path::new(root),
            &store::workspace_id(text(workspace)?)?,
            text(endpoint)?,
        )?),
        ("client", [endpoint, pid, workspace, operation, tail @ ..]) => {
            let pid = text(pid)?
                .parse::<u32>()
                .ok()
                .filter(|pid| *pid != 0)
                .ok_or("USAGE")?;
            let workspace = store::workspace_id(text(workspace)?)?;
            let command = match (text(operation)?, tail) {
                ("status", []) => Command::Status,
                ("command.get", [id]) => Command::GetReceipt {
                    command_id: text(id)?.to_owned(),
                },
                ("notebook.open", [notebook, selector]) => Command::Open {
                    notebook: text(notebook)?.to_owned(),
                    selector: match text(selector)? {
                        "latest" => Selector::Latest,
                        revision => Selector::Exact(positive(revision)?),
                    },
                },
                ("notebook.save", [token, id, notebook, parent]) => {
                    let parent = match text(parent)? {
                        "none" => 0,
                        revision => positive(revision)?,
                    };
                    let mut body = Vec::new();
                    io::stdin()
                        .lock()
                        .take(store::MAX_BODY as u64 + 1)
                        .read_to_end(&mut body)
                        .map_err(|_| "INVALID_BODY")?;
                    if body.is_empty() || body.len() > store::MAX_BODY {
                        return Err("INVALID_BODY".into());
                    }
                    Command::Save(records::Save {
                        token: text(token)?.to_owned(),
                        command_id: text(id)?.to_owned(),
                        notebook: text(notebook)?.to_owned(),
                        parent,
                        body: String::from_utf8(body).map_err(|_| "INVALID_BODY")?,
                    })
                }
                _ => return Err("USAGE".into()),
            };
            let reply = protocol::client(text(endpoint)?, pid, &workspace, command)?;
            let mut out = io::BufWriter::new(io::stdout().lock());
            match reply {
                protocol::Reply::Status(status) => write_json(&mut out, &status)?,
                protocol::Reply::Receipt(receipt) => write_json(&mut out, &receipt)?,
                protocol::Reply::Revision(revision) => write_json(&mut out, &revision)?,
            }
            Ok(out.flush().map_err(|_| "OUTPUT_FAILED")?)
        }
        _ => Err("USAGE".into()),
    }
}

#[cfg(windows)]
fn write_json(out: &mut dyn Write, value: &impl serde::Serialize) -> Result<()> {
    serde_json::to_writer(&mut *out, value).map_err(|_| "OUTPUT_FAILED")?;
    out.write_all(b"\n").map_err(|_| "OUTPUT_FAILED")
}
