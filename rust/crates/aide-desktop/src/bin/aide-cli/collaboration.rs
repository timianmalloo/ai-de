//! Read-only terminal projection of workspace coordination records.

mod records;
mod store;

use aide_core::privacy::safe_text;
use records::{
    LEADER_REF, REQUESTS, RULINGS, Request, Run, artifact_path, digest, ledger_path, text, time,
};
use serde_json::Value;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use store::{Problem, ReadResult, Reader, Row, id, relative};

const UNKNOWN: &str = "Not recorded";
const UNCHECKED: &str = "Not checked";
const HELP: &str = "coord leader | status SESSION | request REQUEST | run RUN\n\
  coord dispatch RUN [EPOCH] | stop SESSION [RUN]\n\
  coord recover JOIN | native WORKSPACE_RELATIVE_AGENT_METADATA\n\
Reads retained coordination evidence. Dispatch and Stop explain the controls available through the owning system.";

pub struct Collaboration {
    workspace: PathBuf,
}

impl Collaboration {
    pub fn new(workspace: &Path) -> Self {
        Self {
            workspace: workspace.to_path_buf(),
        }
    }

    pub fn handle(&mut self, args: &str, out: &mut dyn Write) -> io::Result<()> {
        let reader = Reader::new(&self.workspace);
        let start = Instant::now();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .map(|d| d.as_secs_f64());
        let args = args.trim();
        let (verb, rest) = args.split_once(char::is_whitespace).unwrap_or((args, ""));
        let parts: Vec<_> = rest.split_whitespace().take(3).collect();
        match (verb, parts.as_slice()) {
            ("" | "help", []) => return writeln!(out, "{HELP}"),
            ("leader", []) => show_leader(&reader, now, out)?,
            ("status", [session]) if id(session) => status(&reader, session, now, out)?,
            ("request", [request]) if id(request) => show_request(&reader, request, now, out)?,
            ("run", [run_id]) if id(run_id) => show_run(&reader, run_id, now, out)?,
            ("dispatch", [run_id]) if id(run_id) => dispatch(&reader, run_id, None, now, out)?,
            ("dispatch", [run_id, epoch]) if id(run_id) && epoch.parse::<u64>().is_ok() => {
                dispatch(&reader, run_id, epoch.parse().ok(), now, out)?;
            }
            ("stop", [session]) if id(session) => stop(&reader, session, None, now, out)?,
            ("stop", [session, run_id]) if id(session) && id(run_id) => {
                stop(&reader, session, Some(run_id), now, out)?;
            }
            ("recover", [join]) if id(join) => recover(&reader, join, out)?,
            ("native", _) if !rest.trim().is_empty() => native(&reader, rest.trim(), out)?,
            _ => return writeln!(out, "COORD-USAGE\n{HELP}"),
        }
        writeln!(
            out,
            "Inspection: {verb} | {} ms | {} files | {} bytes | {} Git queries",
            start.elapsed().as_millis(),
            reader.files.get(),
            reader.bytes.get(),
            reader.git_reads.get()
        )
    }
}

fn found<T>(out: &mut dyn Write, source: &str, result: ReadResult<T>) -> io::Result<Option<T>> {
    match result {
        Ok(Some(value)) => Ok(Some(value)),
        Ok(None) => {
            writeln!(out, "{source}: {UNKNOWN}")?;
            Ok(None)
        }
        Err(problem) => {
            writeln!(out, "{source}: {UNCHECKED} [{}]", problem.code())?;
            Ok(None)
        }
    }
}

fn display(value: Option<&str>) -> String {
    let Some(value) = value else {
        return UNKNOWN.into();
    };
    let redacted = safe_text(value);
    let mut shown: String = redacted.chars().take(240).map(|c| {
        if c.is_control() || matches!(c, '\u{061c}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}') {
            '�'
        } else {
            c
        }
    }).collect();
    if redacted.chars().nth(240).is_some() {
        shown.push('…');
    }
    shown
}

fn number(n: Option<u64>) -> String {
    n.map_or_else(|| UNKNOWN.into(), |n| n.to_string())
}

fn timestamp(t: Option<f64>) -> String {
    t.map_or_else(|| UNKNOWN.into(), |t| format!("{t:.3} Unix s"))
}

fn show_leader(reader: &Reader<'_>, now: Option<f64>, out: &mut dyn Write) -> io::Result<()> {
    let Some(lease) = found(out, "Leader", records::leader(reader))? else {
        return Ok(());
    };
    writeln!(
        out,
        "Leader: {} | epoch {} | {}",
        display(lease.holder.as_deref()),
        lease.epoch,
        now.map_or(UNCHECKED, |now| lease.state(now))
    )?;
    writeln!(
        out,
        "Source: {LEADER_REF} @ {} | expiry {}",
        lease.oid,
        timestamp(Some(lease.expires))
    )
}

fn session_log(reader: &Reader<'_>, session: &str) -> ReadResult<Vec<Row>> {
    records::ledger(reader, &records::ledger_root(reader)?, session)
}

fn status(
    reader: &Reader<'_>,
    session: &str,
    now: Option<f64>,
    out: &mut dyn Write,
) -> io::Result<()> {
    writeln!(out, "Session: {session}")?;
    let Some(rows) = found(out, &ledger_path(session), session_log(reader, session))? else {
        return writeln!(
            out,
            "Relationship: {UNKNOWN}\nPresence: {UNKNOWN}\nProgress: {UNKNOWN}"
        );
    };
    let Some(start) = rows
        .iter()
        .rposition(|row| text(&row.value, "kind") == Some("session-start"))
    else {
        return writeln!(
            out,
            "Relationship: {UNKNOWN}\nPresence: {UNKNOWN}\nProgress: {UNKNOWN}"
        );
    };
    writeln!(
        out,
        "Relationship: registered session (peer view) | ownership: {UNKNOWN}"
    )?;
    writeln!(
        out,
        "Registration: {}:{}",
        ledger_path(session),
        rows[start].line
    )?;
    let attempt = &rows[start + 1..];
    let ended = attempt
        .iter()
        .find(|row| text(&row.value, "kind") == Some("session-end"));
    let live_rows = &attempt[..ended
        .and_then(|end| attempt.iter().position(|row| row.line == end.line))
        .unwrap_or(attempt.len())];
    let heartbeat = live_rows
        .iter()
        .rev()
        .find(|row| text(&row.value, "kind") == Some("heartbeat"));
    let Some(beat) = heartbeat else {
        let presence = if ended.is_some() {
            "session-end recorded"
        } else {
            UNKNOWN
        };
        return writeln!(
            out,
            "Presence: {presence}\nProgress: {UNKNOWN}\nTask completion: {UNKNOWN}"
        );
    };
    let (presence, age) = match (now, time(&beat.value, "at"), ended.is_some()) {
        (_, _, true) => ("session-end recorded", None),
        (Some(now), Some(at), false) if now >= at => (
            if now - at < 300.0 {
                "fresh heartbeat"
            } else {
                "stale heartbeat"
            },
            Some(now - at),
        ),
        _ => (UNCHECKED, None),
    };
    writeln!(
        out,
        "Presence: {presence} | {}:{}",
        ledger_path(session),
        beat.line
    )?;
    let calls = beat.value["calls"].as_u64();
    let files = beat.value["files"].as_u64();
    let tokens = beat.value["tokens"].as_u64();
    let has_delta = [calls, files, tokens]
        .into_iter()
        .flatten()
        .any(|value| value > 0);
    let progress = match (age, has_delta, calls, files) {
        (Some(age), _, _, _) if age >= 300.0 => "stalled (last heartbeat is stale)",
        (Some(_), true, _, _) => "activity recorded",
        (Some(_), false, Some(0), Some(0)) => "stalled (no recorded delta)",
        _ => UNKNOWN,
    };
    writeln!(
        out,
        "Progress: {progress} | Work item: {}",
        display(text(&beat.value, "wi"))
    )?;
    writeln!(
        out,
        "Calls: {} | Files: {} | Tokens: {}",
        number(calls),
        number(files),
        number(tokens)
    )?;
    if let Some(row) = live_rows.iter().rev().find(|row| {
        text(&row.value, "type") == Some("mail")
            && matches!(text(&row.value, "kind"), Some("blocked" | "unblocked"))
    }) && text(&row.value, "kind") == Some("blocked")
    {
        writeln!(
            out,
            "Block reported to: {} | {}:{}",
            display(text(&row.value, "to")),
            ledger_path(session),
            row.line
        )?;
    }
    if let Some(row) = live_rows.iter().rev().find(|row| {
        text(&row.value, "type") == Some("mail") && text(&row.value, "kind") == Some("done")
    }) {
        writeln!(
            out,
            "Done reported | {}:{} | Acceptance: {UNKNOWN}",
            ledger_path(session),
            row.line
        )?;
    }
    writeln!(out, "Task completion: {UNKNOWN}")
}

fn show_request(
    reader: &Reader<'_>,
    key: &str,
    now: Option<f64>,
    out: &mut dyn Write,
) -> io::Result<()> {
    let result = records::ledger_root(reader).and_then(|root| {
        let mut rows = records::requests(reader, &root)?.unwrap_or_default();
        Ok(rows.remove(key).map(|request| (root, request)))
    });
    let Some((root, request)) = found(out, REQUESTS, result)? else {
        return Ok(());
    };
    let row = &request.opened.value;
    writeln!(
        out,
        "{} {key} | {} | {} → {} | {REQUESTS}:{}",
        if request.decision() {
            "Decision request"
        } else {
            "Seam request"
        },
        request.status(),
        display(text(row, "from")),
        display(text(row, "to")),
        request.opened.line
    )?;
    writeln!(
        out,
        "Objective: {}\nContract: {}\nArtifact: {}",
        display(text(row, "text")),
        display(text(row, "contract")),
        display(text(row, "path").filter(|p| artifact_path(p)))
    )?;
    let deadline = time(row, "deadline_at");
    let overdue = now
        .zip(deadline)
        .is_some_and(|(now, deadline)| now >= deadline)
        && !matches!(request.status(), "resolved" | "expired");
    writeln!(
        out,
        "Deadline: {}{} | Fallback: {}",
        timestamp(deadline),
        if overdue { " (overdue)" } else { "" },
        display(text(row, "fallback"))
    )?;
    if let Some(last) = &request.last {
        writeln!(
            out,
            "Latest event: {REQUESTS}:{} | by {} | {}",
            last.line,
            display(text(&last.value, "session")),
            timestamp(time(&last.value, "at"))
        )?;
        if request.status() == "resolved" {
            writeln!(
                out,
                "Recorded resolution: {} | Human consent: {UNKNOWN}",
                display(text(&last.value, "resolution"))
            )?;
            if request.decision()
                && let Some(line) = found(
                    out,
                    "Ruling source",
                    records::ruling(reader, &root, key, &request),
                )?
            {
                writeln!(
                    out,
                    "Ruling source: {RULINGS}:{line} | request and recorded author matched"
                )?;
            }
        }
    }
    if let Some(ack) = &request.acknowledged {
        writeln!(out, "ACK source: {REQUESTS}:{}", ack.line)?;
        match request.ack(reader, &root) {
            Ok(Some(true)) => writeln!(out, "ACK currentness: current")?,
            Ok(Some(false)) => writeln!(out, "ACK currentness: stale [COORD-STALE-ACK]")?,
            Ok(None) => writeln!(out, "ACK currentness: {UNCHECKED}")?,
            Err(problem) => writeln!(out, "ACK currentness: {UNCHECKED} [{}]", problem.code())?,
        }
    }
    Ok(())
}

fn describe_contract(run: &Run, run_id: &str, out: &mut dyn Write) -> io::Result<()> {
    let filename = if run.prepared_line.is_some() {
        "manifest.json"
    } else {
        "contract.json"
    };
    writeln!(
        out,
        "Run: {run_id} | declared Owner: {} | parallelism: {}",
        run.owner(),
        number(run.manifest["parallelism"].as_u64())
    )?;
    writeln!(
        out,
        "Contract source: <git-common>/coord-runs/{run_id}/{filename}"
    )?;
    if let Some(line) = run.prepared_line {
        writeln!(
            out,
            "Preparation hash matched: {}:{line} | Base: {}",
            ledger_path(run.owner()),
            display(
                text(&run.manifest, "base").filter(|base| digest(base, 40) || digest(base, 64))
            )
        )?;
    } else {
        writeln!(out, "Preparation: interrupted or unrecorded")?;
    }
    for worker in run.workers() {
        writeln!(
            out,
            "Worker: {} | Harness: {} | Transport: {}",
            display(text(worker, "session")),
            display(
                text(worker, "harness")
                    .filter(|s| matches!(*s, "claude" | "codex" | "grok" | "agy" | "copilot"))
            ),
            display(text(worker, "transport").filter(|s| matches!(*s, "acp" | "agy")))
        )?;
        if let Some(prompts) = worker["prompt_texts"].as_array() {
            for prompt in prompts.iter().take(8).filter_map(Value::as_str) {
                describe_prompt(prompt, out)?;
            }
        } else {
            writeln!(
                out,
                "Objective: {UNKNOWN} | Compiled prompt body unavailable"
            )?;
        }
        for prompt_id in worker["prompts"].as_array().into_iter().flatten().take(8) {
            if let Some(prompt_id) = prompt_id.as_str().filter(|value| id(value)) {
                writeln!(out, "Compilation reference: {prompt_id}")?;
            }
        }
        writeln!(
            out,
            "Deadline: {} s | Output limit: {} bytes | Fallback: {}",
            number(worker["deadline_seconds"].as_u64()),
            number(worker["output_limit"].as_u64()),
            display(text(worker, "fallback"))
        )?;
        writeln!(
            out,
            "Allowed tools: {UNKNOWN} | Actual usage and cost: {UNKNOWN}"
        )?;
        for path in worker["binding_files"]
            .as_array()
            .into_iter()
            .flatten()
            .take(16)
        {
            if let Some(path) = path.as_str().filter(|path| artifact_path(path)) {
                writeln!(out, "Policy binding reference: {}", display(Some(path)))?;
            }
        }
        for capability in [
            "worktree_isolation",
            "instructions",
            "hooks",
            "permissions",
            "interactive_permissions",
        ] {
            if let Some(policy @ ("observed-only" | "enforced")) =
                text(&worker["required_capabilities"], capability)
            {
                writeln!(out, "Required capability: {capability} = {policy}")?;
            }
        }
        if let Some(runtime) = worker["runtime"].as_object() {
            writeln!(
                out,
                "Turn limit: {} | Retry limit: {} | Permission policy: {}",
                number(runtime.get("max_turns").and_then(Value::as_u64)),
                number(runtime.get("max_retries").and_then(Value::as_u64)),
                display(
                    text(&worker["runtime"], "permissions")
                        .filter(|s| matches!(*s, "deny" | "ask"))
                )
            )?;
        }
        for evidence in worker["evidence"].as_array().into_iter().flatten().take(32) {
            match text(evidence, "kind") {
                Some("commit") => writeln!(out, "Expected artifact: commit")?,
                Some("file") => writeln!(
                    out,
                    "Expected artifact: {} | limit {} bytes",
                    display(text(evidence, "path").filter(|p| artifact_path(p))),
                    number(evidence["max_bytes"].as_u64())
                )?,
                _ => (),
            }
        }
    }
    Ok(())
}

fn describe_prompt(prompt: &str, out: &mut dyn Write) -> io::Result<()> {
    // Project exact compiler fields. Trace prose and raw scripts/arguments remain private.
    let mut section = "";
    let mut rendered = std::collections::BTreeSet::new();
    for line in prompt.lines().take(4096) {
        if matches!(line, "Goal state" | "Contract slot") {
            section = line;
        } else if line.is_empty() {
            section = "";
        } else if let Some((key, value)) = line.split_once(':') {
            let label = match (section, key) {
                ("Goal state", "Goal") => "Objective",
                (
                    "Goal state",
                    "Done when" | "Not in scope" | "Tier" | "Fan-out cap" | "Context ceiling"
                    | "Main-line budget",
                ) => key,
                ("Contract slot", "termination") => "Termination",
                ("Contract slot", "containment") => "Containment",
                ("Contract slot", "per_branch_exit") => "Branch exit",
                ("Contract slot", "join_rule") => "Join rule",
                _ => continue,
            };
            if rendered.insert(label) {
                writeln!(out, "{label}: {}", display(Some(value.trim())))?;
            }
        }
    }
    Ok(())
}

fn show_run(
    reader: &Reader<'_>,
    run_id: &str,
    now: Option<f64>,
    out: &mut dyn Write,
) -> io::Result<()> {
    let Some(run) = found(out, "Run record", records::run(reader, run_id))? else {
        return Ok(());
    };
    describe_contract(&run, run_id, out)?;
    show_leader(reader, now, out)?;
    writeln!(
        out,
        "Admission epoch: {} | No action replayed",
        number(run.admission_epoch)
    )?;
    if let Some(line) = run.admission_line() {
        writeln!(
            out,
            "Admission source: <git-common>/coord-runs/{run_id}/started.json + {}:{line} | current qualification: {UNCHECKED}",
            ledger_path(run.owner())
        )?;
    }
    if let Some(event) = run.terminal() {
        writeln!(
            out,
            "Run terminal event: {}:{}",
            ledger_path(run.owner()),
            event.line
        )?;
    } else {
        writeln!(out, "Run terminal event: {UNKNOWN}")?;
    }
    for worker in run.workers() {
        let session = text(worker, "session").unwrap_or_default();
        let observed = run.worker_spawn(session);
        if let Some(spawn) = observed {
            writeln!(
                out,
                "{session}: runner-owned cross-harness child | {}:{}",
                ledger_path(run.owner()),
                spawn.line
            )?;
        } else if let Some(started) = run.worker_started(session) {
            writeln!(
                out,
                "{session}: worker start recorded | Spawn: {UNKNOWN} | {}:{}",
                ledger_path(run.owner()),
                started.line
            )?;
        } else {
            writeln!(out, "{session}: declared worker | Spawn: {UNKNOWN}")?;
        }
        let Some(row) = run.worker_finished(session) else {
            writeln!(
                out,
                "Transport-complete: {UNKNOWN} | Evidence-present: {UNKNOWN} | Review-ready: {UNKNOWN}"
            )?;
            continue;
        };
        let result = &row.value["result"];
        let transport = text(&result["transport"], "outcome");
        let inconsistent = transport == Some("complete") && observed.is_none();
        writeln!(
            out,
            "Worker outcome: {}:{} | {}",
            ledger_path(run.owner()),
            row.line,
            display(text(result, "state").filter(|state| matches!(
                *state,
                "failed" | "blocked" | "cancelled" | "evidence_incomplete" | "ready_for_review"
            )))
        )?;
        writeln!(
            out,
            "Transport-complete: {}",
            match transport {
                Some("complete") if inconsistent => UNCHECKED,
                Some("complete") => "recorded",
                Some("blocked" | "failed" | "cancelled") => "no (recorded outcome)",
                _ => UNKNOWN,
            }
        )?;
        if let Some(transport) = result["transport"].as_object() {
            writeln!(
                out,
                "Transport turns: {} | Recorded output: {} bytes | Recorded duration: {} s",
                number(transport.get("turns_completed").and_then(Value::as_u64)),
                number(transport.get("total_output_bytes").and_then(Value::as_u64)),
                time(&result["transport"], "duration_seconds")
                    .map_or_else(|| UNKNOWN.into(), |seconds| format!("{seconds:.3}"))
            )?;
        }
        let evidence = receipts(worker, result, out)?;
        writeln!(
            out,
            "Evidence-present: {} | Live artifact: {UNCHECKED}",
            if evidence {
                "recorded (runner receipts)"
            } else {
                UNKNOWN
            }
        )?;
        let ready = !inconsistent
            && evidence
            && transport == Some("complete")
            && text(result, "state") == Some("ready_for_review");
        writeln!(
            out,
            "Review-ready: {}",
            if ready {
                "recorded (runner observation)"
            } else if text(result, "state") == Some("ready_for_review") {
                UNCHECKED
            } else {
                UNKNOWN
            }
        )?;
    }
    writeln!(out, "Accepted: {UNKNOWN} | Integrated: {UNCHECKED}")
}

fn receipts(worker: &Value, result: &Value, out: &mut dyn Write) -> io::Result<bool> {
    let (Some(expected), Some(receipts)) =
        (worker["evidence"].as_array(), result["receipts"].as_array())
    else {
        return Ok(false);
    };
    if expected.is_empty() || expected.len() > 32 || receipts.len() != expected.len() {
        return Ok(false);
    }
    let mut all = true;
    for (expected, receipt) in expected.iter().zip(receipts) {
        let verified = match (text(expected, "kind"), text(receipt, "kind")) {
            (Some("commit"), Some("commit")) => {
                let commit =
                    text(receipt, "commit").filter(|value| digest(value, 40) || digest(value, 64));
                if let Some(commit) = commit {
                    writeln!(out, "Receipt: commit {commit}")?;
                }
                commit.is_some()
            }
            (Some("file"), Some("file")) => {
                let path = text(receipt, "path")
                    .filter(|p| artifact_path(p) && text(expected, "path") == Some(p));
                let hash = text(receipt, "sha256").filter(|value| digest(value, 64));
                let size = receipt["bytes"].as_u64().filter(|n| {
                    *n > 0 && expected["max_bytes"].as_u64().is_some_and(|max| *n <= max)
                });
                if let (Some(path), Some(hash), Some(size)) = (path, hash, size) {
                    writeln!(
                        out,
                        "Receipt: {} | {size} bytes | SHA-256 {hash}",
                        display(Some(path))
                    )?;
                    true
                } else {
                    false
                }
            }
            _ => false,
        };
        all &= verified;
    }
    Ok(all)
}

fn dispatch(
    reader: &Reader<'_>,
    run_id: &str,
    epoch: Option<u64>,
    now: Option<f64>,
    out: &mut dyn Write,
) -> io::Result<()> {
    let run = found(out, "Run record", records::run(reader, run_id))?;
    if let Some(run) = &run {
        describe_contract(run, run_id, out)?;
        if let Some(lease) = found(out, "Leader", records::leader(reader))? {
            let state = now.map_or(UNCHECKED, |now| lease.state(now));
            writeln!(
                out,
                "Leadership check: epoch {} | {state} | {LEADER_REF} @ {}",
                lease.epoch, lease.oid
            )?;
            if epoch
                .or(run.admission_epoch)
                .is_some_and(|expected| expected != lease.epoch)
                || run
                    .admission_epoch
                    .is_some_and(|admitted| admitted != lease.epoch)
            {
                writeln!(
                    out,
                    "COORD-STALE-EPOCH: expected {} | admitted {} | observed {}",
                    number(epoch),
                    number(run.admission_epoch),
                    lease.epoch
                )?;
            }
            if state == "expired" {
                writeln!(out, "COORD-LEADER-EXPIRED: designation expired")?;
            } else if state != "live" || lease.holder.as_deref() != Some(run.owner()) {
                writeln!(
                    out,
                    "COORD-OWNER-AUTHORITY: current Owner designation unavailable"
                )?;
            }
        }
        if run.admission_epoch.is_some() {
            writeln!(
                out,
                "COORD-RUN-ALREADY-ADMITTED: inspect retained evidence before any new attempt"
            )?;
        }
        let requests = records::ledger_root(reader)
            .and_then(|root| Ok(records::requests(reader, &root)?.map(|rows| (root, rows))));
        if let Some((root, requests)) = found(out, REQUESTS, requests)? {
            dispatch_requests(reader, &root, run, requests, out)?;
        }
    }
    writeln!(
        out,
        "Qualification: {UNCHECKED}. The owning runner checks the exact worker profile, capabilities, and current designation."
    )?;
    writeln!(
        out,
        "Dispatch blocked in this inspector. No execution requested."
    )
}

fn dispatch_requests(
    reader: &Reader<'_>,
    root: &Path,
    run: &Run,
    requests: std::collections::BTreeMap<String, Request>,
    out: &mut dyn Write,
) -> io::Result<()> {
    let mut related = 0;
    for (key, request) in requests {
        let row = &request.opened.value;
        let for_worker = run.workers().any(|worker| {
            let name = text(worker, "session");
            ["from", "to", "session"]
                .iter()
                .any(|field| text(row, field) == name)
        });
        if !for_worker {
            continue;
        }
        related += 1;
        if related > 32 {
            return writeln!(
                out,
                "COORD-LIMIT: additional related requests not displayed"
            );
        }
        writeln!(
            out,
            "Related {}: {key} | {} | {REQUESTS}:{}",
            if request.decision() {
                "decision"
            } else {
                "seam"
            },
            request.status(),
            request.opened.line
        )?;
        if request.acknowledged.is_some() {
            match request.ack(reader, root) {
                Ok(Some(true)) => (),
                Ok(Some(false)) => {
                    writeln!(out, "COORD-STALE-ACK: {key} acknowledges an older artifact")?
                }
                _ => writeln!(out, "COORD-ACK-NOT-CHECKED: {key} currentness unavailable")?,
            }
        }
        if request.decision() {
            match request.status() {
                "resolved" => match records::ruling(reader, root, &key, &request) {
                    Ok(Some(line)) => writeln!(out, "Recorded ruling source: {RULINGS}:{line}")?,
                    _ => writeln!(out, "COORD-RULING-NOT-CHECKED: {key}")?,
                },
                "expired" => writeln!(out, "Decision deadline fallback recorded: {key}")?,
                _ => writeln!(out, "COORD-DECISION-OPEN: {key}")?,
            }
        }
    }
    Ok(())
}

fn stop(
    reader: &Reader<'_>,
    session: &str,
    run_id: Option<&str>,
    now: Option<f64>,
    out: &mut dyn Write,
) -> io::Result<()> {
    if let Some(run_id) = run_id {
        let run = found(out, "Run record", records::run(reader, run_id))?;
        if let Some(run) = run
            && run
                .workers()
                .any(|worker| text(worker, "session") == Some(session))
            && let Some(row) = run.worker_spawn(session)
        {
            writeln!(
                out,
                "Relationship: runner-owned cross-harness child | {}:{}",
                ledger_path(run.owner()),
                row.line
            )?;
            writeln!(
                out,
                "Stop route: owned-process control belongs to the owning runner and its process handle."
            )?;
            if run.worker_finished(session).is_some() {
                writeln!(
                    out,
                    "Control availability: historical worker outcome recorded"
                )?;
            } else if let Some(lease) = found(out, "Stop designation", records::leader(reader))? {
                if Some(lease.epoch) != run.admission_epoch {
                    writeln!(
                        out,
                        "COORD-STALE-EPOCH: retained runner epoch differs from the designated epoch"
                    )?;
                } else if now.is_none_or(|now| lease.state(now) != "live")
                    || lease.holder.as_deref() != Some(run.owner())
                {
                    writeln!(
                        out,
                        "COORD-OWNER-AUTHORITY: current runner designation unavailable"
                    )?;
                }
            }
        } else {
            writeln!(
                out,
                "Relationship: {UNKNOWN} for this run | Stop route: {UNCHECKED}"
            )?;
        }
    } else if found(out, &ledger_path(session), session_log(reader, session))?.is_some_and(|rows| {
        rows.iter()
            .any(|row| text(&row.value, "kind") == Some("session-start"))
    }) {
        writeln!(
            out,
            "Relationship: registered session (peer view) | Process ownership: {UNKNOWN}"
        )?;
        writeln!(
            out,
            "Stop route: peer stop request through the registered session's coordinator."
        )?;
    } else {
        writeln!(out, "Relationship: {UNKNOWN} | Stop route: {UNCHECKED}")?;
    }
    writeln!(
        out,
        "Stop acknowledgment: {UNKNOWN} | Human consent: {UNKNOWN} | No Stop sent"
    )
}

fn native(reader: &Reader<'_>, path: &str, out: &mut dyn Write) -> io::Result<()> {
    let (Some((parent, filename)), true) = (path.rsplit_once('/'), relative(path)) else {
        return writeln!(out, "Native metadata: {UNCHECKED} [COORD-SCOPE]");
    };
    let child = filename
        .strip_prefix("agent-")
        .and_then(|name| name.strip_suffix(".meta.json"));
    let Some(child) =
        child.filter(|child| id(child) && parent.rsplit('/').next() == Some("subagents"))
    else {
        return writeln!(out, "Native metadata: {UNCHECKED} [COORD-SCOPE]");
    };
    let Some(record) = found(out, "Native metadata", reader.doc(reader.workspace, path))? else {
        return Ok(());
    };
    let parent = text(&record, "parentAgentId").filter(|value| id(value));
    let tool_use = text(&record, "toolUseId").filter(|value| id(value));
    let relation = if parent.is_some() || tool_use.is_some() || text(&record, "agentType").is_some()
    {
        "native sub-agent"
    } else {
        UNKNOWN
    };
    writeln!(out, "Relationship: {relation} | Agent: {child}")?;
    writeln!(
        out,
        "Parent: {} | Spawn tool-use reference: {} | Process ownership: {UNKNOWN}",
        display(parent),
        display(tool_use)
    )?;
    writeln!(out, "Source: {}", display(Some(path)))
}

fn recover(reader: &Reader<'_>, join: &str, out: &mut dyn Write) -> io::Result<()> {
    let path = format!(".agents/joins/{join}.json");
    let Some(record) = found(out, &path, reader.doc(reader.workspace, &path))? else {
        return Ok(());
    };
    let Some(name) = text(&record, "shortname").filter(|name| {
        id(name) && (join == *name || join.strip_prefix(name).is_some_and(preserved_suffix))
    }) else {
        return writeln!(out, "Join record: {UNCHECKED} [COORD-BINDING]");
    };
    let Some(steps) = record["steps"]
        .as_array()
        .filter(|steps| steps.len() <= 128)
    else {
        return writeln!(out, "Join steps: {UNCHECKED} [COORD-BAD-RECORD]");
    };
    writeln!(
        out,
        "Join: {name} | Source: {path} | Started: {}",
        display(text(&record, "started"))
    )?;
    if let Some(previous) = text(&record, "previous")
        .and_then(|value| value.strip_suffix(".json"))
        .filter(|value| {
            id(value) && *value != join && value.strip_prefix(name).is_some_and(preserved_suffix)
        })
    {
        writeln!(out, "Previous attempt: coord recover {previous}")?;
    }
    for step in steps {
        let state = text(step, "status")
            .filter(|state| matches!(*state, "running" | "ok" | "failed" | "skipped"));
        writeln!(
            out,
            "step {} | {} | {} | exit {}",
            number(step["step"].as_u64()),
            display(text(step, "what")),
            display(state),
            step["exit_code"]
                .as_i64()
                .map_or_else(|| UNKNOWN.into(), |code| code.to_string())
        )?;
    }
    let complete = &record["complete"];
    let head = text(complete, "head").filter(|head| digest(head, 40) || digest(head, 64));
    if let (Some("ok"), Some(head)) = (text(complete, "status"), head) {
        writeln!(out, "Join completion: recorded | Reported HEAD: {head}")?;
        let integration = join_integration(reader, &record, head);
        match integration {
            Ok(Some(reference)) => {
                writeln!(out, "Integrated: recorded join HEAD reaches {reference}")?
            }
            Ok(None) => writeln!(
                out,
                "Integrated: {UNCHECKED} | Recorded join HEAD is absent from the current branch history"
            )?,
            Err(problem) => writeln!(out, "Integrated: {UNCHECKED} [{}]", problem.code())?,
        }
    } else {
        writeln!(
            out,
            "Join completion: {UNKNOWN} | Interrupted or still running"
        )?;
        writeln!(out, "Integrated: {UNCHECKED}")?;
    }
    writeln!(out, "Accepted: {UNKNOWN} | No action replayed")
}

fn join_integration(
    reader: &Reader<'_>,
    record: &Value,
    head: &str,
) -> Result<Option<String>, Problem> {
    let branch = text(&record["complete"], "branch")
        .filter(|branch| text(record, "branch") == Some(branch) && branch.split('/').all(id))
        .ok_or(Problem::Binding)?;
    let reference = format!("refs/heads/{branch}");
    let exact = format!("{reference}^{{commit}}");
    let tip = reader
        .git(
            &["rev-parse", "--verify", "--end-of-options", &exact],
            None,
            128,
        )?
        .success_text()?;
    if !digest(&tip, head.len()) {
        return Err(Problem::Git);
    }
    match reader
        .git(&["merge-base", "--is-ancestor", head, &tip], None, 128)?
        .code
    {
        Some(0) => Ok(Some(reference)),
        Some(1) => Ok(None),
        _ => Err(Problem::Git),
    }
}

fn preserved_suffix(suffix: &str) -> bool {
    suffix.strip_prefix('.').is_some_and(|suffix| {
        !suffix.is_empty()
            && suffix.as_bytes()[0].is_ascii_digit()
            && suffix
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
    })
}
