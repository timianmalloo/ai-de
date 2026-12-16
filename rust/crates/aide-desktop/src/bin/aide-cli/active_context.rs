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

enum Association {
    Operator,
    Bound,
}

fn attempt_available(
    entries: &EntryStore,
    attempt: u64,
    work: u64,
    rev: u64,
) -> io::Result<Option<Association>> {
    // Match the comparison reader's private-state boundary. Only metadata is
    // probed; a marker, link or inability to establish absence withholds the ID.
    if aide_desktop::scan_scope::require_public_directory(entries.workspace()).is_err() {
        return Ok(None);
    }
    let facts = entries.history().read(Stream::Attempt)?;
    let prepared = facts.iter().find_map(|(seq, v)| {
        if *seq != attempt || v["has_context"] != false {
            return None;
        }
        if v["version"] == 2 && v["kind"] == "prepared" {
            Some(Association::Operator)
        } else if v["version"] == 3
            && v["kind"] == "prepared_revision"
            && v["entry"] == work
            && v["revision"] == rev
            && rev < attempt
        {
            Some(Association::Bound)
        } else {
            None
        }
    });
    let revoked = facts
        .iter()
        .any(|(_, v)| v["preview"].as_u64() == Some(attempt) && v["kind"] == "revoked");
    Ok(prepared.filter(|_| !revoked))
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
                if aide_core::privacy::contains_sensitive(baseline.as_bytes()) {
                    return Err(invalid());
                }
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
                    if attempt_available(entries, a, work, rev)?.is_none() {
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
                    if !aide_core::privacy::contains_sensitive(b.as_bytes())
                        && current.is_some()
                        && current == pin.evidence
                    {
                        writeln!(out, "Baseline {b}.")?;
                    } else {
                        writeln!(out, "Baseline withheld: stale or inaccessible.")?;
                    }
                }
                if let Some(a) = pin.attempt {
                    match attempt_available(entries, a, work, rev)? {
                        Some(Association::Bound) => writeln!(
                            out,
                            "Comparison {a}. Bound to revision {rev}. Preparation alone does not establish dispatch. See compare status {a} or review runs {a}."
                        )?,
                        Some(Association::Operator) => writeln!(
                            out,
                            "Comparison {a}. Operator association only. Originating revision unverified."
                        )?,
                        None => writeln!(out, "Attempt withheld: disclosure unavailable.")?,
                    }
                }
                Ok(())
            }
            _ => Err(invalid()),
        }
    }
}
#[cfg(test)]
mod tests {
    struct Scratch(std::path::PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn reopen_checks_evidence_and_revocation_without_restoring_authority() {
        let root = std::env::temp_dir().join(format!(
            "aide-context-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&root).unwrap();
        let _cleanup = Scratch(root.clone());

        for mode in ["pin", "private", "reopen", "revoked", "clear"] {
            scenario(&root, mode);
        }
    }
    use crate::entries::{EntryKind, EntryStore};
    use aide_desktop::history::Stream;
    use sha2::{Digest, Sha256};
    use std::{fs, path::Path};
    fn scenario(root: &Path, mode: &str) {
        let workspace = root.join("workspace");
        let evidence = root.join("evidence");
        if mode == "pin" {
            fs::create_dir(&workspace).unwrap();
            fs::create_dir(&evidence).unwrap();
            fs::write(workspace.join("scope.txt"), "original").unwrap();
            let hash = format!("{:x}", Sha256::digest(b"original"));
            let manifest = serde_json::json!({"version":1,"workspace":workspace.canonicalize().unwrap(),"baseline":"b1","files":[{"path":"scope.txt","sha256":hash}],"reports":[]});
            fs::write(evidence.join("b1.json"), manifest.to_string()).unwrap();
            let sentinel = "aide-sentinel-credential-v1";
            fs::write(
                evidence.join(format!("{sentinel}.json")),
                manifest.to_string().replace("b1", sentinel),
            )
            .unwrap();
        }
        let mut entries = EntryStore::open(&root.join("entries"), &workspace).unwrap();
        let mut review = crate::review_artifacts::Review::open(&workspace, &evidence).unwrap();
        let mut context = super::Context::new();
        let mut output = Vec::new();
        if mode == "pin" {
            entries
                .save(7, EntryKind::Work, "goal", Some("proof"))
                .unwrap();
            entries
                .save(8, EntryKind::Investigation, "question", None)
                .unwrap();
            let mut notebook = crate::notebook::Notebook::new();
            for cmd in ["new 7", "line saved", "save", "line draft remains"] {
                notebook.handle(&entries, cmd, &mut output).unwrap();
            }
            assert!(
                context
                    .handle(
                        &entries,
                        Some(7),
                        Some(&mut review),
                        "pin 3 aide-sentinel-credential-v1 -",
                        &mut output
                    )
                    .is_err()
            );
            assert!(entries.history().read(Stream::Context).unwrap().is_empty());
            let attempt = entries
                .history()
                .append(
                    Stream::Attempt,
                    &serde_json::json!({"version":2,"kind":"prepared","has_context":false}),
                )
                .unwrap();
            assert_eq!(attempt, 4);
            for (work, args) in [
                (7, "pin 99 - -"),
                (8, "pin 3 - -"),
                (99, "pin 3 - -"),
                (7, "pin 3 - 99"),
                (7, "pin 3 missing -"),
            ] {
                assert!(
                    context
                        .handle(&entries, Some(work), Some(&mut review), args, &mut output)
                        .is_err()
                );
            }
            context
                .handle(
                    &entries,
                    Some(7),
                    Some(&mut review),
                    "pin 3 b1 4",
                    &mut output,
                )
                .unwrap();
            output.clear();
            context
                .handle(&entries, None, None, "show", &mut output)
                .unwrap();
            assert!(output.is_empty());
            context
                .handle(&entries, Some(7), Some(&mut review), "show", &mut output)
                .unwrap();
            assert!(String::from_utf8_lossy(&output).contains("Baseline b1"));
            output.clear();
            notebook.handle(&entries, "show", &mut output).unwrap();
            assert!(String::from_utf8_lossy(&output).contains("draft remains"));
            let contexts = entries.history().read(Stream::Context).unwrap();
            assert_eq!(contexts.len(), 1);
            let durable = contexts[0].1.to_string();
            assert!(!durable.contains("draft remains"));
            assert!(!durable.contains("saved"));
            assert!(!durable.contains("grant"));
            assert!(!durable.contains("body"));
            let private = entries
                .history()
                .append(
                    Stream::Attempt,
                    &serde_json::json!({"version":2,"kind":"prepared","has_context":true}),
                )
                .unwrap();
            assert!(
                context
                    .handle(
                        &entries,
                        Some(7),
                        None,
                        &format!("pin 3 - {private}"),
                        &mut Vec::new()
                    )
                    .is_err()
            );
            notebook.handle(&entries, "save", &mut Vec::new()).unwrap();
            notebook.handle(&entries, "new 8", &mut Vec::new()).unwrap();
            notebook
                .handle(&entries, "line investigation", &mut Vec::new())
                .unwrap();
            notebook.handle(&entries, "save", &mut Vec::new()).unwrap();
            let foreign = entries
                .history()
                .read(Stream::Revision)
                .unwrap()
                .last()
                .unwrap()
                .0;
            assert!(
                context
                    .handle(
                        &entries,
                        Some(7),
                        None,
                        &format!("pin {foreign} - -"),
                        &mut Vec::new()
                    )
                    .is_err()
            );
            assert_eq!(entries.history().read(Stream::Context).unwrap().len(), 1);
        } else if mode == "private" {
            fs::write(workspace.join("store.lock"), "synthetic private marker").unwrap();
            context
                .handle(&entries, Some(7), Some(&mut review), "show", &mut output)
                .unwrap();
            let text = String::from_utf8_lossy(&output);
            assert!(text.contains("Attempt withheld"), "{text}");
            assert!(!text.contains("Comparison 4"));
            fs::remove_file(workspace.join("store.lock")).unwrap();
        } else if mode == "reopen" {
            context
                .handle(&entries, Some(7), Some(&mut review), "show", &mut output)
                .unwrap();
            let text = String::from_utf8_lossy(&output);
            for expected in [
                "work 7, revision 3",
                "Baseline b1",
                "Comparison 4",
                "Grants are not restored",
            ] {
                assert!(text.contains(expected), "{text}");
            }
            let mut denied = Vec::new();
            context
                .handle(&entries, Some(7), None, "show", &mut denied)
                .unwrap();
            assert!(String::from_utf8_lossy(&denied).contains("Baseline withheld"));
            assert!(!String::from_utf8_lossy(&denied).contains("Baseline b1"));
            fs::write(workspace.join("scope.txt"), "changed").unwrap();
            entries
                .history()
                .append(
                    Stream::Attempt,
                    &serde_json::json!({"version":2,"kind":"revoked","preview":4,"route":"left"}),
                )
                .unwrap();
        } else if mode == "revoked" {
            context
                .handle(&entries, Some(7), Some(&mut review), "show", &mut output)
                .unwrap();
            let text = String::from_utf8_lossy(&output);
            assert!(text.contains("Baseline withheld"));
            assert!(text.contains("Attempt withheld"));
            assert!(!text.contains("Baseline b1"));
            assert!(!text.contains("Comparison 4"));
            assert!(
                context
                    .handle(
                        &entries,
                        Some(7),
                        Some(&mut review),
                        "pin 3 b1 -",
                        &mut Vec::new()
                    )
                    .is_err()
            );
            assert!(
                context
                    .handle(&entries, Some(7), None, "pin 3 - 4", &mut Vec::new())
                    .is_err()
            );
            context
                .handle(&entries, Some(7), None, "clear", &mut Vec::new())
                .unwrap();
        } else {
            context
                .handle(&entries, Some(7), None, "show", &mut output)
                .unwrap();
            assert!(output.is_empty());
        }
    }
}
