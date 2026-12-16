use super::store::{DOCUMENT_LIMIT, Problem, ReadResult, Reader, Row, id, object, relative};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub(super) const REQUESTS: &str = ".agents/requests.jsonl";
pub(super) const LEADER_REF: &str = "refs/coord/leader";
pub(super) const RULINGS: &str = "docs/notes/rulings.md";

pub(super) fn text<'a>(record: &'a Value, field: &str) -> Option<&'a str> {
    record
        .get(field)?
        .as_str()
        .filter(|value| !value.trim().is_empty())
}

pub(super) fn time(record: &Value, field: &str) -> Option<f64> {
    record
        .get(field)?
        .as_f64()
        .filter(|n| n.is_finite() && *n >= 0.0)
}

pub(super) fn digest(value: &str, length: usize) -> bool {
    value.len() == length && value.bytes().all(|b| b.is_ascii_hexdigit())
}

pub(super) fn ledger_path(session: &str) -> String {
    format!(".agents/log/{session}.jsonl")
}

pub(super) fn ledger_root(reader: &Reader<'_>) -> Result<PathBuf, Problem> {
    // The standard pack root is in the primary checkout, including from a linked tree.
    // An alternate COORD_ROOT is outside this inspector's selection.
    match std::fs::symlink_metadata(reader.workspace.join(".git")) {
        Ok(info) if aide_desktop::scan_scope::is_link(&info) => Err(Problem::Scope),
        Ok(info) if info.is_file() => {
            let common = reader.common()?;
            if common
                .file_name()
                .is_none_or(|name| !name.eq_ignore_ascii_case(".git"))
            {
                return Err(Problem::Scope);
            }
            Ok(common.parent().ok_or(Problem::Scope)?.to_path_buf())
        }
        Ok(_) => Ok(reader.workspace.to_path_buf()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Ok(reader.workspace.to_path_buf())
        }
        Err(_) => Err(Problem::Read),
    }
}

fn sorted(mut rows: Vec<Row>) -> Result<Vec<Row>, Problem> {
    if rows.iter().any(|row| time(&row.value, "at").is_none()) {
        return Err(Problem::Record);
    }
    rows.sort_by(|left, right| {
        time(&left.value, "at")
            .unwrap_or_default()
            .total_cmp(&time(&right.value, "at").unwrap_or_default())
            .then_with(|| left.value["seq"].as_u64().cmp(&right.value["seq"].as_u64()))
            .then_with(|| left.line.cmp(&right.line))
    });
    Ok(rows)
}

pub(super) fn ledger(reader: &Reader<'_>, root: &Path, session: &str) -> ReadResult<Vec<Row>> {
    if !id(session) {
        return Err(Problem::Scope);
    }
    let Some(rows) = reader.log(root, &ledger_path(session))? else {
        return Ok(None);
    };
    if rows.iter().any(|row| {
        text(&row.value, "session") != Some(session) || text(&row.value, "kind").is_none()
    }) {
        return Err(Problem::Binding);
    }
    Ok(Some(sorted(rows)?))
}

pub(super) struct Leader {
    pub(super) holder: Option<String>,
    pub(super) epoch: u64,
    pub(super) pinned: f64,
    pub(super) expires: f64,
    pub(super) oid: String,
}

impl Leader {
    pub(super) fn state(&self, now: f64) -> &'static str {
        if self.holder.is_none() {
            "released"
        } else if now < self.pinned {
            "Not checked (pin is in the future)"
        } else if now >= self.expires {
            "expired"
        } else {
            "live"
        }
    }
}

pub(super) fn leader(reader: &Reader<'_>) -> ReadResult<Leader> {
    reader.common()?;
    let response = reader.git(&["rev-parse", "--verify", "--quiet", LEADER_REF], None, 128)?;
    if response.code == Some(1) && response.data.is_empty() {
        return Ok(None);
    }
    let oid = response.success_text()?;
    if !digest(&oid, 40) && !digest(&oid, 64) {
        return Err(Problem::Record);
    }
    const LIMIT: usize = 16 * 1024;
    let size = reader
        .git(&["cat-file", "-s", &oid], None, 32)?
        .success_text()?
        .parse::<usize>()
        .map_err(|_| Problem::Record)?;
    if size > LIMIT {
        return Err(Problem::Limit);
    }
    let response = reader.git(&["cat-file", "blob", &oid], None, LIMIT)?;
    if response.code != Some(0) || response.data.len() != size {
        return Err(Problem::Git);
    }
    let record = object(&response.data)?;
    let holder = match record.get("leader") {
        Some(Value::Null) => None,
        Some(Value::String(name)) if id(name) => Some(name.clone()),
        _ => return Err(Problem::Record),
    };
    let epoch = record["epoch"]
        .as_u64()
        .filter(|number| *number > 0)
        .ok_or(Problem::Record)?;
    let pinned = time(&record, "pinned_at").ok_or(Problem::Record)?;
    let expires = time(&record, "expires_at").ok_or(Problem::Record)?;
    if expires < pinned {
        return Err(Problem::Record);
    }
    Ok(Some(Leader {
        holder,
        epoch,
        pinned,
        expires,
        oid,
    }))
}

pub(super) struct Request {
    pub(super) opened: Row,
    pub(super) last: Option<Row>,
    pub(super) acknowledged: Option<Row>,
}

impl Request {
    pub(super) fn status(&self) -> &'static str {
        match self.last.as_ref().and_then(|row| text(&row.value, "kind")) {
            Some("request-receive") => "received",
            Some("request-ack") => "acked",
            Some("request-resolve") => "resolved",
            Some("request-expire") => "expired",
            _ if self.opened.value["deadline_at"].is_null() => "untyped",
            _ => "sent",
        }
    }

    pub(super) fn decision(&self) -> bool {
        text(&self.opened.value, "reason") == Some("decision-request")
    }

    pub(super) fn ack(&self, reader: &Reader<'_>, root: &Path) -> Result<Option<bool>, Problem> {
        let Some(ack) = self.acknowledged.as_ref().map(|row| &row.value) else {
            return Ok(None);
        };
        let pinned = text(ack, "blob").ok_or(Problem::Record)?;
        if !digest(pinned, 40) {
            // coord-core.current_blob uses Git's SHA-1 blob identity.
            return Err(Problem::Record);
        }
        let Some(path) = text(&self.opened.value, "path") else {
            return Ok(None);
        };
        if !artifact_path(path) {
            return Err(Problem::Scope);
        }
        if text(ack, "session") != text(&self.opened.value, "to") {
            return Err(Problem::Binding);
        }
        let Some(bytes) = reader.read(root, path, DOCUMENT_LIMIT)? else {
            return Ok(None);
        };
        let hash = reader
            .git(
                &["hash-object", "--no-filters", "--stdin"],
                Some(bytes),
                128,
            )?
            .success_text()?;
        if !digest(&hash, 40) {
            return Err(Problem::Git);
        }
        Ok(Some(hash.eq_ignore_ascii_case(pinned)))
    }
}

pub(super) fn requests(reader: &Reader<'_>, root: &Path) -> ReadResult<BTreeMap<String, Request>> {
    let Some(rows) = reader.log(root, REQUESTS)? else {
        return Ok(None);
    };
    let mut requests = BTreeMap::new();
    for row in sorted(rows)? {
        let key = text(&row.value, "id")
            .filter(|s| id(s))
            .ok_or(Problem::Record)?;
        if text(&row.value, "session").is_none() {
            return Err(Problem::Record);
        }
        match text(&row.value, "kind") {
            Some("request-add") => {
                if !row.value["deadline_at"].is_null() && time(&row.value, "deadline_at").is_none()
                {
                    return Err(Problem::Record);
                }
                if requests
                    .insert(
                        key.to_owned(),
                        Request {
                            opened: row,
                            last: None,
                            acknowledged: None,
                        },
                    )
                    .is_some()
                {
                    return Err(Problem::Binding);
                }
            }
            Some("request-receive" | "request-ack" | "request-resolve" | "request-expire") => {
                let request = requests.get_mut(key).ok_or(Problem::Binding)?;
                if !matches!(request.status(), "resolved" | "expired") {
                    if text(&row.value, "kind") == Some("request-ack") {
                        request.acknowledged = Some(Row {
                            line: row.line,
                            value: row.value.clone(),
                        });
                    }
                    request.last = Some(row);
                }
            }
            _ => return Err(Problem::Record),
        }
    }
    Ok(Some(requests))
}

pub(super) fn ruling(
    reader: &Reader<'_>,
    root: &Path,
    key: &str,
    request: &Request,
) -> ReadResult<usize> {
    let Some(last) = request
        .last
        .as_ref()
        .filter(|_| request.decision() && request.status() == "resolved")
    else {
        return Ok(None);
    };
    let resolution = text(&last.value, "resolution").ok_or(Problem::Record)?;
    let Some(number) = resolution
        .strip_prefix("Ruling ")
        .and_then(|n| n.parse::<u16>().ok())
        .filter(|number| (1..=999).contains(number))
    else {
        return Ok(None);
    };
    let author = text(&last.value, "session").ok_or(Problem::Record)?;
    if text(&request.opened.value, "from") == Some(author)
        || text(&request.opened.value, "session") == Some(author)
    {
        return Err(Problem::Binding);
    }
    let Some(bytes) = reader.read(root, RULINGS, DOCUMENT_LIMIT)? else {
        return Ok(None);
    };
    let document = std::str::from_utf8(&bytes).map_err(|_| Problem::Record)?;
    let (mut heading, mut matched) = (None, None);
    let expected = format!("- request: {key} · ruled by: {author} · at: ");
    for (index, line) in document.lines().enumerate() {
        if let Some(line) = line
            .strip_prefix("### ")
            .or_else(|| line.strip_prefix("## "))
        {
            let defined = line
                .strip_prefix("Ruling ")
                .or_else(|| line.strip_prefix("R-"))
                .and_then(|line| line.split_whitespace().next())
                .and_then(|item| item.parse::<u16>().ok());
            heading = (defined == Some(number)).then_some(index + 1);
        } else if let Some(line_number) = heading
            && line.starts_with(&expected)
            && matched.replace(line_number).is_some()
        {
            return Err(Problem::Binding);
        }
    }
    Ok(matched)
}

pub(super) struct Run {
    pub(super) manifest: Value,
    pub(super) rows: Vec<Row>,
    pub(super) prepared_line: Option<usize>,
    pub(super) admission_epoch: Option<u64>,
    admission_index: Option<usize>,
}

impl Run {
    pub(super) fn owner(&self) -> &str {
        // Checked when reading the manifest.
        self.manifest["owner"].as_str().unwrap_or_default()
    }

    pub(super) fn workers(&self) -> impl Iterator<Item = &Value> {
        self.manifest["workers"].as_array().into_iter().flatten()
    }

    pub(super) fn worker_started(&self, session: &str) -> Option<&Row> {
        let admitted = self.admission_index?;
        let worker = self
            .workers()
            .find(|worker| text(worker, "session") == Some(session))?;
        let harness = text(worker, "harness")?;
        let mut starts = self.rows[admitted + 1..].iter().filter(|row| {
            text(&row.value, "state") == Some("worker_started")
                && text(&row.value, "worker") == Some(session)
        });
        let first = starts.next()?;
        (starts.next().is_none() && text(&first.value, "harness") == Some(harness)).then_some(first)
    }

    pub(super) fn worker_finished(&self, session: &str) -> Option<&Row> {
        let admitted = self.admission_index?;
        let mut outcomes = self.rows[admitted + 1..].iter().filter(|row| {
            text(&row.value, "state") == Some("worker_finished")
                && text(&row.value, "worker") == Some(session)
                && text(&row.value["result"], "session") == Some(session)
        });
        let result = outcomes.next()?;
        if outcomes.next().is_some() {
            None
        } else {
            Some(result)
        }
    }

    pub(super) fn worker_spawn(&self, session: &str) -> Option<&Row> {
        // worker_started precedes transport creation. Only a session-created
        // observation or a terminal receipt with a transport session binds the child.
        let start = self.worker_started(session)?;
        let later = self
            .rows
            .iter()
            .skip_while(|row| row.line != start.line)
            .skip(1);
        let finished = self.worker_finished(session);
        for row in later.filter(|row| text(&row.value, "worker") == Some(session)) {
            match text(&row.value, "state") {
                Some("progress")
                    if text(&row.value["observation"], "event") == Some("session_created") =>
                {
                    return Some(row);
                }
                Some("worker_finished") => {
                    return finished
                        .filter(|finish| finish.line == row.line)
                        .filter(|finish| {
                            text(&finish.value["result"]["transport"], "session_id").is_some()
                        });
                }
                _ => {}
            }
        }
        None
    }

    pub(super) fn terminal(&self) -> Option<&Row> {
        let admitted = self.admission_index?;
        let mut finished = self.rows[admitted + 1..].iter().filter(|row| {
            text(&row.value, "state") == Some("finished")
                && row.value["result"]["epoch"].as_u64() == self.admission_epoch
                && row.value["result"]["run_id"] == self.manifest["run_id"]
        });
        let first = finished.next()?;
        finished.next().is_none().then_some(first)
    }

    pub(super) fn admission_line(&self) -> Option<usize> {
        self.admission_index.map(|index| self.rows[index].line)
    }
}

pub(super) fn run(reader: &Reader<'_>, run_id: &str) -> ReadResult<Run> {
    if !id(run_id) {
        return Err(Problem::Scope);
    }
    let common = reader.common()?;
    let root = ledger_root(reader)?;
    let folder = format!("coord-runs/{run_id}");
    let prepared = reader.read(&common, &format!("{folder}/manifest.json"), DOCUMENT_LIMIT)?;
    let (manifest, raw) = match prepared {
        Some(raw) => (object(&raw)?, Some(raw)),
        None => match reader.doc(&common, &format!("{folder}/contract.json"))? {
            Some(contract) => (contract, None),
            None => return Ok(None),
        },
    };
    let is_prepared = raw.is_some();
    let schema = if is_prepared {
        "coord-prepared/1"
    } else {
        "coord-run/1"
    };
    if text(&manifest, "schema") != Some(schema) || text(&manifest, "run_id") != Some(run_id) {
        return Err(Problem::Binding);
    }
    let owner = text(&manifest, "owner")
        .filter(|s| id(s))
        .ok_or(Problem::Record)?;
    let workers = manifest["workers"]
        .as_array()
        .filter(|workers| (1..=8).contains(&workers.len()))
        .ok_or(Problem::Record)?;
    let mut identities = std::collections::BTreeSet::from([owner.to_ascii_lowercase()]);
    for worker in workers {
        let session = text(worker, "session")
            .filter(|s| id(s))
            .ok_or(Problem::Record)?;
        if !identities.insert(session.to_ascii_lowercase()) {
            return Err(Problem::Binding);
        }
    }
    let rows: Vec<_> = ledger(reader, &root, owner)?
        .unwrap_or_default()
        .into_iter()
        .filter(|row| {
            text(&row.value, "kind") == Some("runner") && text(&row.value, "run_id") == Some(run_id)
        })
        .collect();
    let mut prepared_index = None;
    if let Some(raw) = raw.as_deref() {
        let hash = format!(
            "{:x}",
            Sha256::digest(raw.strip_suffix(b"\n").unwrap_or(raw))
        );
        let mut candidates = rows
            .iter()
            .enumerate()
            .filter(|(_, row)| text(&row.value, "state") == Some("prepared"));
        let (index, candidate) = candidates.next().ok_or(Problem::Binding)?;
        if text(&candidate.value, "manifest_sha256") != Some(&hash)
            || text(&candidate.value, "base") != text(&manifest, "base")
            || candidates.next().is_some()
        {
            return Err(Problem::Binding);
        }
        prepared_index = Some(index);
    }
    let mut admission_epoch = None;
    let mut admission_index = None;
    if let Some(started) = reader.doc(&common, &format!("{folder}/started.json"))? {
        let epoch = started["epoch"]
            .as_u64()
            .filter(|epoch| *epoch > 0)
            .ok_or(Problem::Record)?;
        let hash = text(&started, "qualification_sha256")
            .filter(|hash| digest(hash, 64))
            .ok_or(Problem::Record)?;
        let mut admissions = rows
            .iter()
            .enumerate()
            .filter(|(_, row)| text(&row.value, "state") == Some("started"));
        let (index, admission) = admissions.next().ok_or(Problem::Binding)?;
        if prepared_index.is_none_or(|prepared| prepared >= index)
            || admission.value["epoch"].as_u64() != Some(epoch)
            || text(&started, "owner") != Some(owner)
            || text(&admission.value, "qualification_sha256") != Some(hash)
            || time(&started, "at")
                .is_none_or(|at| time(&admission.value, "at").is_none_or(|event_at| at > event_at))
            || admissions.next().is_some()
        {
            return Err(Problem::Binding);
        }
        admission_epoch = Some(epoch);
        admission_index = Some(index);
    } else if rows
        .iter()
        .any(|row| text(&row.value, "state") == Some("started"))
    {
        return Err(Problem::Binding);
    }
    let prepared_line = prepared_index.map(|index| rows[index].line);
    Ok(Some(Run {
        manifest,
        rows,
        prepared_line,
        admission_epoch,
        admission_index,
    }))
}

pub(super) fn artifact_path(value: &str) -> bool {
    relative(value)
        && !value.split('/').any(|part| {
            [".git", ".env", "credentials", "store.lock"]
                .iter()
                .any(|name| part.eq_ignore_ascii_case(name))
                || part.to_ascii_lowercase().starts_with(".env.")
        })
}
