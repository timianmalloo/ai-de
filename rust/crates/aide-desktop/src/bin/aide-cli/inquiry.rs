//! Local investigation facts. One row is one deliberate operator observation.
//! Global journal IDs are identities; all revisions and conclusions remain facts.
//! No model, command execution, intent revision or permission grant lives here.
use super::entries::{EntryKind, EntryStore};
use aide_desktop::{history::Stream, scan_scope};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Read, Write},
    path::{Component, Path},
};

const HELP: &str = "inquiry ask SCOPE | QUESTION\ninquiry ask-from CITATION | QUESTION\ninquiry cite QUESTION PATH START END\ninquiry source CITATION\ninquiry finding QUESTION CITATION | STATEMENT\ninquiry challenge FINDING | COUNTER-EVIDENCE OR QUESTION\ninquiry uncertainty QUESTION | OPEN QUESTION\ninquiry conclude answered|bounded-partial|unresolved | REASON\ninquiry attach INVESTIGATION FINDING\ninquiry show\nStatements and conclusions are operator-authored, not verified answers. No dispatch.\nUnavailable evidence: retain the question, narrow scope or cite an available local file.";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Event {
    version: u8,
    investigation: u64,
    action: Action,
}
#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", deny_unknown_fields)]
enum Action {
    Ask {
        scope: String,
        text: String,
        from: Option<u64>,
    },
    Cite {
        question: u64,
        path: String,
        start: usize,
        end: usize,
        sha256: String,
    },
    Finding {
        question: u64,
        citation: u64,
        text: String,
    },
    Challenge {
        finding: u64,
        text: String,
    },
    Uncertainty {
        question: u64,
        text: String,
    },
    Conclusion {
        status: String,
        reason: String,
    },
    Attachment {
        work: u64,
        finding: u64,
    },
}
fn invalid(code: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, code)
}
fn id(text: &str) -> io::Result<u64> {
    let n = text
        .parse::<u64>()
        .map_err(|_| invalid("INQUIRY_REFERENCE"))?;
    if n == 0 || n.to_string() != text {
        return Err(invalid("INQUIRY_REFERENCE"));
    }
    Ok(n)
}
fn text(s: &str) -> io::Result<String> {
    if aide_core::privacy::contains_sensitive(s.as_bytes()) {
        return Err(invalid("INQUIRY_SENSITIVE"));
    }
    if s.trim().is_empty() || s.len() > 64 * 1024 {
        return Err(invalid("INQUIRY_TEXT"));
    }
    Ok(s.to_owned())
}
fn fields(s: &str) -> io::Result<(&str, String)> {
    let (a, b) = s.split_once('|').ok_or_else(|| invalid("INQUIRY_FIELDS"))?;
    Ok((a.trim(), text(b.trim())?))
}
fn public(entries: &EntryStore) -> io::Result<()> {
    scan_scope::require_public_directory(entries.workspace())
        .map_err(|_| invalid("INQUIRY_PRIVATE"))
}
fn lookup(events: &[(u64, Event)], investigation: u64, seq: u64) -> io::Result<&Action> {
    events
        .iter()
        .find(|(n, e)| *n == seq && e.investigation == investigation)
        .map(|(_, e)| &e.action)
        .ok_or_else(|| invalid("INQUIRY_REFERENCE"))
}
fn validate(entries: &EntryStore, old: &[(u64, Event)], e: &Event) -> io::Result<()> {
    if e.version != 1
        || !entries
            .get(e.investigation)
            .is_some_and(|e| e.kind == EntryKind::Investigation)
    {
        return Err(invalid("INQUIRY_RECORD"));
    }
    let get = |n| lookup(old, e.investigation, n);
    let question = |n| match get(n)? {
        Action::Ask { .. } => Ok(()),
        _ => Err(invalid("INQUIRY_REFERENCE")),
    };
    let finding = |n| match get(n)? {
        Action::Finding { .. } => Ok(()),
        _ => Err(invalid("INQUIRY_REFERENCE")),
    };
    match &e.action {
        Action::Ask {
            scope,
            text: body,
            from,
        } => {
            text(scope)?;
            text(body)?;
            if let Some(n) = from {
                if !matches!(get(*n)?, Action::Cite { .. }) {
                    return Err(invalid("INQUIRY_REFERENCE"));
                }
            }
        }
        Action::Cite {
            question: q,
            path,
            start,
            end,
            sha256,
        } => {
            question(*q)?;
            relative(path)?;
            if *start == 0
                || end < start
                || sha256.len() != 64
                || !sha256.bytes().all(|c| c.is_ascii_hexdigit())
            {
                return Err(invalid("INQUIRY_RECORD"));
            }
        }
        Action::Finding {
            question: q,
            citation,
            text: body,
        } => {
            question(*q)?;
            text(body)?;
            if !matches!(get(*citation)?, Action::Cite { question, .. } if question == q) {
                return Err(invalid("INQUIRY_REFERENCE"));
            }
        }
        Action::Challenge {
            finding: n,
            text: body,
        } => {
            finding(*n)?;
            text(body)?;
        }
        Action::Uncertainty {
            question: q,
            text: body,
        } => {
            question(*q)?;
            text(body)?;
        }
        Action::Conclusion { status, reason } => {
            text(reason)?;
            if !["answered", "bounded-partial", "unresolved"].contains(&status.as_str())
                || !old.iter().any(|(_, o)| {
                    o.investigation == e.investigation && matches!(o.action, Action::Ask { .. })
                })
            {
                return Err(invalid("INQUIRY_CONCLUSION"));
            }
            // Answered is an explicit operator disposition, not evidence of resolved uncertainties.
            if status == "answered"
                && !old.iter().any(|(_, o)| {
                    o.investigation == e.investigation && matches!(o.action, Action::Finding { .. })
                })
            {
                return Err(invalid("INQUIRY_CONCLUSION"));
            }
        }
        Action::Attachment { work, finding: n } => {
            finding(*n)?;
            if !entries
                .get(*work)
                .is_some_and(|e| e.kind == EntryKind::Work)
            {
                return Err(invalid("INQUIRY_PURPOSE"));
            }
        }
    }
    Ok(())
}
fn relative(path: &str) -> io::Result<()> {
    if aide_core::privacy::contains_sensitive(path.as_bytes()) {
        return Err(invalid("INQUIRY_SENSITIVE"));
    }
    if path.is_empty()
        || !Path::new(path)
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
    {
        return Err(invalid("INQUIRY_PATH"));
    }
    Ok(())
}
fn source(entries: &EntryStore, path: &str) -> io::Result<String> {
    public(entries)?;
    relative(path)?;
    let mut full = entries.workspace().to_path_buf();
    let mut holds = Vec::new();
    for part in Path::new(path).components() {
        scan_scope::require_public_directory(&full).map_err(|_| invalid("INQUIRY_PRIVATE"))?;
        holds.push(scan_scope::hold_directory(&full)?);
        full.push(part);
    }
    if scan_scope::is_link(&fs::symlink_metadata(&full)?) {
        return Err(invalid("INQUIRY_PATH"));
    }
    #[cfg(windows)]
    let file = scan_scope::windows_open().read(true).open(&full)?;
    #[cfg(not(windows))]
    let file = fs::File::open(&full)?;
    if !file.metadata()?.is_file() || scan_scope::is_link(&file.metadata()?) {
        return Err(invalid("INQUIRY_PATH"));
    }
    let mut bytes = Vec::new();
    file.take(1024 * 1024 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > 1024 * 1024 {
        return Err(invalid("INQUIRY_SOURCE_LIMIT"));
    }
    if aide_core::privacy::contains_sensitive(&bytes) {
        return Err(invalid("INQUIRY_SENSITIVE"));
    }
    String::from_utf8(bytes).map_err(|_| invalid("INQUIRY_SOURCE_UTF8"))
}
fn hash(body: &str) -> String {
    format!("{:x}", Sha256::digest(body.as_bytes()))
}
fn safe(body: &str) -> String {
    body.chars()
        .flat_map(|c| {
            if c.is_control() {
                c.escape_default().collect::<Vec<_>>()
            } else {
                vec![c]
            }
        })
        .collect()
}

pub fn handle(
    entries: &EntryStore,
    active: Option<(EntryKind, u64)>,
    args: &str,
    out: &mut dyn Write,
) -> io::Result<()> {
    let (verb, rest) = args.trim().split_once(' ').unwrap_or((args.trim(), ""));
    if verb == "help" || verb.is_empty() {
        return writeln!(out, "{HELP}");
    }
    public(entries)?;
    let (kind, owner) = active.ok_or_else(|| invalid("INQUIRY_PURPOSE"))?;
    if !entries.get(owner).is_some_and(|e| e.kind == kind) {
        return Err(invalid("INQUIRY_PURPOSE"));
    }
    let mut events = Vec::new();
    for (seq, value) in entries.history().read(Stream::Inquiry)? {
        let event: Event = serde_json::from_value(value).map_err(|_| invalid("INQUIRY_RECORD"))?;
        validate(entries, &events, &event)?;
        events.push((seq, event));
    }
    // Retained statements inherit their evidence's disclosure boundary. Check
    // before writing any bytes, including work-side attachments and follow-ups.
    let mut visible = vec![owner];
    if kind == EntryKind::Work {
        visible = events
            .iter()
            .filter_map(|(_, e)| match e.action {
                Action::Attachment { work, .. } if work == owner => Some(e.investigation),
                _ => None,
            })
            .collect();
        if verb == "attach" {
            if let Some(n) = rest.split_whitespace().next() {
                visible.push(id(n)?);
            }
        }
    }
    // Reauthorize each distinct cited file, not just its containing directory.
    let mut checked = std::collections::BTreeSet::new();
    for (_, e) in &events {
        if visible.contains(&e.investigation) {
            if let Action::Cite { path, .. } = &e.action {
                if !checked.insert(path) {
                    continue;
                }
                if checked.len() > 128 {
                    return Err(invalid("INQUIRY_SCOPE_LIMIT"));
                }
                let full = entries.workspace().join(path);
                let parent = full.parent().ok_or_else(|| invalid("INQUIRY_PATH"))?;
                scan_scope::require_public_directory(parent)
                    .map_err(|_| invalid("INQUIRY_PRIVATE"))?;
                source(entries, path).map_err(|e| {
                    if e.to_string() == "INQUIRY_SENSITIVE" {
                        e
                    } else {
                        invalid("INQUIRY_SOURCE_UNAVAILABLE")
                    }
                })?;
            }
        }
    }
    if verb == "show" && rest.is_empty() {
        writeln!(
            out,
            "Purpose: {} {owner}. Operator statements; open questions remain open.",
            if kind == EntryKind::Work {
                "work"
            } else {
                "investigation"
            }
        )?;
        for (seq, e) in &events {
            if (kind == EntryKind::Investigation && e.investigation == owner)
                || (kind == EntryKind::Work
                    && matches!(e.action, Action::Attachment { work, .. } if work == owner))
            {
                writeln!(out, "event {seq}: {}", safe(&serde_json::to_string(e)?))?;
                if let Action::Attachment { finding, .. } = e.action {
                    writeln!(
                        out,
                        "attached from investigation {}: {}",
                        e.investigation,
                        safe(&serde_json::to_string(lookup(
                            &events,
                            e.investigation,
                            finding
                        )?)?)
                    )?;
                }
            }
        }
        return Ok(());
    }
    if verb == "source" && kind == EntryKind::Investigation {
        if let Action::Cite {
            path,
            start,
            end,
            sha256,
            ..
        } = lookup(&events, owner, id(rest)?)?
        {
            let body = source(entries, path)?;
            if hash(&body) != *sha256 {
                return Err(invalid("INQUIRY_SOURCE_CHANGED"));
            }
            writeln!(
                out,
                "Source {} lines {start}..{end} sha256 {sha256}",
                safe(path)
            )?;
            for line in body.lines().skip(start - 1).take(end - start + 1) {
                writeln!(out, "{}", safe(line))?;
            }
            return Ok(());
        }
        return Err(invalid("INQUIRY_REFERENCE"));
    }
    let mut investigation = owner;
    let action = if verb == "attach" && kind == EntryKind::Work {
        let f: Vec<_> = rest.split_whitespace().collect();
        if f.len() != 2 {
            return Err(invalid("INQUIRY_FIELDS"));
        }
        investigation = id(f[0])?;
        Action::Attachment {
            work: owner,
            finding: id(f[1])?,
        }
    } else {
        if kind != EntryKind::Investigation {
            return Err(invalid("INQUIRY_PURPOSE"));
        }
        match verb {
            "ask" => {
                let (scope, body) = fields(rest)?;
                Action::Ask {
                    scope: text(scope)?,
                    text: body,
                    from: None,
                }
            }
            "ask-from" => {
                let (n, body) = fields(rest)?;
                let n = id(n)?;
                let Action::Cite { path, .. } = lookup(&events, owner, n)? else {
                    return Err(invalid("INQUIRY_REFERENCE"));
                };
                Action::Ask {
                    scope: path.clone(),
                    text: body,
                    from: Some(n),
                }
            }
            "cite" => {
                let f: Vec<_> = rest.split_whitespace().collect();
                if f.len() != 4 {
                    return Err(invalid("INQUIRY_FIELDS"));
                }
                let question = id(f[0])?;
                let start = usize::try_from(id(f[2])?).map_err(|_| invalid("INQUIRY_RANGE"))?;
                let end = usize::try_from(id(f[3])?).map_err(|_| invalid("INQUIRY_RANGE"))?;
                let body = source(entries, f[1])?;
                if end < start || end > body.lines().count() {
                    return Err(invalid("INQUIRY_RANGE"));
                }
                Action::Cite {
                    question,
                    path: f[1].into(),
                    start,
                    end,
                    sha256: hash(&body),
                }
            }
            "finding" => {
                let (refs, body) = fields(rest)?;
                let f: Vec<_> = refs.split_whitespace().collect();
                if f.len() != 2 {
                    return Err(invalid("INQUIRY_FIELDS"));
                }
                Action::Finding {
                    question: id(f[0])?,
                    citation: id(f[1])?,
                    text: body,
                }
            }
            "challenge" => {
                let (n, body) = fields(rest)?;
                Action::Challenge {
                    finding: id(n)?,
                    text: body,
                }
            }
            "uncertainty" => {
                let (n, body) = fields(rest)?;
                Action::Uncertainty {
                    question: id(n)?,
                    text: body,
                }
            }
            "conclude" => {
                let (status, reason) = fields(rest)?;
                Action::Conclusion {
                    status: status.into(),
                    reason,
                }
            }
            _ => return Err(invalid("INQUIRY_COMMAND")),
        }
    };
    let event = Event {
        version: 1,
        investigation,
        action,
    };
    validate(entries, &events, &event)?;
    let attached = matches!(event.action, Action::Attachment { .. });
    let seq = entries
        .history()
        .append(Stream::Inquiry, &serde_json::to_value(event)?)?;
    writeln!(
        out,
        "Inquiry event {seq} {}.",
        if attached { "attached" } else { "saved" }
    )
}
