//! Governed Work uses the notebook revision as its only editable intent.
use crate::{
    comparison::Comparison,
    entries::{Assignment, Entry, EntryKind, EntryStore},
    notebook::Notebook,
};
use aide_desktop::history::Stream;
use serde_json::Value;
use std::collections::BTreeSet;
use std::io::{self, Write};

const HELP: &str = "\
intent template                 Start an editable notebook for the active Work item.
intent prepare                  Prepare the current saved Work notebook for compare preview.
intent checklist [COMPARISON]   Show completion gaps and scoped comparison receipts.
Use work open ID, edit with notebook commands, and save before preparing.
Choose Deliverable: plan, change, bounded investigation, or review disposition.
Use - bullets after Done when for additional conditions; separate scope entries with semicolons.
Use Not in scope: none when there are no exclusions.
Compare preview displays the exact input and effective local limits. Grants are separate.
Use context pin to link exploratory evidence to a saved revision.
Use disposition help for local review decisions and acceptance.";

const DELIVERABLE: &str = "Deliverable";
const GOAL: &str = "Goal";
const DONE: &str = "Done when";
const EXCLUSIONS: &str = "Not in scope";
const SCOPE: &str = "Scope";

struct Intent<'a> {
    deliverable: &'a str,
    scope: &'a str,
    conditions: Vec<&'a str>,
}

pub fn handle(
    entries: &EntryStore,
    active: Option<(EntryKind, u64)>,
    notebook: &mut Notebook,
    comparison: &mut Comparison,
    args: &str,
    out: &mut dyn Write,
) -> io::Result<()> {
    let (verb, argument) = args
        .trim()
        .split_once(char::is_whitespace)
        .unwrap_or((args.trim(), ""));
    let argument = argument.trim();
    match (verb, argument) {
        ("" | "help", "") => writeln!(out, "{HELP}"),
        ("template", "") => template(entries, work(entries, active)?, notebook, out),
        ("prepare", "") => {
            let result = prepare(entries, active, notebook, comparison, out);
            if result.is_err() {
                comparison.disclosure_failed();
            }
            result
        }
        ("checklist", argument) => {
            let requested = if argument.is_empty() {
                None
            } else {
                Some(crate::positive_id(argument).map_err(|_| usage())?)
            };
            checklist(
                entries,
                work(entries, active)?,
                notebook,
                comparison,
                requested,
                out,
            )
        }
        _ => Err(usage()),
    }
}

fn work(entries: &EntryStore, active: Option<(EntryKind, u64)>) -> io::Result<&Entry> {
    active
        .filter(|(kind, _)| *kind == EntryKind::Work)
        .and_then(|(_, id)| entries.get(id))
        .filter(|entry| entry.kind == EntryKind::Work)
        .ok_or_else(|| input("INTENT_WORK_REQUIRED: use work open ID"))
}

fn template(
    entries: &EntryStore,
    entry: &Entry,
    notebook: &mut Notebook,
    out: &mut dyn Write,
) -> io::Result<()> {
    let (deliverable, exclusions, scope) = entry.assignment.as_ref().map_or_else(
        || ("", "", String::new()),
        |assignment| {
            (
                "review disposition",
                "implementation; merge; release",
                assignment_scope(assignment),
            )
        },
    );
    let body = format!(
        "{DELIVERABLE}: {deliverable}\n{GOAL}: {}\n{DONE}: {}\n{EXCLUSIONS}: {exclusions}\n{SCOPE}: {scope}",
        one_line(&entry.text),
        one_line(entry.obligation.as_deref().unwrap_or_default()),
    );
    // The existing editor checks credential patterns and size before accepting the body.
    notebook.handle(entries, &format!("new {}", entry.id), out)?;
    notebook.insert_suggestion(&body, out)?;
    for line in body.lines() {
        writeln!(out, "{}", crate::escape_terminal_controls(line.trim_end()))?;
    }
    writeln!(out, "Edit with notebook commands, then use notebook save.")
}

fn one_line(text: &str) -> String {
    text.lines().map(str::trim).collect::<Vec<_>>().join(" ")
}

fn assignment_scope(assignment: &Assignment) -> String {
    format!(
        "Baseline {} at {}..{}",
        assignment.baseline, assignment.base, assignment.head
    )
}

fn selected(notebook: &Notebook, work: u64) -> io::Result<((u64, u64), String)> {
    let origin = notebook
        .prepared_origin()
        .ok_or_else(|| input("INTENT_UNSAVED: save or open the active Work notebook first"))?;
    if origin.0 != work {
        return Err(input(
            "INTENT_WRONG_NOTEBOOK: open the notebook for the active Work item",
        ));
    }
    Ok((origin, notebook.prepared()?))
}

fn prepare(
    entries: &EntryStore,
    active: Option<(EntryKind, u64)>,
    notebook: &Notebook,
    comparison: &mut Comparison,
    out: &mut dyn Write,
) -> io::Result<()> {
    let entry = work(entries, active)?;
    let (origin, text) = selected(notebook, entry.id)?;
    if !Notebook::current(entries, origin.0, origin.1) {
        return Err(input(
            "INTENT_STALE: open the current revision or save a new revision from a branch",
        ));
    }
    let intent = validate(&text, entry)?;
    if intent.deliverable == "review-decision" {
        return Err(input(
            "INTENT_DISPOSITION: use disposition help for local review decisions",
        ));
    }
    writeln!(
        out,
        "Deliverable: {}. Scope: {}. Use compare preview to inspect exact input and local limits.",
        intent.deliverable,
        crate::escape_terminal_controls(intent.scope),
    )?;
    comparison.prepare_revision(origin, None, &text, out)
}

fn validate<'a>(body: &'a str, entry: &Entry) -> io::Result<Intent<'a>> {
    let mut deliverable = None;
    let mut scope = None;
    let mut goal = None;
    let mut exclusions = None;
    let mut done = None;
    let mut bullets = Vec::new();
    let mut in_conditions = false;
    for (index, line) in body.lines().enumerate() {
        let line = line.trim();
        if in_conditions && let Some(point) = line.strip_prefix("- ") {
            bullets.push(point.trim());
            continue;
        }
        in_conditions = false;
        let Some((field, value)) = line.split_once(':') else {
            continue;
        };
        let field = field.trim();
        let slot = match field {
            DELIVERABLE => &mut deliverable,
            GOAL => &mut goal,
            DONE => {
                in_conditions = true;
                &mut done
            }
            EXCLUSIONS => &mut exclusions,
            SCOPE => &mut scope,
            _ => continue,
        };
        if slot.replace(value.trim()).is_some() {
            return Err(input(format!(
                "INTENT_CONFLICT: {field} at line {} repeats an earlier field; keep one",
                index + 1
            )));
        }
    }
    let deliverable = match deliverable {
        Some(
            value @ ("plan"
            | "change"
            | "bounded investigation"
            | "review disposition"
            | "review-decision"),
        ) => value,
        _ => {
            return Err(input(
                "INTENT_FIELD: Deliverable must be plan, change, bounded investigation, or review disposition",
            ));
        }
    };
    required(goal, GOAL, "state the requested outcome")?;
    let done = done
        .ok_or_else(|| input("INTENT_FIELD: Done when needs an observable completion condition"))?;
    let conditions: Vec<_> = std::iter::once(done)
        .chain(bullets)
        .filter(|point| !point.is_empty())
        .collect();
    if conditions.is_empty() {
        return Err(input(
            "INTENT_FIELD: Done when needs an observable completion condition",
        ));
    }
    let exclusions = required(exclusions, EXCLUSIONS, "list exclusions or enter none")?;
    let scope = required(scope, SCOPE, "name the selected scope")?;
    let mut included = scope.split(';').map(str::trim);
    if included
        .clone()
        .any(|item| item.is_empty() || item.eq_ignore_ascii_case("none"))
    {
        return Err(input(
            "INTENT_FIELD: Scope needs a name for every included item",
        ));
    }
    let excluded: BTreeSet<_> = exclusions
        .split(';')
        .map(|item| item.trim().to_lowercase())
        .collect();
    if excluded.contains("") || (excluded.contains("none") && excluded.len() > 1) {
        return Err(input(
            "INTENT_CONFLICT: Not in scope must list exclusions or say none",
        ));
    }
    if included
        .clone()
        .any(|item| excluded.contains(&item.to_lowercase()))
    {
        return Err(input(
            "INTENT_CONFLICT: Scope contains an excluded item; edit Scope or Not in scope",
        ));
    }
    if let Some(assignment) = &entry.assignment
        && deliverable != "review-decision"
    {
        let pin = assignment_scope(assignment);
        if deliverable != "review disposition" || !included.any(|item| item == pin) {
            return Err(input(
                "INTENT_CONFLICT: review assignments require review disposition and the pinned baseline in Scope",
            ));
        }
    }
    Ok(Intent {
        deliverable,
        scope,
        conditions,
    })
}

fn required<'a>(field: Option<&'a str>, name: &str, correction: &str) -> io::Result<&'a str> {
    field
        .filter(|value| !value.is_empty())
        .ok_or_else(|| input(format!("INTENT_FIELD: {name}: {correction}")))
}

fn checklist(
    entries: &EntryStore,
    entry: &Entry,
    notebook: &Notebook,
    comparison: &mut Comparison,
    requested: Option<u64>,
    out: &mut dyn Write,
) -> io::Result<()> {
    let ((work, revision), text) = selected(notebook, entry.id)?;
    let intent = validate(&text, entry)?;
    let current = Notebook::current(entries, work, revision);
    let state = if current { "current" } else { "historical" };
    writeln!(
        out,
        "Work {work} revision {revision} | {} | {state}",
        intent.deliverable
    )?;
    if let Some(obligation) = &entry.obligation {
        let obligation = one_line(obligation);
        if !intent.conditions.contains(&obligation.as_str()) {
            writeln!(
                out,
                "Gap: {} (Work obligation)",
                crate::escape_terminal_controls(&obligation)
            )?;
        }
    }
    for condition in intent.conditions {
        writeln!(out, "Gap: {}", crate::escape_terminal_controls(condition))?;
    }
    writeln!(out, "Work acceptance requires an explicit decision.")?;
    if intent.deliverable == "review-decision" {
        return writeln!(
            out,
            "See disposition help for the authoritative local decision."
        );
    }
    writeln!(
        out,
        "Comparison receipts describe route execution. Obligation evidence requires separate review."
    )?;
    // Sync first so that a receipt available on this command can be selected.
    comparison.sync_history()?;
    let facts = entries.history().read(Stream::Attempt)?;
    let Some((id, source_revision)) = evidence(&facts, work, revision, requested) else {
        return writeln!(
            out,
            "Comparison evidence: none available for this selection."
        );
    };
    let evidence_state = if source_revision == revision && current {
        "current"
    } else {
        "historical"
    };
    // The existing history reader owns journal validation, live state and
    // disclosure. Its heading is only emitted for a disclosed record.
    let mut receipt = Vec::new();
    comparison.handle(&format!("history {id}"), &mut receipt)?;
    if receipt.starts_with(format!("Comparison {id}. ").as_bytes()) {
        writeln!(out, "Preparation currentness: {evidence_state}.")?;
        // The history reader has authorized the selection and validated its
        // transition order. An intent alone still has an unknown outcome.
        let mut attempted = false;
        let mut observed = false;
        let mut matched = false;
        for (_, fact) in facts
            .iter()
            .filter(|(_, f)| f["preview"].as_u64() == Some(id))
        {
            match fact["kind"].as_str() {
                Some("intent") => attempted = true,
                Some("observed") => {
                    observed = true;
                    let receipt = &fact["receipt"];
                    matched |= receipt["outcome"] == "completed"
                        && receipt["input_digest"] == "matches"
                        && receipt["model"] == "matches";
                }
                _ => {}
            }
        }
        if !attempted {
            writeln!(out, "No dispatch attempt recorded.")?;
        } else if !observed {
            writeln!(out, "Dispatch intent recorded. No observed result.")?;
        } else if matched {
            writeln!(out, "Attempt evidence currentness: {evidence_state}.")?;
            writeln!(
                out,
                "At least one route reported matching input and model. See individual outcomes below."
            )?;
        } else {
            writeln!(
                out,
                "Attempt observed. No matching completed route established."
            )?;
        }
    }
    out.write_all(&receipt)
}

/// Find a history reference by origin only. The comparison history reader
/// validates the journal and decides whether it can disclose the receipt.
fn evidence(
    facts: &[(u64, Value)],
    work: u64,
    revision: u64,
    requested: Option<u64>,
) -> Option<(u64, u64)> {
    let mut attempted = BTreeSet::new();
    let mut fallback = None;
    for (seq, fact) in facts.iter().rev() {
        match fact["kind"].as_str() {
            Some("intent") => {
                if let Some(preview) = fact["preview"].as_u64() {
                    attempted.insert(preview);
                }
            }
            Some("prepared_revision" | "related") if fact["version"] == 3 => {
                if requested.is_some_and(|id| id != *seq) {
                    continue;
                }
                let (owner, source) = if fact["kind"] == "prepared_revision" {
                    (&fact["entry"], &fact["revision"])
                } else {
                    (&fact["origin"][0], &fact["origin"][1])
                };
                let Some(source) = source
                    .as_u64()
                    .filter(|source| *source > 0 && *source < *seq)
                else {
                    continue;
                };
                if owner.as_u64() != Some(work) || (requested.is_none() && source != revision) {
                    continue;
                }
                if requested.is_some() || attempted.contains(seq) {
                    return Some((*seq, source));
                }
                fallback.get_or_insert((*seq, source));
            }
            _ => {}
        }
    }
    fallback
}

fn usage() -> io::Error {
    input("INTENT_USAGE: see intent help")
}

fn input(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}
