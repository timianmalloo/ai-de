use super::{Result, process, strict_json};
use serde_json::{Value, json};
use std::path::Path;
use std::time::Duration;

// The daemon encodes a body of at most 1 MiB, with JSON escapes up to 6:1.
const REPLY_LIMIT: usize = 6 * 1024 * 1024 + 4096;
// The sibling can wait 3 s to connect, 5 s for the grant and 30 s for a reply.
const TIMEOUT: Duration = Duration::from_secs(40);

pub struct Binding {
    endpoint: String,
    pid: u32,
    workspace: String,
    #[cfg(windows)]
    server: ServerProcess,
}

#[derive(Clone, Copy)]
pub enum Query<'a> {
    Status,
    Notebook(&'a str, Option<i64>),
    Receipt(&'a str),
}

impl Binding {
    pub fn new(endpoint: &str, pid: u32, workspace: &str) -> Result<Self> {
        if endpoint.is_empty()
            || endpoint.len() > 80
            || !endpoint
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return Err("INVALID_ENDPOINT");
        }
        Ok(Self {
            endpoint: endpoint.to_owned(),
            pid,
            workspace: workspace.to_owned(),
            #[cfg(windows)]
            server: ServerProcess::open(pid)?,
        })
    }

    pub fn read(&self, directory: Option<&Path>, query: Query<'_>) -> Result<Value> {
        #[cfg(windows)]
        self.server.check()?;

        let pid = self.pid.to_string();
        let mut args = vec!["client", &self.endpoint, &pid, &self.workspace];
        let selector;
        match query {
            Query::Status => args.push("status"),
            Query::Notebook(name, revision) => {
                selector = revision.map(|number| number.to_string());
                args.extend([
                    "notebook.open",
                    name,
                    selector.as_deref().unwrap_or("latest"),
                ]);
            }
            Query::Receipt(id) => args.extend(["command.get", id]),
        }
        let output = process::run(
            directory,
            process::Tool::Daemon,
            &args,
            TIMEOUT,
            |_, stdout| process::bounded(stdout, REPLY_LIMIT),
        );

        // A result racing the death of the attached server cannot reauthorize
        // the binding. The process handle prevents PID reuse during attachment.
        #[cfg(windows)]
        self.server.check()?;
        let output = output?;
        if !output.status.success() {
            return Err(refusal(&output.stderr));
        }
        let value = strict_json::parse(&output.stdout).map_err(|_| "INVALID_RESPONSE")?;
        project(query, value)
    }
}

fn project(query: Query<'_>, value: Value) -> Result<Value> {
    match query {
        Query::Status => {
            let phase = value["phase"].as_str().ok_or("INVALID_RESPONSE")?;
            let epoch = positive(&value["epoch"]).ok_or("INVALID_RESPONSE")?;
            let ingress = value["ingress_sequence"]
                .as_u64()
                .ok_or("INVALID_RESPONSE")?;
            if !matches!(phase, "imported" | "candidate" | "recovered") {
                return Err("INVALID_RESPONSE");
            }
            // The service's status includes a write fence. Project only the
            // fields needed for a read-only status display.
            Ok(json!({"phase":phase, "epoch":epoch, "ingress_sequence":ingress}))
        }
        Query::Notebook(name, revision) => {
            let actual = positive(&value["revision"]).ok_or("INVALID_RESPONSE")?;
            if value["notebook"] != name
                || revision.is_some_and(|expected| expected != actual)
                || positive(&value["sequence"]).is_none()
                || !value["body"].is_string()
            {
                return Err("INVALID_RESPONSE");
            }
            Ok(value)
        }
        Query::Receipt(id) => {
            let revision_sequence =
                positive(&value["revision_sequence"]).ok_or("INVALID_RESPONSE")?;
            let receipt_sequence =
                positive(&value["receipt_sequence"]).ok_or("INVALID_RESPONSE")?;
            if value["command_id"] != id
                || revision_sequence >= receipt_sequence
                || positive(&value["revision"]).is_none()
                || !value["notebook"].is_string()
            {
                return Err("INVALID_RESPONSE");
            }
            Ok(value)
        }
    }
}

fn positive(value: &Value) -> Option<i64> {
    value.as_i64().filter(|number| *number > 0)
}

fn refusal(stderr: &[u8]) -> &'static str {
    // Render only documented codes from the sibling CLI's final diagnostic.
    // Even an uppercase code from the IPC peer is data until it matches this list.
    const CODES: &[&str] = &[
        "BODY_LIMIT",
        "COMMAND_NOT_FOUND",
        "COPY_MISSING",
        "ENCODE_FAILED",
        "FILE_ACCESS_FAILED",
        "FILE_BUSY",
        "FRAME_LIMIT",
        "INVALID_COMMAND_ID",
        "INVALID_CORRELATION",
        "INVALID_DATABASE",
        "INVALID_ENDPOINT",
        "INVALID_FRAME",
        "INVALID_GRANT",
        "INVALID_HISTORY",
        "INVALID_NOTEBOOK",
        "INVALID_RECEIPT",
        "INVALID_RECOVERY_STATE",
        "INVALID_RESPONSE",
        "INVALID_REVISION",
        "OUTPUT_FAILED",
        "PEER_IDENTITY",
        "PIPE_EVENT_FAILED",
        "PIPE_IO_FAILED",
        "PIPE_TIMEOUT",
        "PIPE_UNAVAILABLE",
        "RANDOM_FAILED",
        "READ_FAILED",
        "REVISION_NOT_FOUND",
        "SIDECAR",
        "SQLITE_FAILED",
        "UNKNOWN_NOTEBOOK",
        "UNSAFE_PATH",
        "UNSAFE_WORKSPACE_PATH",
        "UNSUPPORTED_VERSION",
        "WINDOWS_REQUIRED",
        "WRONG_WORKSPACE",
    ];
    let event = std::str::from_utf8(stderr)
        .ok()
        .and_then(|text| text.lines().last())
        .and_then(|line| strict_json::parse(line.as_bytes()).ok());
    if let Some(event) = event
        && event["event"] == "daemon_cli"
        && event["mode"] == "client"
        && let Some(code) = CODES.iter().find(|code| event["code"] == **code)
    {
        return code;
    }
    "DAEMON_REFUSED"
}

#[cfg(windows)]
struct ServerProcess(std::os::windows::io::OwnedHandle);

#[cfg(windows)]
impl ServerProcess {
    fn open(pid: u32) -> Result<Self> {
        use std::os::windows::io::FromRawHandle;
        use windows_sys::Win32::Storage::FileSystem::SYNCHRONIZE;
        use windows_sys::Win32::System::Threading::OpenProcess;

        // SAFETY: OpenProcess returns a new process handle or null.
        let handle = unsafe { OpenProcess(SYNCHRONIZE, 0, pid) };
        if handle.is_null() {
            return Err("PEER_IDENTITY");
        }
        // SAFETY: the handle is non-null and ownership transfers exactly once.
        Ok(Self(unsafe {
            std::os::windows::io::OwnedHandle::from_raw_handle(handle)
        }))
    }

    fn check(&self) -> Result<()> {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::Foundation::{WAIT_OBJECT_0, WAIT_TIMEOUT};
        use windows_sys::Win32::System::Threading::WaitForSingleObject;

        // SAFETY: the owned process handle stays live for this nonblocking poll.
        match unsafe { WaitForSingleObject(self.0.as_raw_handle(), 0) } {
            WAIT_TIMEOUT => Ok(()),
            WAIT_OBJECT_0 => Err("STALE_DAEMON"),
            _ => Err("PEER_IDENTITY"),
        }
    }
}
