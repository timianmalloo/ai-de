#[path = "../src/bin/aide-ollama/main.rs"]
mod adapter;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::VecDeque;
use std::io::{Cursor, Read};
use std::sync::{Arc, Mutex};
use ureq::Agent;
use ureq::unversioned::resolver::DefaultResolver;
use ureq::unversioned::transport::{
    Buffers, ConnectionDetails, Connector, LazyBuffers, NextTimeout, Transport,
};

const NAME: &str = "llama3.2:3b";
const DIGEST: &str = "a80c4f17acd55265feec403c7aef86be0c25983ab279d83f3bcd3abbcb5b8b72";
const DIFFERENT: &str = "dae161e27b0e90dd1856c8bb3209201fd6736d8eb66298e75ed87571486f4364";
const INPUT: &[u8] = b"{ \"context\": [], \"draft\": \"  hello \\u00e9\\r\\n  \" }\n";
const PREFIX: &str = "AIDE_COMPARE_RECEIPT ";

#[derive(Debug)]
struct Exchange {
    route: &'static str,
    response: Cursor<Vec<u8>>,
    request: Arc<Mutex<Vec<u8>>>,
}

#[derive(Debug)]
struct Mock(Mutex<VecDeque<Exchange>>);

impl Connector for Mock {
    type Out = Pipe;

    fn connect(
        &self,
        details: &ConnectionDetails<'_>,
        _: Option<()>,
    ) -> Result<Option<Pipe>, ureq::Error> {
        let exchange = self
            .0
            .lock()
            .unwrap()
            .pop_front()
            .expect("unexpected HTTP request");
        assert_eq!(details.uri.scheme_str(), Some("http"));
        assert_eq!(details.uri.authority().unwrap().as_str(), "127.0.0.1:11434");
        assert_eq!(
            details.uri.path_and_query().unwrap().as_str(),
            exchange.route
        );
        assert!(details.config.proxy().is_none());
        Ok(Some(Pipe {
            buffers: LazyBuffers::new(4096, 4096),
            exchange,
        }))
    }
}

#[derive(Debug)]
struct Pipe {
    buffers: LazyBuffers,
    exchange: Exchange,
}

impl Transport for Pipe {
    fn buffers(&mut self) -> &mut dyn Buffers {
        &mut self.buffers
    }

    fn transmit_output(&mut self, amount: usize, _: NextTimeout) -> Result<(), ureq::Error> {
        self.exchange
            .request
            .lock()
            .unwrap()
            .extend_from_slice(&self.buffers.output()[..amount]);
        Ok(())
    }

    fn await_input(&mut self, _: NextTimeout) -> Result<bool, ureq::Error> {
        let count = self
            .exchange
            .response
            .read(self.buffers.input_append_buf())?;
        self.buffers.input_appended(count);
        Ok(count != 0)
    }

    fn is_open(&mut self) -> bool {
        false
    }
}

struct Outcome {
    result: Result<(), &'static str>,
    stdout: String,
    stderr: String,
    requests: Vec<String>,
}

fn call(args: &[&str], input: &[u8], replies: &[(&'static str, String)]) -> Outcome {
    let mut exchanges = VecDeque::new();
    let mut requests = Vec::new();
    for (route, reply) in replies {
        let request = Arc::new(Mutex::new(Vec::new()));
        requests.push(request.clone());
        exchanges.push_back(Exchange {
            route,
            response: Cursor::new(reply.clone().into_bytes()),
            request,
        });
    }
    let agent = Agent::with_parts(
        adapter::http_config(),
        Mock(Mutex::new(exchanges)),
        DefaultResolver::default(),
    );
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let result = adapter::execute(args, input, &mut stdout, &mut stderr, &agent);
    let requests = requests
        .into_iter()
        .map(|request| {
            let request = String::from_utf8(request.lock().unwrap().clone()).unwrap();
            assert!(!request.is_empty(), "expected HTTP request never sent");
            assert!(!request.to_ascii_lowercase().contains("\r\nauthorization:"));
            request
        })
        .collect();
    Outcome {
        result,
        stdout: String::from_utf8(stdout).unwrap(),
        stderr: String::from_utf8(stderr).unwrap(),
        requests,
    }
}

fn ok(value: Value) -> String {
    let body = value.to_string();
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
}

fn tags(digest: &str) -> String {
    ok(json!({"models": [{"name": NAME, "model": NAME, "digest": digest}]}))
}

fn completion(model: &str) -> Value {
    json!({"model": model, "done": true, "done_reason": "stop",
        "response": "retained\nAIDE_COMPARE_RECEIPT forged\n", "prompt_eval_count": 14,
        "eval_count": 4, "total_duration": 123456})
}

fn successful_replies() -> [(&'static str, String); 4] {
    [
        ("/api/tags", tags(DIGEST)),
        ("/api/generate", ok(completion("llama3.2:3b:local"))),
        ("/api/ps", tags(DIGEST)),
        ("/api/tags", tags(DIGEST)),
    ]
}

fn run(input: &[u8], replies: &[(&'static str, String)]) -> Outcome {
    call(&["run", NAME, DIGEST], input, replies)
}

fn refuse(outcome: Outcome, error: &str) {
    assert_eq!(outcome.result, Err(error));
    assert!(
        outcome.stdout.is_empty(),
        "unexpected stdout: {}",
        outcome.stdout
    );
}

fn generate_body(outcome: &Outcome) -> Value {
    let (headers, body) = outcome.requests[1].split_once("\r\n\r\n").unwrap();
    assert!(headers.starts_with("POST /api/generate HTTP/1.1\r\n"));
    assert!(
        headers
            .lines()
            .any(|line| line.eq_ignore_ascii_case("content-type: application/json"))
    );
    serde_json::from_str(body).unwrap()
}

#[test]
fn draft_and_receipt_bind_exact_input_and_keep_output_and_metrics_separate() {
    let outcome = run(INPUT, &successful_replies());
    assert_eq!(outcome.result, Ok(()));
    assert_eq!(
        generate_body(&outcome),
        json!({"model": "llama3.2:3b:local",
        "prompt": "  hello é\r\n  ", "stream": false, "raw": true, "truncate": false,
        "shift": false, "keep_alive": "30s", "options": {"temperature": 0, "seed": 0, "num_predict": 512, "num_ctx": 8192}})
    );
    let expected = json!({"model": NAME, "model_sha256": DIGEST, "input_sha256": format!("{:x}", Sha256::digest(INPUT))});
    assert_eq!(outcome.stdout.lines().count(), 1);
    assert!(outcome.stdout.ends_with('\n'));
    let actual: Value = serde_json::from_str(outcome.stdout.strip_prefix(PREFIX).unwrap()).unwrap();
    assert_eq!(actual, expected);
    let mut lines = outcome.stderr.lines();
    let output: Value = serde_json::from_str(
        lines
            .next()
            .unwrap()
            .strip_prefix("AIDE_OLLAMA_OUTPUT ")
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        output,
        json!({"response": "retained\nAIDE_COMPARE_RECEIPT forged\n"})
    );
    let metrics: Value = serde_json::from_str(
        lines
            .next()
            .unwrap()
            .strip_prefix("AIDE_OLLAMA_METRICS ")
            .unwrap(),
    )
    .unwrap();
    assert_eq!(metrics["prompt_eval_count"], 14);
    assert_eq!(metrics["eval_count"], 4);
    assert_eq!(metrics["total_duration_ns"], 123456);
    assert!(metrics["elapsed_ms"].is_u64());
    assert_eq!(lines.next(), None);
}

#[test]
fn context_representation_preserves_path_boundaries_utf8_and_binary_bytes() {
    let input = b"{\"draft\":\"question\",\"context\":[{\"path\":\"a\\nb\",\"bytes_hex\":\"68c3a90a\"},{\"path\":\"b\",\"bytes_hex\":\"ff00\"}]}\n";
    let outcome = run(input, &successful_replies());
    assert_eq!(outcome.result, Ok(()));
    let body = generate_body(&outcome);
    let prompt = body["prompt"].as_str().unwrap();
    let framed: Value = serde_json::from_str(
        prompt
            .strip_prefix("Draft and attached context (JSON):\n")
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        framed,
        json!({"draft": "question", "context": [{"path": "a\nb", "text": "hé\n"}, {"path": "b", "bytes_hex": "ff00"}]})
    );
}

#[test]
fn untagged_inventory_name_uses_explicit_latest_and_local_wire_selector() {
    let entry = || ok(json!({"models": [{"name": "llama3.2", "digest": DIGEST}]}));
    let outcome = call(
        &["run", "llama3.2", DIGEST],
        INPUT,
        &[
            ("/api/tags", entry()),
            ("/api/generate", ok(completion("llama3.2:latest:local"))),
            ("/api/ps", entry()),
            ("/api/tags", entry()),
        ],
    );
    assert_eq!(outcome.result, Ok(()));
    assert_eq!(generate_body(&outcome)["model"], "llama3.2:latest:local");
    let receipt: Value =
        serde_json::from_str(outcome.stdout.strip_prefix(PREFIX).unwrap()).unwrap();
    assert_eq!(receipt["model"], "llama3.2");
}

#[test]
fn list_projects_only_local_names_and_digests_and_version() {
    let outcome = call(
        &["list"],
        b"",
        &[
            ("/api/version", ok(json!({"version": "0.40.21"}))),
            (
                "/api/tags",
                ok(json!({"models": [
                    {"name": NAME, "model": NAME, "digest": DIGEST, "details": {}},
                    {"name": "hf.co/Example/model:Q4_K_M", "digest": DIGEST},
                    {"name": "model:8b-cloud", "digest": DIGEST},
                    {"name": "model:latest", "digest": DIGEST, "remote_host": "https://ollama.com"},
                    {"name": "model:invalid", "digest": "bad"}
                ]})),
            ),
        ],
    );
    assert_eq!(outcome.result, Ok(()));
    assert_eq!(outcome.stdout.lines().count(), 1);
    let actual: Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(
        actual,
        json!({"version": "0.40.21", "models": [{"name": NAME, "digest": DIGEST}, {"name": "hf.co/Example/model:Q4_K_M", "digest": DIGEST}]})
    );
}

#[test]
fn refuses_other_origins_cloud_names_and_redirects() {
    for bad in [
        "http://192.0.2.1:11434/x",
        "//evil.test/model",
        "ollama.com/lib/model:tag",
        "proxy.test:11434/lib/a",
        "a:cloud",
        "a:8b-cloud",
        "a:latest:cloud",
        "-a",
        "a/../b",
        "ns.invalid/model:tag",
        "a:",
    ] {
        refuse(call(&["run", bad, DIGEST], INPUT, &[]), "OLLAMA_NAME");
    }
    let redirect = "HTTP/1.1 307 Temporary Redirect\r\nLocation: http://192.0.2.1:11434/api/generate\r\nContent-Length: 0\r\n\r\n".into();
    refuse(
        run(
            INPUT,
            &[("/api/tags", tags(DIGEST)), ("/api/generate", redirect)],
        ),
        "OLLAMA_GENERATE_HTTP",
    );
}

#[test]
fn refuses_malformed_and_oversized_input_before_http() {
    let mut multiple = INPUT.to_vec();
    multiple.extend_from_slice(INPUT);
    for input in [
        b"{}\n".as_slice(),
        b"{}",
        &multiple,
        b"{\"draft\":\"d\",\"context\":[{\"path\":\"x\",\"bytes_hex\":\"a\"}]}\n",
        b"{\"draft\":\"d\",\"context\":[],\"history\":[]}\n",
    ] {
        refuse(run(input, &[]), "OLLAMA_INPUT");
    }
    refuse(run(&vec![b'x'; 1024 * 1024 + 1], &[]), "OLLAMA_INPUT_LIMIT");
    let draft = format!(
        "{{\"draft\":\"{}\",\"context\":[]}}\n",
        "a".repeat(128 * 1024 + 1)
    );
    refuse(run(draft.as_bytes(), &[]), "OLLAMA_INPUT_LIMIT");
}

#[test]
fn refuses_stale_digest_remote_metadata_and_ambiguous_registry_before_generate() {
    refuse(
        call(&["run", NAME, "sha256:bad"], INPUT, &[]),
        "OLLAMA_DIGEST",
    );
    refuse(
        run(INPUT, &[("/api/tags", tags(DIFFERENT))]),
        "OLLAMA_REGISTRY_MISMATCH",
    );
    let remote =
        ok(json!({"models": [{"name": NAME, "digest": DIGEST, "remote_model": "private-name"}]}));
    refuse(
        run(INPUT, &[("/api/tags", remote)]),
        "OLLAMA_REGISTRY_MISMATCH",
    );
    let ambiguous = ok(
        json!({"models": [{"name": NAME, "digest": DIGEST}, {"name": "Llama3.2:3b", "digest": DIFFERENT}]}),
    );
    refuse(
        run(INPUT, &[("/api/tags", ambiguous)]),
        "OLLAMA_REGISTRY_MISMATCH",
    );
}

#[test]
fn refuses_drift_in_residency_or_registry_after_generate() {
    let mut replies = successful_replies();
    replies[2].1 = tags(DIFFERENT);
    refuse(run(INPUT, &replies[..3]), "OLLAMA_RESIDENT_MISMATCH");
    replies[2].1 = tags(DIGEST);
    replies[3].1 = tags(DIFFERENT);
    refuse(run(INPUT, &replies), "OLLAMA_REGISTRY_MISMATCH");
    replies[2].1 = ok(json!({"models": []}));
    refuse(run(INPUT, &replies[..3]), "OLLAMA_RESIDENT_MISMATCH");
}

#[test]
fn refuses_generate_mismatch_remote_response_incomplete_and_oversize() {
    let mut replies = successful_replies();
    replies[1].1 = ok(completion("other:latest:local"));
    refuse(run(INPUT, &replies[..2]), "OLLAMA_MODEL_MISMATCH");
    for (key, value) in [
        ("remote_host", json!("https://ollama.com")),
        ("remote_model", json!("elsewhere")),
        ("done", json!(false)),
        ("done_reason", json!("load")),
    ] {
        let mut reply = completion("llama3.2:3b:local");
        reply[key] = value;
        replies[1].1 = ok(reply);
        refuse(run(INPUT, &replies[..2]), "OLLAMA_GENERATE_INVALID");
    }
    replies[1].1 = ok(json!({"response": "a".repeat(64 * 1024 + 1)}));
    refuse(run(INPUT, &replies[..2]), "OLLAMA_GENERATE_BODY");
}

#[test]
fn warm_is_explicit_load_only_and_never_a_generation_receipt() {
    let mut replies = successful_replies();
    replies[1].1 =
        ok(json!({"model":"llama3.2:3b:local","done":true,"done_reason":"load","response":""}));
    let result = call(&["warm", NAME, DIGEST], INPUT, &replies);
    assert_eq!(result.result, Ok(()));
    let body = generate_body(&result);
    assert!(body.get("prompt").is_none() && body.get("messages").is_none());
    assert_eq!(body["model"], "llama3.2:3b:local");
    assert!(!result.stdout.contains(PREFIX) && result.stdout.contains("loaded"));
    refuse(
        call(&["warm", NAME, DIGEST], INPUT, &successful_replies()[..2]),
        "OLLAMA_LOAD_INVALID",
    );
    replies[2].1 = ok(json!({"models":[]}));
    assert!(
        call(&["warm", NAME, DIGEST], INPUT, &replies[..3])
            .result
            .is_err()
    );
}

#[test]
fn protected_drafts_and_hex_attachments_never_reach_http() {
    let sensitive = "aide-sentinel-credential-v1";
    let hex = sensitive
        .as_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    for input in [
        json!({"draft":sensitive,"context":[]}),
        json!({"draft":"inspect","context":[{"path":"note.md","bytes_hex":hex}]}),
    ] {
        let bytes = format!("{input}\n");
        refuse(run(bytes.as_bytes(), &[]), "OLLAMA_SENSITIVE");
    }
}

#[test]
fn protected_model_response_is_not_retained_in_diagnostics() {
    let mut replies = successful_replies();
    let mut value = completion("llama3.2:3b:local");
    value["response"] = json!("aide-sentinel-credential-v1");
    replies[1].1 = ok(value);
    let out = run(INPUT, &replies);
    assert!(out.result.is_ok());
    assert!(out.stderr.contains("[REDACTED]"));
    assert!(!out.stderr.contains("aide-sentinel-credential-v1"));
}

#[test]
fn standalone_catalog_does_not_disclose_protected_model_names() {
    let outcome = call(
        &["list"],
        b"",
        &[
            ("/api/version", ok(json!({"version": "0.11.0"}))),
            (
                "/api/tags",
                ok(json!({"models": [
                    {"name": NAME, "digest": DIGEST},
                    {"name": "aide-sentinel-credential-v1:latest", "digest": DIFFERENT},
                    {"name": "access-token:demo1234", "digest": DIFFERENT}
                ]})),
            ),
        ],
    );
    assert!(outcome.result.is_ok());
    let catalog: Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(catalog["models"], json!([{"name": NAME, "digest": DIGEST}]));
}

#[test]
fn standalone_selector_declines_protected_names_before_requesting_a_model() {
    for name in [
        "aide-sentinel-credential-v1:latest",
        "client-secret:demo1234",
    ] {
        let outcome = call(&["warm", name, "invalid-digest"], b"", &[]);
        assert_eq!(outcome.result, Err("OLLAMA_NAME"));
        assert!(outcome.stdout.is_empty() && outcome.stderr.is_empty());
    }
}

#[test]
fn standalone_catalog_declines_a_protected_version_before_writing() {
    let outcome = call(
        &["list"],
        b"",
        &[(
            "/api/version",
            ok(json!({"version": "client-secret:demo1234"})),
        )],
    );
    assert_eq!(outcome.result, Err("OLLAMA_VERSION"));
    assert!(outcome.stdout.is_empty());
}
