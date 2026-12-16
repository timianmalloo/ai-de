use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::io::{BufRead, Read, Write};
use std::time::{Duration, Instant};
use ureq::{Agent, config::Config};

// These limits match the comparison worker's input and capture boundaries.
const INPUT_LIMIT: usize = 1024 * 1024;
const DRAFT_LIMIT: usize = 128 * 1024;
const CONTEXT_LIMIT: usize = 128 * 1024;
const CONTEXT_COUNT: usize = 16;
const STREAM_LIMIT: usize = 64 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    draft: String,
    context: Vec<Attachment>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Attachment {
    path: String,
    bytes_hex: String,
}

#[derive(Deserialize)]
struct Registry {
    models: Vec<ModelRecord>,
}

#[derive(Deserialize)]
struct ModelRecord {
    name: String,
    digest: String,
    model: Option<String>,
    #[serde(flatten)]
    remote: Remote,
}

#[derive(Deserialize)]
struct Remote {
    #[serde(default)]
    remote_model: String,
    #[serde(default)]
    remote_host: String,
}

impl Remote {
    fn is_local(&self) -> bool {
        self.remote_model.is_empty() && self.remote_host.is_empty()
    }
}

impl ModelRecord {
    fn is_local(&self) -> bool {
        valid_name(&self.name)
            && valid_digest(&self.digest)
            && self.model.as_ref().is_none_or(|model| *model == self.name)
            && self.remote.is_local()
    }
}

#[derive(Deserialize)]
struct Version {
    version: String,
}

#[derive(Deserialize)]
struct Completion {
    model: String,
    response: String,
    done: bool,
    done_reason: String,
    prompt_eval_count: Option<u64>,
    eval_count: Option<u64>,
    total_duration: Option<u64>,
    #[serde(flatten)]
    remote: Remote,
}

#[derive(Serialize)]
struct Receipt<'a> {
    model: &'a str,
    model_sha256: &'a str,
    input_sha256: String,
}

#[derive(Clone, Copy)]
enum Endpoint {
    Version,
    Tags,
    Load,
    Generate,
    Ps,
}

pub(crate) fn http_config() -> Config {
    Config::builder()
        .proxy(None)
        .max_redirects(0)
        .max_idle_connections(0)
        .timeout_connect(Some(Duration::from_secs(1)))
        .timeout_global(Some(Duration::from_secs(2)))
        .build()
}

fn fetch<T: DeserializeOwned>(
    agent: &Agent,
    endpoint: Endpoint,
    body: Option<&[u8]>,
) -> Result<T, &'static str> {
    let url = match endpoint {
        Endpoint::Version => "http://127.0.0.1:11434/api/version",
        Endpoint::Tags => "http://127.0.0.1:11434/api/tags",
        Endpoint::Load | Endpoint::Generate => "http://127.0.0.1:11434/api/generate",
        Endpoint::Ps => "http://127.0.0.1:11434/api/ps",
    };
    let generation = matches!(endpoint, Endpoint::Generate | Endpoint::Load);
    let (http_error, body_error, json_error, limit) = if generation {
        (
            "OLLAMA_GENERATE_HTTP",
            "OLLAMA_GENERATE_BODY",
            "OLLAMA_GENERATE_JSON",
            STREAM_LIMIT,
        )
    } else {
        (
            "OLLAMA_METADATA_HTTP",
            "OLLAMA_METADATA_BODY",
            "OLLAMA_METADATA_JSON",
            INPUT_LIMIT,
        )
    };
    let result = match body {
        Some(body) => agent
            .post(url)
            .header("Connection", "close")
            .header("Content-Type", "application/json")
            .config()
            .timeout_global(Some(Duration::from_secs(
                if matches!(endpoint, Endpoint::Load) {
                    90
                } else {
                    20
                },
            )))
            .build()
            .send(body),
        None => agent.get(url).header("Connection", "close").call(),
    };
    let mut response = result.map_err(|_| http_error)?;
    if response.status() != 200 {
        return Err(http_error);
    }
    let bytes = response
        .body_mut()
        .with_config()
        .limit(limit as u64)
        .read_to_vec()
        .map_err(|_| body_error)?;
    serde_json::from_slice(&bytes).map_err(|_| json_error)
}

fn valid_name(name: &str) -> bool {
    fn segment(part: &str, limit: usize, punctuation: &[u8]) -> bool {
        part.len() <= limit
            && part
                .as_bytes()
                .first()
                .is_some_and(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
            && part
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || punctuation.contains(&byte))
            && !part.eq_ignore_ascii_case("ollama.com")
            && !part
                .split(['-', '_', '.'])
                .any(|word| word.eq_ignore_ascii_case("cloud"))
    }

    // The comparison consumer caps the model value in a receipt at 128 bytes.
    if name.len() > 128 || aide_core::privacy::contains_sensitive(name.as_bytes()) {
        return false;
    }
    let (path, tag) = name
        .split_once(':')
        .map_or((name, None), |(name, tag)| (name, Some(tag)));
    let mut parts = path.rsplit('/');
    segment(parts.next().unwrap_or_default(), 80, b"._-")
        && parts
            .next()
            .is_none_or(|namespace| segment(namespace, 80, b"_-"))
        && parts.next().is_none_or(|host| segment(host, 128, b"._-"))
        && parts.next().is_none()
        && tag.is_none_or(|tag| segment(tag, 80, b"._-") && !tag.eq_ignore_ascii_case("local"))
}

fn valid_digest(digest: &str) -> bool {
    digest.len() == 64
        && digest
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn verify_model(
    agent: &Agent,
    endpoint: Endpoint,
    name: &str,
    digest: &str,
) -> Result<(), &'static str> {
    let registry: Registry = fetch(agent, endpoint, None)?;
    let mut entries = registry
        .models
        .iter()
        .filter(|entry| entry.name.eq_ignore_ascii_case(name));
    if entries
        .next()
        .is_some_and(|entry| entry.name == name && entry.digest == digest && entry.is_local())
        && entries.next().is_none()
    {
        return Ok(());
    }
    Err(match endpoint {
        Endpoint::Ps => "OLLAMA_RESIDENT_MISMATCH",
        _ => "OLLAMA_REGISTRY_MISMATCH",
    })
}

fn read_input(mut input: impl BufRead) -> Result<(String, String), &'static str> {
    let mut line = Vec::new();
    input
        .by_ref()
        .take(INPUT_LIMIT as u64 + 1)
        .read_until(b'\n', &mut line)
        .map_err(|_| "OLLAMA_INPUT")?;
    if line.len() > INPUT_LIMIT {
        return Err("OLLAMA_INPUT_LIMIT");
    }
    if !line.ends_with(b"\n")
        || line.ends_with(b"\r\n")
        || !input.fill_buf().map_err(|_| "OLLAMA_INPUT")?.is_empty()
    {
        return Err("OLLAMA_INPUT");
    }
    let payload: Input = serde_json::from_slice(&line).map_err(|_| "OLLAMA_INPUT")?;
    if payload.draft.len() > DRAFT_LIMIT || payload.context.len() > CONTEXT_COUNT {
        return Err("OLLAMA_INPUT_LIMIT");
    }
    if aide_core::privacy::contains_sensitive(payload.draft.as_bytes()) {
        return Err("OLLAMA_SENSITIVE");
    }
    let input_sha256 = format!("{:x}", Sha256::digest(&line));
    if payload.context.is_empty() {
        if payload.draft.is_empty() {
            return Err("OLLAMA_INPUT");
        }
        return Ok((payload.draft, input_sha256));
    }

    let mut context = Vec::with_capacity(payload.context.len());
    let mut remaining = CONTEXT_LIMIT;
    for file in payload.context {
        if file.path.is_empty() || !file.bytes_hex.len().is_multiple_of(2) {
            return Err("OLLAMA_INPUT");
        }
        remaining = remaining
            .checked_sub(file.bytes_hex.len() / 2)
            .ok_or("OLLAMA_INPUT_LIMIT")?;
        let bytes = (0..file.bytes_hex.len())
            .step_by(2)
            .map(|index| {
                let pair = file.bytes_hex.get(index..index + 2).ok_or("OLLAMA_INPUT")?;
                // from_str_radix also accepts a leading '+', which is not a hex byte.
                if !pair.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                    return Err("OLLAMA_INPUT");
                }
                u8::from_str_radix(pair, 16).map_err(|_| "OLLAMA_INPUT")
            })
            .collect::<Result<Vec<_>, _>>()?;
        if aide_core::privacy::contains_sensitive(&bytes)
            || aide_core::privacy::contains_sensitive(file.path.as_bytes())
        {
            return Err("OLLAMA_SENSITIVE");
        }
        let entry = match String::from_utf8(bytes) {
            Ok(text) => json!({"path": file.path, "text": text}),
            Err(_) => json!({"path": file.path, "bytes_hex": file.bytes_hex}),
        };
        context.push(entry);
    }
    let document =
        serde_json::to_string_pretty(&json!({"draft": payload.draft, "context": context}))
            .map_err(|_| "OLLAMA_INPUT")?;
    Ok((
        format!("Draft and attached context (JSON):\n{document}"),
        input_sha256,
    ))
}

fn list(out: &mut impl Write, agent: &Agent) -> Result<(), &'static str> {
    let version: Version = fetch(agent, Endpoint::Version, None)?;
    if version.version.is_empty()
        || version.version.len() > 128
        || version.version.chars().any(char::is_control)
        || aide_core::privacy::contains_sensitive(version.version.as_bytes())
    {
        return Err("OLLAMA_VERSION");
    }
    let registry: Registry = fetch(agent, Endpoint::Tags, None)?;
    let models: Vec<Value> = registry
        .models
        .into_iter()
        .filter(ModelRecord::is_local)
        .map(|entry| json!({"name": entry.name, "digest": entry.digest}))
        .collect();
    writeln!(
        out,
        "{}",
        json!({"models": models, "version": version.version})
    )
    .map_err(|_| "OLLAMA_OUTPUT")
}

fn selector(name: &str, digest: &str) -> Result<String, &'static str> {
    if !valid_name(name) {
        return Err("OLLAMA_NAME");
    }
    if !valid_digest(digest) {
        return Err("OLLAMA_DIGEST");
    }
    // Never let a remote-backed alias forward the input to a cloud provider.
    Ok(if name.contains(':') {
        format!("{name}:local")
    } else {
        format!("{name}:latest:local")
    })
}

fn warm(name: &str, digest: &str, out: &mut impl Write, agent: &Agent) -> Result<(), &'static str> {
    let started = Instant::now();
    let requested_model = selector(name, digest)?;
    let request = serde_json::to_vec(&json!({
        "model": requested_model, "stream": false, "keep_alive": "5m",
        "options": {"num_ctx": 8192}
    }))
    .map_err(|_| "OLLAMA_REQUEST")?;
    verify_model(agent, Endpoint::Tags, name, digest)?;
    let result: Completion = fetch(agent, Endpoint::Load, Some(&request))?;
    if result.model != requested_model
        || !result.done
        || result.done_reason != "load"
        || !result.remote.is_local()
        || !result.response.is_empty()
    {
        return Err("OLLAMA_LOAD_INVALID");
    }
    verify_model(agent, Endpoint::Ps, name, digest)?;
    verify_model(agent, Endpoint::Tags, name, digest)?;
    writeln!(
        out,
        "{name} loaded locally in {} ms. No draft was sent.",
        started.elapsed().as_millis()
    )
    .map_err(|_| "OLLAMA_OUTPUT")
}

fn run(
    name: &str,
    digest: &str,
    input: impl BufRead,
    out: &mut impl Write,
    diagnostics: &mut impl Write,
    agent: &Agent,
) -> Result<(), &'static str> {
    let started = Instant::now();
    let requested_model = selector(name, digest)?;
    let (prompt, input_sha256) = read_input(input)?;
    let request = serde_json::to_vec(&json!({
        "model": requested_model, "prompt": prompt,
        "stream": false, "raw": true, "truncate": false, "shift": false, "keep_alive": "30s",
        "options": {"temperature": 0, "seed": 0, "num_predict": 512, "num_ctx": 8192}
    }))
    .map_err(|_| "OLLAMA_REQUEST")?;
    verify_model(agent, Endpoint::Tags, name, digest)?;
    let completion: Completion = fetch(agent, Endpoint::Generate, Some(&request))?;
    if !completion.done
        || !matches!(completion.done_reason.as_str(), "stop" | "length")
        || !completion.remote.is_local()
    {
        return Err("OLLAMA_GENERATE_INVALID");
    }
    if completion.model != requested_model {
        return Err("OLLAMA_MODEL_MISMATCH");
    }
    verify_model(agent, Endpoint::Ps, name, digest)?;
    verify_model(agent, Endpoint::Tags, name, digest)?;

    // The comparison worker retains stderr separately. JSON escaping keeps model text on one line.
    let evidence = format!(
        "AIDE_OLLAMA_OUTPUT {}\nAIDE_OLLAMA_METRICS {}\n",
        json!({"response": aide_core::privacy::safe_text(&completion.response)}),
        json!({"prompt_eval_count": completion.prompt_eval_count, "eval_count": completion.eval_count,
            "total_duration_ns": completion.total_duration, "elapsed_ms": started.elapsed().as_millis()})
    );
    if evidence.len() > STREAM_LIMIT {
        return Err("OLLAMA_OUTPUT_LIMIT");
    }
    diagnostics
        .write_all(evidence.as_bytes())
        .and_then(|()| diagnostics.flush())
        .map_err(|_| "OLLAMA_OUTPUT")?;
    let receipt = serde_json::to_string(&Receipt {
        model: name,
        model_sha256: digest,
        input_sha256,
    })
    .map_err(|_| "OLLAMA_OUTPUT")?;
    writeln!(out, "AIDE_COMPARE_RECEIPT {receipt}").map_err(|_| "OLLAMA_OUTPUT")
}

pub(crate) fn execute(
    args: &[&str],
    input: impl BufRead,
    out: &mut impl Write,
    diagnostics: &mut impl Write,
    agent: &Agent,
) -> Result<(), &'static str> {
    match args {
        ["list"] => list(out, agent)?,
        ["warm", name, digest] => warm(name, digest, out, agent)?,
        ["run", name, digest] => run(name, digest, input, out, diagnostics, agent)?,
        _ => {
            return Err(
                "OLLAMA_USAGE: aide-ollama list | aide-ollama warm NAME DIGEST | aide-ollama run NAME DIGEST",
            );
        }
    }
    out.flush().map_err(|_| "OLLAMA_OUTPUT")
}

#[cfg_attr(test, allow(dead_code))]
fn main() -> std::process::ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let args: Vec<&str> = args
        .iter()
        .map(|arg| arg.to_str().unwrap_or_default())
        .collect();
    let agent: Agent = http_config().into();
    let mut diagnostics = std::io::stderr().lock();
    match execute(
        &args,
        std::io::stdin().lock(),
        &mut std::io::stdout().lock(),
        &mut diagnostics,
        &agent,
    ) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(diagnostics, "{error}");
            std::process::ExitCode::FAILURE
        }
    }
}
