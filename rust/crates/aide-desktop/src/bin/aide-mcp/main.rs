mod store;
mod strict_json;
mod tools;
use serde_json::{Value, json};
use std::io::{self, BufRead, Write};
const MAX_FRAME: usize = 65536;
fn error(id: Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
}
fn text(s: &str) -> Value {
    json!({"content":[{"type":"text","text":s}]})
}
fn handle(line: &[u8], ctx: &mut store::Context) -> Option<String> {
    let r: Value = match strict_json::parse(line) {
        Ok(r) => r,
        Err(_) => {
            return Some(
                error(Value::Null, -32700, "malformed JSON or duplicate member").to_string(),
            );
        }
    };
    let id = r.get("id").cloned().unwrap_or(Value::Null);
    if !r.is_object()
        || r["jsonrpc"] != "2.0"
        || !r["method"].is_string()
        || !(id.is_null() || id.is_string() || id.as_i64().is_some())
    {
        return Some(error(Value::Null, -32600, "invalid request").to_string());
    }
    if r.get("id").is_none() {
        return None;
    }
    let result = match r["method"].as_str().unwrap() {
        "initialize" => {
            json!({"protocolVersion":"2024-11-05","capabilities":{"tools":{}},"serverInfo":{"name":"aide","version":"0.1.0"}})
        }
        "tools/list" => json!({"tools":tools::schemas()}),
        "tools/call" => return Some(ctx.call(&r)),
        _ => return Some(error(id, -32601, "method not found").to_string()),
    };
    Some(json!({"jsonrpc":"2.0","id":id,"result":result}).to_string())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("aide-mcp: {e}");
        std::process::exit(2);
    }
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help") {
        println!(
            "aide-mcp: bounded NDJSON JSON-RPC MCP 2024-11-05\nDiscovery: aide-mcp\nInitialize NEW isolated directory: aide-mcp --init-local DIR --session ID\nServe: aide-mcp --local DIR --session ID --generation 1 [--allow-write]\nLauncher arguments are the local authority. Protect the directory with OS permissions.\nNever use a workspace or legacy data directory. No environment/client identity is trusted.\nReads and writes are isolated local data, not legacy watcher registration or scoring.\n65536-byte input frames; 2 MiB replies; 10000 stored requests/events; limit 1..200.\nWithout --allow-write: read-only SQLite, fresh reads, no receipts or writer ID reservations.\nRead-only opens require rollback journal format; WAL stores are refused.\nWith --allow-write: all tool request IDs are durable; identical calls replay, changed calls refuse.\nUse fresh writer IDs for fresh reads. No network or file reads from requests."
        );
        return Ok(());
    }
    let mut ctx = store::Context::open(&args)?;
    if args.iter().any(|a| a == "--init-local") {
        return Ok(());
    }
    let mut input = io::stdin().lock();
    let mut out = io::stdout().lock();
    loop {
        let mut frame = Vec::new();
        let mut oversized = false;
        let mut input_bytes = 0usize;
        loop {
            let buf = input.fill_buf()?;
            if buf.is_empty() {
                break;
            }
            let n = buf
                .iter()
                .position(|b| *b == b'\n')
                .map(|i| i + 1)
                .unwrap_or(buf.len());
            input_bytes = input_bytes.saturating_add(n);
            if frame.len() + n <= MAX_FRAME {
                frame.extend_from_slice(&buf[..n]);
            } else {
                oversized = true;
            }
            let end = buf[n - 1] == b'\n';
            input.consume(n);
            if end {
                break;
            }
        }
        if frame.is_empty() && !oversized {
            break;
        }
        let started = std::time::Instant::now();
        let reply = if oversized {
            Some(error(Value::Null, -32600, "input frame exceeds 65536 bytes").to_string())
        } else if frame.iter().all(u8::is_ascii_whitespace) {
            None
        } else {
            handle(&frame, &mut ctx)
        };
        let output_bytes = reply.as_ref().map(|s| s.len() + 1).unwrap_or(0);
        if let Some(reply) = reply {
            writeln!(out, "{reply}")?;
            out.flush()?;
        }
        eprintln!(
            "{}",
            json!({"event":"mcp.request","duration_us":started.elapsed().as_micros(),"input_bytes":input_bytes,"output_bytes":output_bytes,"oversized":oversized,"network_calls":0})
        );
    }
    Ok(())
}
