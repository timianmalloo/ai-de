//! Saved navigation references, never drafts, grants or executable payloads.
use crate::{
    entries::{EntryKind, EntryStore},
    notebook::Notebook,
    review_artifacts::Review,
};
use aide_desktop::history::Stream;
use serde::{Deserialize, Serialize};
use std::io::{self, Write};

#[derive(Default)]
pub struct ActiveContext;
pub type Context = ActiveContext;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pin {
    version: u32,
    work: u64,
    // None is an explicit clear fact; history remains append-only.
    revision: Option<u64>,
    obligation: String,
    baseline: Option<String>,
    evidence: Option<(String, String)>,
    attempt: Option<u64>,
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, "CONTEXT_REFERENCE")
}
fn id(s: &str) -> io::Result<u64> {
    let n = s.parse::<u64>().map_err(|_| invalid())?;
    if n == 0 || n.to_string() != s {
        return Err(invalid());
    }
    Ok(n)
}

fn revision(entries: &EntryStore, work: u64, rev: u64) -> io::Result<()> {
    // A separate reader preserves the caller's unsaved selection and draft.
    Notebook::new().handle(entries, &format!("open {work} {rev}"), &mut io::sink())
}

fn attempt_available(entries: &EntryStore, attempt: u64) -> io::Result<bool> {
    // Match the comparison reader's private-state boundary. Only metadata is
    // probed; a marker, link or inability to establish absence withholds the ID.
    for directory in entries.workspace().ancestors() {
        match std::fs::symlink_metadata(directory.join("store.lock")) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            _ => return Ok(false),
        }
    }
    let facts = entries.history().read(Stream::Attempt)?;
    let prepared = facts.iter().any(|(seq, v)| {
        *seq == attempt && v["version"] == 2 && v["kind"] == "prepared" && v["has_context"] == false
    });
    let revoked = facts
        .iter()
        .any(|(_, v)| v["preview"].as_u64() == Some(attempt) && v["kind"] == "revoked");
    Ok(prepared && !revoked)
}

impl ActiveContext {
    pub fn new() -> Self {
        Self
    }

    pub fn handle(
        &mut self,
        entries: &EntryStore,
        active: Option<u64>,
        mut review: Option<&mut Review>,
        args: &str,
        out: &mut dyn Write,
    ) -> io::Result<()> {
        let fields: Vec<_> = args.split_whitespace().collect();
        if fields.as_slice() == ["help"] {
            return writeln!(
                out,
                "context pin REV BASELINE ATTEMPT\ncontext show\ncontext clear\ncontext help\nUse - for an omitted baseline or attempt. References restore no grants."
            );
        }
        if fields.as_slice() == ["show"] && active.is_none() {
            return Ok(());
        }
        let work = active.ok_or_else(invalid)?;
        let entry = entries
            .get(work)
            .filter(|e| e.kind == EntryKind::Work)
            .ok_or_else(invalid)?;
        let obligation = entry.obligation.as_deref().ok_or_else(invalid)?;
        match fields.as_slice() {
            ["pin", rev, baseline, attempt] => {
                let rev = id(rev)?;
                revision(entries, work, rev)?;
                let baseline = (*baseline != "-").then(|| baseline.to_string());
                let evidence = baseline
                    .as_deref()
                    .map(|b| {
                        review
                            .as_deref_mut()
                            .ok_or_else(invalid)?
                            .disposition_pin(entries.workspace(), b)
                    })
                    .transpose()?;
                let attempt = if *attempt == "-" {
                    None
                } else {
                    Some(id(attempt)?)
                };
                if let Some(a) = attempt {
                    if !attempt_available(entries, a)? {
                        return Err(invalid());
                    }
                }
                let pin = Pin {
                    version: 1,
                    work,
                    revision: Some(rev),
                    obligation: obligation.into(),
                    baseline,
                    evidence,
                    attempt,
                };
                entries
                    .history()
                    .append(Stream::Context, &serde_json::to_value(pin)?)?;
                writeln!(out, "Context pinned for work {work}.")
            }
            ["clear"] => {
                let pin = Pin {
                    version: 1,
                    work,
                    revision: None,
                    obligation: obligation.into(),
                    baseline: None,
                    evidence: None,
                    attempt: None,
                };
                entries
                    .history()
                    .append(Stream::Context, &serde_json::to_value(pin)?)?;
                writeln!(out, "Context cleared for work {work}.")
            }
            ["show"] => {
                let mut selected = None;
                for (_, value) in entries.history().read(Stream::Context)? {
                    let pin: Pin = serde_json::from_value(value).map_err(|_| invalid())?;
                    if pin.version != 1 {
                        return Err(invalid());
                    }
                    if pin.work == work {
                        selected = Some(pin);
                    }
                }
                let Some(pin) = selected else {
                    return Ok(());
                };
                let Some(rev) = pin.revision else {
                    return Ok(());
                };
                if pin.obligation != obligation || revision(entries, work, rev).is_err() {
                    return writeln!(out, "Context unavailable: saved work references changed.");
                }
                writeln!(
                    out,
                    "Context work {work}, revision {rev}. Grants are not restored."
                )?;
                if let Some(b) = pin.baseline {
                    let current = review
                        .as_deref_mut()
                        .and_then(|r| r.disposition_pin(entries.workspace(), &b).ok());
                    if current.is_some() && current == pin.evidence {
                        writeln!(out, "Baseline {b}.")?;
                    } else {
                        writeln!(out, "Baseline withheld: stale or inaccessible.")?;
                    }
                }
                if let Some(a) = pin.attempt {
                    if attempt_available(entries, a)? {
                        writeln!(out, "Attempt {a}.")?;
                    } else {
                        writeln!(out, "Attempt withheld: disclosure unavailable.")?;
                    }
                }
                Ok(())
            }
            _ => Err(invalid()),
        }
    }
}
