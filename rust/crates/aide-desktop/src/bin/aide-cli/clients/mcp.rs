use super::{Result, process, strict_json};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

const HELLO_LIMIT: usize = 4096;
const REPLY_LIMIT: usize = 2 * 1024 * 1024 + 1;
const TIMEOUT: Duration = Duration::from_secs(8);
const PROTOCOL_VERSION: &str = "2024-11-05";
const WHOAMI: &str = "aide_whoami";
const BOARD: &str = "aide_board_read";
const BOARD_LIMIT: usize = 50;

pub struct Binding {
    directory: PathBuf,
    session: String,
    generation: i64,
}

impl Binding {
    pub fn new(
        root: Option<&Path>,
        directory: &str,
        session: &str,
        generation: i64,
    ) -> Result<Self> {
        if session.trim().is_empty()
            || session.len() > 128
            || session == "--help"
            || directory.is_empty()
        {
            return Err("INVALID_ARGUMENTS");
        }
        let root = root.ok_or("UNSAFE_STORE")?;
        let dir = Path::new(directory);
        let directory = if dir.is_absolute() {
            dir.to_owned()
        } else if dir
            .components()
            .all(|part| matches!(part, Component::Normal(_) | Component::CurDir))
        {
            root.join(dir)
        } else {
            return Err("UNSAFE_STORE");
        };
        let directory: PathBuf = directory.components().collect();
        // The selected workspace and its ancestors are not isolated MCP stores.
        if root
            .ancestors()
            .any(|ancestor| same_directory(ancestor, &directory))
        {
            return Err("UNSAFE_STORE");
        }
        Ok(Self {
            directory,
            session: session.to_owned(),
            generation,
        })
    }

    pub fn whoami(&self, tools: Option<&Path>) -> Result<Value> {
        let value = strict_json::parse(self.call(tools, WHOAMI, json!({}))?.as_bytes())
            .map_err(|_| "INVALID_RESPONSE")?;
        if value["session_id"] != self.session.as_str() {
            return Err("WRONG_SESSION");
        }
        if value["generation"] != self.generation {
            return Err("STALE_GENERATION");
        }
        if value["registered"] != true
            || value["identified_by"] != "LocalLauncher"
            || value["trust"] != "LocalOnly"
            || value["repository"] != "isolated-local"
        {
            return Err("INVALID_RESPONSE");
        }
        Ok(value)
    }

    pub fn board(&self, tools: Option<&Path>) -> Result<Value> {
        let text = self.call(tools, BOARD, json!({"limit":BOARD_LIMIT}))?;
        if text
            == "The board for this repository has no messages yet. You can be the first — aide_board_post."
        {
            return Ok(json!({"repository":"isolated-local","showing":0,"total":0,"messages":[]}));
        }
        let board = strict_json::parse(text.as_bytes()).map_err(|_| "INVALID_RESPONSE")?;
        let rows = board["messages"].as_array().ok_or("INVALID_RESPONSE")?;
        if board["repository"] != "isolated-local"
            || rows.is_empty()
            || rows.len() > BOARD_LIMIT
            || board["showing"].as_u64() != Some(rows.len() as u64)
            || board["total"]
                .as_u64()
                .is_none_or(|total| total < rows.len() as u64)
        {
            return Err("INVALID_RESPONSE");
        }
        Ok(board)
    }

    fn call(&self, tools: Option<&Path>, name: &str, arguments: Value) -> Result<String> {
        aide_desktop::scan_scope::require_public_directory(&self.directory)
            .map_err(|_| "UNSAFE_STORE")?;
        let _store = process::PinnedFile::open(&self.directory.join("local-mcp.sqlite"), false)
            .map_err(|_| "UNSAFE_STORE")?;
        let path = self.directory.to_str().ok_or("UNSAFE_STORE")?;
        let generation = self.generation.to_string();
        let args = [
            "--local",
            path,
            "--session",
            &self.session,
            "--generation",
            &generation,
        ];
        let value = request(
            tools,
            &args,
            "tools/call",
            json!({"name":name, "arguments":arguments}),
        )?;
        let content = value["content"].as_array().ok_or("INVALID_RESPONSE")?;
        let [item] = content.as_slice() else {
            return Err("INVALID_RESPONSE");
        };
        if item["type"] != "text" {
            return Err("INVALID_RESPONSE");
        }
        let text = item["text"].as_str().ok_or("INVALID_RESPONSE")?;
        match text {
            "denied: launcher session does not match local authority" => Err("WRONG_SESSION"),
            "stale: launcher generation does not match local authority" => Err("STALE_GENERATION"),
            "output bound exceeded; narrow limit" => Err("OUTPUT_LIMIT"),
            "store unavailable: transaction refused; retry same request ID" => {
                Err("MCP_STORE_UNAVAILABLE")
            }
            _ if text.starts_with("refused: denied:") => Err("READ_ONLY"),
            _ if text.starts_with("refused:") => Err("MCP_REFUSED"),
            _ => Ok(text.to_owned()),
        }
    }
}

fn same_directory(left: &Path, right: &Path) -> bool {
    if cfg!(windows) {
        // Drive spelling from current_exe or the workspace selector may be verbatim.
        left.to_string_lossy()
            .trim_start_matches(r"\\?\")
            .eq_ignore_ascii_case(right.to_string_lossy().trim_start_matches(r"\\?\"))
    } else {
        left == right
    }
}

pub fn tools(directory: Option<&Path>) -> Result<Value> {
    let result = request(directory, &[], "tools/list", json!({}))?;
    let advertised = result["tools"].as_array().ok_or("INVALID_RESPONSE")?;
    let mut read_only = Vec::with_capacity(2);
    for name in [WHOAMI, BOARD] {
        let mut matches = advertised.iter().filter(|tool| tool["name"] == name);
        let descriptor = matches.next().ok_or("INVALID_RESPONSE")?;
        if descriptor["inputSchema"]["type"] != "object" || matches.next().is_some() {
            return Err("INVALID_RESPONSE");
        }
        read_only.push(descriptor);
    }
    Ok(json!({"tools":read_only}))
}

fn request(directory: Option<&Path>, argv: &[&str], method: &str, params: Value) -> Result<Value> {
    let initialize = json!({
        "jsonrpc":"2.0","id":1,"method":"initialize","params":{
            "protocolVersion":PROTOCOL_VERSION,"capabilities":{},
            "clientInfo":{"name":"aide-cli","version":env!("CARGO_PKG_VERSION")}
        }
    });
    let initialized = json!({"jsonrpc":"2.0","method":"notifications/initialized"});
    let query = json!({"jsonrpc":"2.0","id":2,"method":method,"params":params});
    let output = process::run(
        directory,
        process::Tool::Mcp,
        argv,
        TIMEOUT,
        move |stdin, stdout| {
            let mut stdin = stdin.ok_or("TOOL_IO")?;
            let mut stdout = BufReader::new(stdout);
            writeln!(stdin, "{initialize}").map_err(|_| "MCP_UNAVAILABLE")?;
            let mut hello = Vec::new();
            (&mut stdout)
                .take(HELLO_LIMIT as u64 + 1)
                .read_until(b'\n', &mut hello)
                .map_err(|_| "TOOL_IO")?;
            if hello.is_empty() {
                return Err("MCP_UNAVAILABLE");
            }
            if hello.len() > HELLO_LIMIT {
                return Err("OUTPUT_LIMIT");
            }
            accept_hello(&hello)?;
            writeln!(stdin, "{initialized}\n{query}").map_err(|_| "TOOL_IO")?;
            drop(stdin);
            process::bounded(stdout, REPLY_LIMIT)
        },
    )?;
    if !output.status.success() {
        // The MCP CLI's startup stderr may contain paths and store diagnostics.
        return Err("MCP_UNAVAILABLE");
    }
    rpc_result(&output.stdout, 2)
}

fn accept_hello(bytes: &[u8]) -> Result<()> {
    let hello = rpc_result(bytes, 1)?;
    if hello["protocolVersion"] != PROTOCOL_VERSION
        || hello["serverInfo"]["name"] != "aide"
        || !hello["capabilities"]["tools"].is_object()
    {
        return Err("INVALID_RESPONSE");
    }
    Ok(())
}

fn rpc_result(line: &[u8], id: i64) -> Result<Value> {
    let line = line.strip_suffix(b"\n").ok_or("INVALID_RESPONSE")?;
    if line.contains(&b'\n') {
        return Err("INVALID_RESPONSE");
    }
    let mut frame = strict_json::parse(line).map_err(|_| "INVALID_RESPONSE")?;
    if frame["jsonrpc"] != "2.0" || frame["id"] != id {
        return Err("INVALID_RESPONSE");
    }
    if frame.get("error").is_some() {
        return Err("MCP_REFUSED");
    }
    let result = frame["result"].take();
    result
        .is_object()
        .then_some(result)
        .ok_or("INVALID_RESPONSE")
}
