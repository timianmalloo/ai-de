use crate::pipe::{Pipe, Sid, random_id};
use crate::{Result, paths::Root, records, store, write_json};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::json;
use std::io::{self, Write};
use std::path::Path;
use std::time::{Duration, Instant};

pub type ClientResult<T> = std::result::Result<T, String>;

const VERSION: u32 = 1;
const CONTROL_LIMIT: usize = 4096;
// JSON can encode a single body byte as six bytes, plus the bounded metadata.
const FRAME_LIMIT: usize = 6 * store::MAX_BODY + CONTROL_LIMIT;
const INPUT_TIMEOUT: Duration = Duration::from_secs(5);
const OUTPUT_TIMEOUT: Duration = Duration::from_secs(5);
const CLIENT_REPLY_TIMEOUT: Duration = Duration::from_secs(30);
const ACK: u8 = 0x06;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Hello {
    id: String,
    version: u32,
    workspace: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Grant {
    version: u32,
    epoch: i64,
    grant: String,
    workspace: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Request {
    id: String,
    epoch: i64,
    grant: String,
    command: Command,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Response<T> {
    id: String,
    result: std::result::Result<T, String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "op", content = "args", deny_unknown_fields)]
pub enum Command {
    #[serde(rename = "status")]
    Status,
    #[serde(rename = "notebook.save")]
    Save(records::Save),
    #[serde(rename = "command.get")]
    GetReceipt { command_id: String },
    #[serde(rename = "notebook.open")]
    Open {
        notebook: String,
        selector: Selector,
    },
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Selector {
    Latest,
    Exact(i64),
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(
    tag = "kind",
    content = "value",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum Reply {
    Status(store::Status),
    Receipt(records::Receipt),
    Revision(records::Revision),
}

impl Command {
    fn name(&self) -> &'static str {
        match self {
            Self::Status => "status",
            Self::Save(_) => "notebook.save",
            Self::GetReceipt { .. } => "command.get",
            Self::Open { .. } => "notebook.open",
        }
    }

    fn execute(self, root: &Root, workspace: &str, principal: &str) -> Result<Reply> {
        match self {
            Self::Status => store::with_read(root, workspace, |_, status| {
                Ok(Reply::Status(status.clone()))
            }),
            Self::Save(save) => records::save(root, workspace, principal, save).map(Reply::Receipt),
            Self::GetReceipt { command_id } => {
                records::get(root, workspace, principal, command_id).map(Reply::Receipt)
            }
            Self::Open { notebook, selector } => {
                let exact = match selector {
                    Selector::Latest => None,
                    Selector::Exact(revision) => Some(revision),
                };
                records::open(root, workspace, notebook, exact).map(Reply::Revision)
            }
        }
    }

    fn accepts(&self, reply: &Reply) -> bool {
        matches!(
            (self, reply),
            (Self::Status, Reply::Status(_))
                | (Self::Save(_) | Self::GetReceipt { .. }, Reply::Receipt(_))
                | (Self::Open { .. }, Reply::Revision(_))
        )
    }
}

pub fn serve(path: &Path, workspace: &str, endpoint: &str) -> Result<()> {
    let owner = Sid::current()?;
    let principal = owner.principal();
    let root = Root::lock(path)?;
    let epoch = store::with_read(&root, workspace, |_, state| Ok(state.epoch))?;
    let mut pipe = Pipe::listen(endpoint, &owner)?;
    {
        let mut out = io::stdout().lock();
        write_json(
            &mut out,
            &json!({"pid": std::process::id(), "endpoint": endpoint, "version": VERSION}),
        )?;
        out.flush().map_err(|_| "OUTPUT_FAILED")?;
    }

    loop {
        if let Err(code) = pipe.accept() {
            if code != "PEER_DISCONNECTED" {
                return Err(code);
            }
            pipe.disconnect()?;
            continue;
        }
        let start = Instant::now();
        let result = connection(&mut pipe, &root, workspace, epoch, &owner, &principal);
        let _ = writeln!(
            io::stderr().lock(),
            r#"{{"event":"daemon_connection","code":"{}","elapsed_ms":{},"bytes_in":{},"bytes_out":{}}}"#,
            result.as_ref().err().unwrap_or(&"OK"),
            start.elapsed().as_millis(),
            pipe.received,
            pipe.sent,
        );
        pipe.disconnect()?;
    }
}

fn connection(
    pipe: &mut Pipe,
    root: &Root,
    workspace: &str,
    epoch: i64,
    owner: &Sid,
    principal: &str,
) -> Result<()> {
    let input_deadline = Instant::now() + INPUT_TIMEOUT;
    let hello: Hello = receive(pipe, CONTROL_LIMIT, input_deadline)?;
    let peer_pid = pipe.check_client(owner)?;
    if !valid_id(&hello.id) {
        return Err("INVALID_CORRELATION");
    }
    let refusal = match (hello.version == VERSION, hello.workspace == workspace) {
        (false, _) => Some("UNSUPPORTED_VERSION"),
        (_, false) => Some("WRONG_WORKSPACE"),
        (true, true) => None,
    };
    if let Some(code) = refusal {
        send_response::<Grant>(pipe, &hello.id, Err(code.to_owned()), CONTROL_LIMIT)?;
        return Err(code);
    }
    let grant = random_id()?;
    send_response(
        pipe,
        &hello.id,
        Ok(Grant {
            version: VERSION,
            epoch,
            grant: grant.clone(),
            workspace: workspace.to_owned(),
        }),
        CONTROL_LIMIT,
    )?;
    let request: Request = receive(pipe, FRAME_LIMIT, input_deadline)?;
    if pipe.check_client(owner)? != peer_pid {
        return Err("PEER_IDENTITY");
    }
    if request.id != hello.id {
        return Err("INVALID_CORRELATION");
    }
    if request.grant != grant || request.epoch != epoch {
        return Err("INVALID_GRANT");
    }

    let start = Instant::now();
    let operation = request.command.name();
    let reply = request.command.execute(root, workspace, principal);
    let _ = writeln!(
        io::stderr().lock(),
        r#"{{"event":"daemon_command","request_id":"{}","operation":"{operation}","code":"{}","elapsed_ms":{}}}"#,
        request.id,
        reply.as_ref().err().unwrap_or(&"OK"),
        start.elapsed().as_millis()
    );
    send_response(pipe, &request.id, reply.map_err(str::to_owned), FRAME_LIMIT)
}

pub fn client(endpoint: &str, pid: u32, workspace: &str, command: Command) -> ClientResult<Reply> {
    let owner = Sid::current()?;
    let mut pipe = Pipe::connect(endpoint, pid, &owner)?;
    let hello = Hello {
        id: random_id()?,
        version: VERSION,
        workspace: workspace.to_owned(),
    };
    let deadline = Instant::now() + INPUT_TIMEOUT;
    send(&mut pipe, &hello, CONTROL_LIMIT, deadline)?;
    let grant: Grant = receive_response(&mut pipe, &hello.id, CONTROL_LIMIT, deadline)?;
    if grant.version != VERSION
        || grant.workspace != workspace
        || grant.epoch <= 0
        || !valid_id(&grant.grant)
    {
        return Err("INVALID_GRANT".into());
    }
    let request = Request {
        id: hello.id,
        epoch: grant.epoch,
        grant: grant.grant,
        command,
    };
    send(&mut pipe, &request, FRAME_LIMIT, deadline)?;
    let reply = receive_response(
        &mut pipe,
        &request.id,
        FRAME_LIMIT,
        Instant::now() + CLIENT_REPLY_TIMEOUT,
    )?;
    if !request.command.accepts(&reply) {
        return Err("INVALID_RESPONSE".into());
    }
    Ok(reply)
}

fn valid_id(value: &str) -> bool {
    value.len() == 32
        && value
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn send_response<T: Serialize>(
    pipe: &mut Pipe,
    id: &str,
    result: std::result::Result<T, String>,
    limit: usize,
) -> Result<()> {
    let deadline = Instant::now() + OUTPUT_TIMEOUT;
    send(
        pipe,
        &Response {
            id: id.to_owned(),
            result,
        },
        limit,
        deadline,
    )?;
    // The overlapped write may complete once the bytes reach the pipe buffer.
    // Wait for the peer to read them before DisconnectNamedPipe drops the buffer.
    let mut ack = [0];
    pipe.read_exact(&mut ack, deadline)?;
    if ack != [ACK] {
        return Err("INVALID_ACK");
    }
    Ok(())
}

fn receive_response<T: DeserializeOwned>(
    pipe: &mut Pipe,
    id: &str,
    limit: usize,
    deadline: Instant,
) -> ClientResult<T> {
    let response: Response<T> = receive(pipe, limit, deadline)?;
    if response.id != id {
        return Err("INVALID_CORRELATION".into());
    }
    pipe.write_all(&[ACK], deadline)?;
    response.result.map_err(|code| {
        if !code.is_empty()
            && code.len() <= 64
            && code
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
        {
            code
        } else {
            "INVALID_RESPONSE".into()
        }
    })
}

fn send<T: Serialize>(pipe: &mut Pipe, value: &T, limit: usize, deadline: Instant) -> Result<()> {
    let bytes = serde_json::to_vec(value).map_err(|_| "ENCODE_FAILED")?;
    if bytes.is_empty() || bytes.len() > limit {
        return Err("FRAME_LIMIT");
    }
    pipe.write_all(&(bytes.len() as u32).to_le_bytes(), deadline)?;
    pipe.write_all(&bytes, deadline)
}

fn receive<T: DeserializeOwned>(pipe: &mut Pipe, limit: usize, deadline: Instant) -> Result<T> {
    let mut header = [0; 4];
    pipe.read_exact(&mut header, deadline)?;
    let length = u32::from_le_bytes(header) as usize;
    if length == 0 || length > limit {
        return Err("FRAME_LIMIT");
    }
    let mut bytes = vec![0; length];
    pipe.read_exact(&mut bytes, deadline)?;
    serde_json::from_slice(&bytes).map_err(|_| "INVALID_FRAME")
}
