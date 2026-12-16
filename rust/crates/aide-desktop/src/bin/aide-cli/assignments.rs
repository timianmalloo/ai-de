//! The work entry and its exact review lineage share one journal append.
use crate::{
    entries::{Assignment, EntryKind, EntryStore},
    review_artifacts::Review,
};
use std::io::{self, Write};

pub(super) fn pin(
    review: &mut Review,
    entries: &EntryStore,
    source: u64,
    baseline: &str,
    report: &str,
) -> io::Result<Assignment> {
    if [baseline, report]
        .iter()
        .any(|s| aide_core::privacy::contains_sensitive(s.as_bytes()))
    {
        return Err(io::Error::other("ASSIGNMENT_PRIVATE"));
    }
    let p = review.packet_baseline(entries.workspace(), baseline, report)?;
    Ok(Assignment {
        source,
        baseline: p.baseline,
        report: p.report,
        base: p.base,
        head: p.head,
        manifest: p.manifest_sha256,
        packet: p.packet_sha256,
    })
}

pub fn handle(
    entries: &mut EntryStore,
    active: Option<(EntryKind, u64)>,
    review: Option<&mut Review>,
    args: &str,
    out: &mut dyn Write,
) -> io::Result<()> {
    let (kind, source) =
        active.ok_or_else(|| io::Error::other("Open an investigation or work item first."))?;
    let fields: Vec<_> = args.split_whitespace().collect();
    match fields.as_slice() {
        ["assign", id, baseline, report] => {
            let id = id
                .parse::<u64>()
                .ok()
                .filter(|n| *n > 0 && n.to_string() == *id)
                .ok_or_else(|| io::Error::other("ASSIGNMENT_ID"))?;
            let link = pin(
                review.ok_or_else(|| io::Error::other("Use --evidence DIR"))?,
                entries,
                source,
                baseline,
                report,
            )?;
            entries.assign(id, link)?;
            writeln!(
                out,
                "Review assignment {id} saved. Use work open {id} and review assignment. No remote action or acceptance."
            )
        }
        ["assignment"] if kind == EntryKind::Work => {
            let a = entries
                .get(source)
                .and_then(|e| e.assignment.as_ref())
                .ok_or_else(|| io::Error::other("No review assignment for this work."))?;
            let current = review
                .and_then(|r| pin(r, entries, a.source, &a.baseline, &a.report).ok())
                .as_ref()
                == Some(a);
            writeln!(
                out,
                "Review assignment {source} source={} base={} head={} baseline={} report={} manifest={} packet={}",
                a.source, a.base, a.head, a.baseline, a.report, a.manifest, a.packet
            )?;
            writeln!(
                out,
                "{}. Producer-declared base/head. No remote approval.",
                if current {
                    "Packet current"
                } else {
                    "Historical or unavailable. Acceptance blocked"
                }
            )
        }
        _ => Err(io::Error::other(
            "Use review assign ID BASELINE REPORT, or review assignment with assigned work open.",
        )),
    }
}
