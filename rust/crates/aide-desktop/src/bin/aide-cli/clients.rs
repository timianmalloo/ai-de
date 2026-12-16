//! Read-only routes to the installed MCP and daemon clients.
#[path = "clients/daemon.rs"]
mod daemon;
#[path = "clients/mcp.rs"]
mod mcp;
#[path = "clients/process.rs"]
pub(super) mod process;
#[path = "../aide-mcp/strict_json.rs"]
mod strict_json;

use serde_json::{Value, json};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

type Result<T> = std::result::Result<T, &'static str>;

const MCP_HELP: &str = "mcp tools | attach DIR SESSION GENERATION | whoami | board | detach | help";
const DAEMON_HELP: &str = "daemon attach ENDPOINT SERVER_PID WORKSPACE | status | notebook NOTEBOOK latest|REVISION | receipt COMMAND_ID | detach | help";
const MAX_COMMAND: usize = 8192;

pub struct Clients {
    directory: Option<PathBuf>,
    root: Option<PathBuf>,
    mcp: Option<mcp::Binding>,
    daemon: Option<daemon::Binding>,
}

impl Clients {
    pub fn new(root: &Path) -> Self {
        Self {
            directory: std::env::current_exe()
                .ok()
                .and_then(|path| path.parent().map(Path::to_path_buf)),
            root: std::path::absolute(root).ok(),
            mcp: None,
            daemon: None,
        }
    }

    #[cfg(test)]
    pub fn for_test(root: &Path, directory: &Path) -> Self {
        let mut clients = Self::new(root);
        clients.directory = Some(directory.to_owned());
        clients
    }

    pub fn handle(&mut self, verb: &str, args: &str, out: &mut dyn Write) -> io::Result<()> {
        let started = Instant::now();
        let (service, action, result) = self.dispatch(verb, args);
        let (line, code) = match result {
            Ok(Render::Text(text)) => (text.to_owned(), "OK"),
            Ok(Render::Json(value)) => (terminal_json(&value), "OK"),
            Err(code) => (code.to_owned(), code),
        };
        let written = writeln!(out, "{line}");
        let _ = writeln!(
            io::stderr().lock(),
            "{}",
            json!({
                "event": "tool_client.request",
                "service": service,
                "operation": action,
                "code": if written.is_ok() { code } else { "OUTPUT_FAILED" },
                "elapsed_ms": started.elapsed().as_millis(),
                "output_bytes": written.is_ok().then_some(line.len() + 1),
            })
        );
        written
    }

    fn dispatch(&mut self, verb: &str, args: &str) -> (&'static str, &'static str, Result<Render>) {
        let service = match verb {
            "mcp" => "mcp",
            "daemon" => "daemon",
            _ => return ("unknown", "invalid", Err("UNKNOWN_SERVICE")),
        };
        let argv = match parse(args) {
            Ok(argv) => argv,
            Err(code) => return (service, "invalid", Err(code)),
        };
        let words: Vec<_> = argv.iter().map(String::as_str).collect();
        let action = match (service, words.first().copied()) {
            (_, None | Some("help")) => "help",
            (_, Some("attach")) => "attach",
            (_, Some("detach")) => "detach",
            ("mcp", Some("tools")) => "tools",
            ("mcp", Some("whoami")) => "whoami",
            ("mcp", Some("board")) => "board",
            ("daemon", Some("status")) => "status",
            ("daemon", Some("notebook")) => "notebook",
            ("daemon", Some("receipt")) => "receipt",
            _ => "denied",
        };
        let result = match service {
            "mcp" => self.mcp(&words),
            _ => self.daemon(&words),
        };
        (service, action, result)
    }

    fn mcp(&mut self, words: &[&str]) -> Result<Render> {
        let result = match words {
            [] | ["help"] => return Ok(Render::Text(MCP_HELP)),
            ["detach"] => {
                self.mcp = None;
                return Ok(Render::Text("mcp detached"));
            }
            ["tools"] => mcp::tools(self.directory.as_deref()),
            ["attach", dir, session, generation] => {
                let generation = positive(generation).ok_or("INVALID_ARGUMENTS")?;
                self.mcp = None;
                let binding = mcp::Binding::new(self.root.as_deref(), dir, session, generation)?;
                let value = binding.whoami(self.directory.as_deref())?;
                self.mcp = Some(binding);
                Ok(value)
            }
            [command @ ("whoami" | "board")] => {
                let binding = self.mcp.as_ref().ok_or("NOT_ATTACHED")?;
                let directory = self.directory.as_deref();
                if *command == "whoami" {
                    binding.whoami(directory)
                } else {
                    binding.board(directory)
                }
            }
            [
                "help" | "detach" | "tools" | "attach" | "whoami" | "board",
                ..,
            ] => {
                return Err("INVALID_ARGUMENTS");
            }
            _ => return Err("READ_ONLY"),
        };
        if matches!(
            result,
            Err("STALE_GENERATION" | "WRONG_SESSION" | "UNSAFE_STORE")
        ) {
            self.mcp = None;
        }
        result.map(Render::Json)
    }

    fn daemon(&mut self, words: &[&str]) -> Result<Render> {
        use daemon::Query;

        let query = match words {
            [] | ["help"] => return Ok(Render::Text(DAEMON_HELP)),
            ["detach"] => {
                self.daemon = None;
                return Ok(Render::Text("daemon detached"));
            }
            ["attach", endpoint, pid, workspace] => {
                let pid = pid
                    .parse::<u32>()
                    .ok()
                    .filter(|pid| *pid > 0)
                    .ok_or("INVALID_ARGUMENTS")?;
                self.daemon = None;
                let binding = daemon::Binding::new(endpoint, pid, workspace)?;
                let value = binding.read(self.directory.as_deref(), Query::Status)?;
                self.daemon = Some(binding);
                return Ok(Render::Json(value));
            }
            ["status"] => Query::Status,
            ["notebook", notebook, "latest"] => Query::Notebook(notebook, None),
            ["notebook", notebook, revision] => Query::Notebook(
                notebook,
                Some(positive(revision).ok_or("INVALID_REVISION")?),
            ),
            ["receipt", id] => Query::Receipt(id),
            [
                "help" | "detach" | "attach" | "status" | "notebook" | "receipt",
                ..,
            ] => {
                return Err("INVALID_ARGUMENTS");
            }
            _ => return Err("READ_ONLY"),
        };
        let binding = self.daemon.as_ref().ok_or("NOT_ATTACHED")?;
        let result = binding.read(self.directory.as_deref(), query);
        if matches!(
            result,
            Err("STALE_DAEMON" | "PEER_IDENTITY" | "WRONG_WORKSPACE" | "INVALID_GRANT")
        ) {
            self.daemon = None;
        }
        result.map(Render::Json)
    }
}

enum Render {
    Text(&'static str),
    Json(Value),
}

fn parse(args: &str) -> Result<Vec<String>> {
    if args.len() > MAX_COMMAND || args.chars().any(|c| c.is_control() && c != '\t') {
        return Err("INVALID_ARGUMENTS");
    }
    if args.trim().is_empty() {
        return Ok(Vec::new());
    }
    crate::command_line::parse(args).map_err(|_| "INVALID_ARGUMENTS")
}

fn positive(text: &str) -> Option<i64> {
    text.parse().ok().filter(|number| *number > 0)
}

fn terminal_json(value: &Value) -> String {
    use std::fmt::Write as _;

    // The JSON round trip keeps content exact while excluding terminal and bidi controls.
    let json = value.to_string();
    let mut line = String::with_capacity(json.len());
    for ch in json.chars() {
        if ch.is_control()
            || matches!(ch, '\u{061c}' | '\u{200e}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        {
            let _ = write!(line, "\\u{:04x}", u32::from(ch));
        } else {
            line.push(ch);
        }
    }
    line
}
