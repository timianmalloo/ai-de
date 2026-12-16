#[path = "legacy_reads.rs"]
mod reads;
#[path = "legacy_writes.rs"]
mod writes;

use crate::pipe::{Pipe, Sid, random_id};
use crate::{Result, paths::Root, store, write_json};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::io::{self, Write};
use std::path::Path;
use std::time::{Duration, Instant};

const FRAME_LIMIT: usize = 1024 * 1024;
const FRAME_TIMEOUT: Duration = Duration::from_secs(5);
const CONNECTION_TIMEOUT: Duration = Duration::from_secs(60);

const VERSION: &str = "ipc.unsupported_version";
const MALFORMED: &str = "ipc.malformed_envelope";
const WORKSPACE: &str = "ipc.workspace_mismatch";
const STALE: &str = "ipc.epoch_stale";
const DENIED: &str = "ipc.not_authorized";
const CAPABILITY: &str = "ipc.capability_unknown";
const LIMIT: &str = "ipc.payload_too_large";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Major {
    Two = 2,
    Three = 3,
}

impl Major {
    pub fn parse(value: &str) -> Result<Self> {
        match value {
            "2" => Ok(Self::Two),
            "3" => Ok(Self::Three),
            _ => Err(VERSION),
        }
    }

    fn decode(self, payload: Option<Value>, json_text: bool) -> Result<Option<Value>> {
        match (self, payload) {
            (_, None) => Ok(None),
            (Self::Two, Some(Value::String(text))) if json_text => {
                serde_json::from_str(&text).map_err(|_| MALFORMED)
            }
            (Self::Two, Some(value @ Value::String(_))) | (Self::Three, Some(value)) => {
                Ok(Some(value))
            }
            _ => Err(MALFORMED),
        }
    }

    fn encode(self, payload: Value, json_text: bool) -> Result<Value> {
        if self == Self::Three {
            return Ok(payload);
        }
        if json_text {
            return serde_json::to_string(&payload)
                .map(Value::String)
                .map_err(|_| MALFORMED);
        }
        Ok(match payload {
            Value::String(_) => payload,
            other => Value::String(other.to_string()),
        })
    }
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Message {
    kind: String,
    request: Request,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Request {
    version: i32,
    operation: String,
    command_id: String,
    workspace_id: String,
    workspace_epoch: i64,
    capability: Option<String>,
    payload: Option<Value>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Response {
    ok: bool,
    payload: Option<Value>,
    error_code: Option<String>,
    reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    supported_versions: Option<Vec<i32>>,
}

impl Response {
    fn success(payload: Value) -> Self {
        Self {
            ok: true,
            payload: Some(payload),
            error_code: None,
            reason: None,
            supported_versions: None,
        }
    }

    fn refusal(code: &str) -> Self {
        let reason = match code {
            VERSION => {
                "wire major is unsupported on this endpoint or differs from the connection major"
            }
            WORKSPACE => "this daemon serves a different workspace",
            STALE => "workspace epoch is stale",
            DENIED => "the operation is not authorized",
            CAPABILITY => "the capability is not known on this connection",
            LIMIT => "the payload exceeds the response limit",
            MALFORMED => "invalid envelope, payload or unknown operation",
            writes::COLLISION => "the notebook derivation collides with an existing journey",
            writes::REFERENCE => "the notebook or current parent is required",
            writes::CONFLICT => "the command ID already names a different mutation",
            writes::WRITE_FAILED => "the recovery write could not be completed",
            _ => "the read could not be completed",
        };
        Self {
            ok: false,
            payload: None,
            error_code: Some(code.to_owned()),
            reason: Some(reason.to_owned()),
            supported_versions: None,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Open {
    #[serde(alias = "Capability")]
    capability: String,
    #[serde(alias = "Epoch")]
    epoch: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Describe {
    node_id: String,
    #[serde(default)]
    max_neighbors: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Notebook {
    notebook_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Attempt {
    dispatch_key: String,
}

enum Operation {
    Ping,
    Epoch,
    Describe(Describe),
    Latest(Notebook),
    Attempt(Attempt),
}

impl Operation {
    fn parse(major: Major, name: &str, payload: Option<Value>) -> Result<Self> {
        Ok(match (major, name) {
            (_, "ping") if payload.is_none() => Self::Ping,
            (_, "epoch") if payload.is_none() => Self::Epoch,
            (_, "describe") => {
                let input: Describe = decode_input(payload)?;
                validate_id(&input.node_id)?;
                Self::Describe(input)
            }
            (Major::Three, "notebook.revision.latest") => {
                let input: Notebook = decode_input(payload)?;
                validate_id(&input.notebook_id)?;
                Self::Latest(input)
            }
            (Major::Three, "attempt.read") => {
                let input: Attempt = decode_input(payload)?;
                validate_id(&input.dispatch_key)?;
                Self::Attempt(input)
            }
            (
                Major::Three,
                "notebook.open"
                | "notebook.revision.save"
                | "attempt.begin"
                | "attempt.outcome"
                | "attempt.withdraw"
                | "attempt.sweep",
            )
            | (_, "dispatch.begin" | "dispatch.finalize" | "index.solution") => return Err(DENIED),
            _ => return Err(MALFORMED),
        })
    }

    fn name(&self) -> &'static str {
        match self {
            Self::Ping => "ping",
            Self::Epoch => "epoch",
            Self::Describe(_) => "describe",
            Self::Latest(_) => "notebook.revision.latest",
            Self::Attempt(_) => "attempt.read",
        }
    }

    fn execute(self, root: &Root, workspace: &str, epoch: i64, major: Major) -> Result<Value> {
        store::with_read(root, workspace, |db, state| {
            if epoch != state.epoch {
                return Err(STALE);
            }
            match self {
                Self::Ping => Ok(json!("pong")),
                Self::Epoch => Ok(json!(state.epoch)),
                Self::Describe(input) => reads::describe(db, input, major),
                Self::Latest(input) => reads::latest(db, &input.notebook_id),
                Self::Attempt(input) => reads::attempt(db, workspace, &input.dispatch_key),
            }
        })
    }

    fn validate_response(&self, value: &Value, workspace: &str, epoch: i64) -> Result<()> {
        let valid = match self {
            Self::Ping => value == "pong",
            Self::Epoch => value.as_i64() == Some(epoch),
            Self::Describe(input) => {
                value.pointer("/node/nodeId").and_then(Value::as_str) == Some(&input.node_id)
                    && value.get("neighbors").is_some_and(Value::is_array)
                    && value.get("bounds").is_some_and(Value::is_object)
                    && value.get("sourceRevision").is_some_and(Value::is_string)
            }
            Self::Latest(input) => value.get("revision").is_some_and(|row| {
                row.is_null()
                    || row.get("notebookId").and_then(Value::as_str) == Some(&input.notebook_id)
            }),
            Self::Attempt(input) => value.get("receipt").is_some_and(|row| {
                row.is_null()
                    || (row.pointer("/attempt/dispatchKey").and_then(Value::as_str)
                        == Some(&input.dispatch_key)
                        && row.pointer("/attempt/workspaceId").and_then(Value::as_str)
                            == Some(workspace)
                        && row.get("outcomes").is_some_and(Value::is_array))
            }),
        };
        valid.then_some(()).ok_or("INVALID_RESPONSE")
    }
}

fn validate_id(id: &str) -> Result<()> {
    if id.trim().is_empty() || id.len() > 8192 || id.chars().any(char::is_control) {
        return Err(MALFORMED);
    }
    Ok(())
}

fn decode_input<T: DeserializeOwned>(payload: Option<Value>) -> Result<T> {
    serde_json::from_value(payload.ok_or(MALFORMED)?).map_err(|_| MALFORMED)
}

fn receive<T: DeserializeOwned>(pipe: &mut Pipe, deadline: Instant) -> Result<T> {
    let mut bytes = [0; 4];
    let before = pipe.received;
    if let Err(code) = pipe.read_until_full(&mut bytes, deadline) {
        return Err(if code == "PEER_DISCONNECTED" && before != pipe.received {
            "TRUNCATED_FRAME"
        } else {
            code
        });
    }
    let len = u32::from_be_bytes(bytes) as usize;
    if len > FRAME_LIMIT {
        return Err(LIMIT);
    }
    let mut bytes = vec![0; len];
    pipe.read_until_full(&mut bytes, deadline).map_err(|code| {
        if code == "PEER_DISCONNECTED" {
            "TRUNCATED_FRAME"
        } else {
            code
        }
    })?;
    serde_json::from_slice(&bytes).map_err(|_| MALFORMED)
}

fn send(pipe: &mut Pipe, value: &impl Serialize, deadline: Instant) -> Result<()> {
    let bytes = serde_json::to_vec(value).map_err(|_| MALFORMED)?;
    if bytes.len() > FRAME_LIMIT {
        return Err(LIMIT);
    }
    pipe.write_all(&(bytes.len() as u32).to_be_bytes(), deadline)?;
    pipe.write_all(&bytes, deadline)
}

pub fn serve(path: &Path, workspace: &str, endpoint: &str, allow_writes: bool) -> Result<()> {
    let owner = Sid::current()?;
    let root = Root::lock(path)?;
    let candidate = if allow_writes {
        Some(writes::Candidate::open(&root, workspace, &owner)?)
    } else {
        None
    };
    let epoch = store::with_read(&root, workspace, |_, state| Ok(state.epoch))?;
    let scope = Scope {
        owner: &owner,
        root: &root,
        workspace,
        epoch,
        candidate,
    };
    let (mut pipe, name) = Pipe::listen_legacy(endpoint, &owner, allow_writes)?;
    let mut out = io::stdout().lock();
    write_json(
        &mut out,
        &json!({
            "pid": std::process::id(), "endpoint": endpoint,
            "pipeName": name, "versions": scope.supported_versions()
        }),
    )?;
    out.flush().map_err(|_| "OUTPUT_FAILED")?;
    drop(out);

    loop {
        if let Err(code) = pipe.accept() {
            if code != "PEER_DISCONNECTED" {
                return Err(code);
            }
            pipe.disconnect()?;
            continue;
        }
        let start = Instant::now();
        let result = connection(&mut pipe, &scope);
        let _ = writeln!(
            io::stderr().lock(),
            r#"{{"event":"legacy_connection","code":"{}","elapsed_ms":{},"bytes_in":{},"bytes_out":{}}}"#,
            result.as_ref().err().unwrap_or(&"OK"),
            start.elapsed().as_millis(),
            pipe.received,
            pipe.sent,
        );
        pipe.disconnect()?;
    }
}

struct Session {
    major: Major,
    pid: u32,
    token: String,
}

struct Scope<'a> {
    owner: &'a Sid,
    root: &'a Root,
    workspace: &'a str,
    epoch: i64,
    candidate: Option<writes::Candidate>,
}

impl Scope<'_> {
    fn supported_versions(&self) -> &'static [i32] {
        if self.candidate.is_some() {
            &[Major::Three as i32]
        } else {
            &[Major::Two as i32, Major::Three as i32]
        }
    }
}

fn connection(pipe: &mut Pipe, scope: &Scope<'_>) -> Result<()> {
    let expires = Instant::now() + CONNECTION_TIMEOUT;
    let mut session = None;
    loop {
        let deadline = (Instant::now() + FRAME_TIMEOUT).min(expires);
        let message = receive::<Message>(pipe, deadline);
        let response = match message {
            Ok(message) => {
                let pid = pipe.check_client(scope.owner)?;
                handle(message, pid, &mut session, scope)
            }
            Err(MALFORMED) => {
                pipe.check_client(scope.owner)?;
                Err(MALFORMED)
            }
            Err("PEER_DISCONNECTED") => return Ok(()),
            Err(code) => return Err(code),
        };
        let response = response.unwrap_or_else(|code| Response {
            supported_versions: (code == VERSION).then(|| scope.supported_versions().to_vec()),
            ..Response::refusal(code)
        });
        let deadline = (Instant::now() + FRAME_TIMEOUT).min(expires);
        if let Err(code) = send(pipe, &response, deadline) {
            if code != LIMIT {
                return Err(code);
            }
            send(pipe, &Response::refusal(LIMIT), deadline)?;
        }
    }
}

fn handle(
    message: Message,
    pid: u32,
    session: &mut Option<Session>,
    scope: &Scope<'_>,
) -> Result<Response> {
    let workspace = scope.workspace;
    let epoch = scope.epoch;
    let request = message.request;
    let major = match request.version {
        2 => Major::Two,
        3 => Major::Three,
        _ => return Err(VERSION),
    };
    if !scope.supported_versions().contains(&request.version)
        || session.as_ref().is_some_and(|s| s.major != major)
    {
        return Err(VERSION);
    }
    validate_id(&request.command_id)?;
    if request.workspace_id != workspace {
        return Err(WORKSPACE);
    }
    if message.kind == "open" {
        if request.operation != "open" || request.capability.is_some() || request.payload.is_some()
        {
            return Err(MALFORMED);
        }
        if session.as_ref().is_some_and(|active| active.pid != pid) {
            return Err("ipc.capability_wrong_process");
        }
        let token = random_id()?;
        let payload = if major == Major::Two {
            major.encode(json!({"Capability": token, "Epoch": epoch}), true)?
        } else {
            json!({"capability": token, "epoch": epoch})
        };
        *session = Some(Session { major, pid, token });
        return Ok(Response::success(payload));
    }
    if message.kind != "invoke" {
        return Err(MALFORMED);
    }
    let capability = request
        .capability
        .filter(|token| !token.is_empty())
        .ok_or(DENIED)?;
    let active = session.as_ref().ok_or(CAPABILITY)?;
    if capability != active.token {
        return Err(CAPABILITY);
    }
    if active.pid != pid {
        return Err("ipc.capability_wrong_process");
    }
    if request.workspace_epoch != epoch {
        return Err(STALE);
    }
    let payload = major.decode(request.payload, true)?;
    if let (Some(candidate), name @ ("notebook.open" | "notebook.revision.save")) =
        (&scope.candidate, request.operation.as_str())
    {
        let start = Instant::now();
        let mutation = if name == "notebook.open" {
            decode_input(payload).map(writes::Mutation::Open)
        } else {
            decode_input(payload).map(writes::Mutation::Save)
        };
        let result = mutation.and_then(|mutation| {
            candidate.execute(
                scope.root,
                workspace,
                epoch,
                scope.owner,
                &request.command_id,
                mutation,
            )
        });
        let _ = writeln!(
            io::stderr().lock(),
            r#"{{"event":"legacy_write","major":3,"operation":"{name}","code":"{}","elapsed_ms":{}}}"#,
            result.as_ref().err().unwrap_or(&"OK"),
            start.elapsed().as_millis()
        );
        return result.map(Response::success);
    }
    let operation = Operation::parse(major, &request.operation, payload)?;
    let name = operation.name();
    let start = Instant::now();
    let result = operation
        .execute(scope.root, workspace, epoch, major)
        .and_then(|payload| major.encode(payload, name == "describe"));
    let _ = writeln!(
        io::stderr().lock(),
        r#"{{"event":"legacy_read","major":{},"operation":"{name}","code":"{}","elapsed_ms":{}}}"#,
        major as i32,
        result.as_ref().err().unwrap_or(&"OK"),
        start.elapsed().as_millis()
    );
    result.map(Response::success)
}

pub fn client(
    major: Major,
    pipe_name: &str,
    pid: u32,
    workspace: &str,
    operation: &str,
    payload: Option<&str>,
) -> crate::protocol::ClientResult<()> {
    let payload = payload
        .map(serde_json::from_str::<Option<Value>>)
        .transpose()
        .map_err(|_| MALFORMED)?
        .flatten();
    let command = Operation::parse(major, operation, payload.clone())?;
    let owner = Sid::current()?;
    let mut pipe = Pipe::connect_legacy(pipe_name, workspace, pid, &owner)?;
    let mut request = Message {
        kind: "open".into(),
        request: Request {
            version: major as i32,
            operation: "open".into(),
            command_id: random_id()?,
            workspace_id: workspace.to_owned(),
            workspace_epoch: 0,
            capability: None,
            payload: None,
        },
    };
    let opened = exchange(&mut pipe, &request)?;
    if !opened.ok {
        return print_refusal(opened);
    }
    let payload_open = major.decode(opened.payload, true)?;
    let opened: Open = decode_input(payload_open).map_err(|_| "INVALID_RESPONSE")?;
    if opened.epoch <= 0
        || !(32..=128).contains(&opened.capability.len())
        || !opened
            .capability
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err("INVALID_RESPONSE".into());
    }
    request.kind = "invoke".into();
    request.request.operation = operation.to_owned();
    request.request.command_id = random_id()?;
    request.request.workspace_epoch = opened.epoch;
    request.request.capability = Some(opened.capability.clone());
    request.request.payload = payload
        .map(|payload| major.encode(payload, true))
        .transpose()?;
    let reply = exchange(&mut pipe, &request)?;
    if !reply.ok {
        return print_refusal(reply);
    }
    let value = major
        .decode(
            reply.payload.clone(),
            matches!(command, Operation::Describe(_)),
        )?
        .ok_or("INVALID_RESPONSE")?;
    let value = if major == Major::Two && matches!(command, Operation::Epoch) {
        json!(
            value
                .as_str()
                .and_then(|value| value.parse::<i64>().ok())
                .ok_or("INVALID_RESPONSE")?
        )
    } else {
        value
    };
    command.validate_response(&value, workspace, opened.epoch)?;
    // Never print the handshake or peer-controlled error text. A success that
    // echoes the handshake token is also outside the read contract.
    if reply.error_code.is_some()
        || reply.reason.is_some()
        || reply.supported_versions.is_some()
        || value.to_string().contains(&opened.capability)
    {
        return Err("INVALID_RESPONSE".into());
    }
    print(&reply)?;
    Ok(())
}

fn exchange(pipe: &mut Pipe, request: &Message) -> Result<Response> {
    let deadline = Instant::now() + FRAME_TIMEOUT;
    send(pipe, request, deadline)?;
    receive(pipe, deadline)
}

fn print(reply: &Response) -> Result<()> {
    let mut out = io::stdout().lock();
    write_json(&mut out, reply)?;
    out.flush().map_err(|_| "OUTPUT_FAILED")
}

fn print_refusal(reply: Response) -> crate::protocol::ClientResult<()> {
    if reply.payload.is_some() {
        return Err("INVALID_RESPONSE".into());
    }
    const REPLY_CODES: &[&str] = &[
        VERSION,
        MALFORMED,
        WORKSPACE,
        STALE,
        DENIED,
        CAPABILITY,
        LIMIT,
        reads::READ_FAILED,
        "ipc.capability_wrong_connection",
        "ipc.capability_wrong_process",
        "ipc.capability_revoked",
        "ipc.workspace_locked",
        "ipc.transport_closed",
    ];
    let code = reply
        .error_code
        .as_deref()
        .filter(|code| REPLY_CODES.contains(code))
        .unwrap_or("LEGACY_READ_REFUSED");
    print(&Response::refusal(code))?;
    Err(code.to_owned())
}
