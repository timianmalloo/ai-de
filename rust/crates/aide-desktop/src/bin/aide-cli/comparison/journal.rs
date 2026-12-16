//! The prepared fact's global sequence identifies one comparison. Its left and
//! right slots identify independent attempts. Version 2 records whether live
//! context must be checked for disclosure. Version 1 did not record context
//! presence, so reopened version 1 comparisons require that check as well.
//!
//! Facts contain no user- or receiver-controlled text. Reported names and
//! digests are reduced to match evidence: their values can carry credentials,
//! and the payload digest can reveal low-entropy private input. Only observed
//! measurements are written. The fold never reconstructs a grant or payload.

use aide_desktop::history::{History, Stream};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::io::{self, Write};
use std::rc::Rc;

const LEGACY_VERSION: u64 = 1;
const VERSION: u64 = 2;
const LINKED_VERSION: u64 = 3;

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Slot {
    Left,
    Right,
}

impl Slot {
    pub(super) const BOTH: [Self; 2] = [Self::Left, Self::Right];

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Outcome {
    Completed,
    Contradicted,
    Unknown,
    Stopped,
}

impl Outcome {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Completed => "completed",
            Self::Contradicted => "contradicted",
            Self::Unknown => "unknown",
            Self::Stopped => "stopped",
        }
    }
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Evidence {
    Matches,
    Differs,
    Unobserved,
}

impl Evidence {
    pub(super) fn compare(matches: Option<bool>) -> Self {
        match matches {
            Some(true) => Self::Matches,
            Some(false) => Self::Differs,
            None => Self::Unobserved,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Matches => "matches",
            Self::Differs => "differs",
            Self::Unobserved => "not recorded",
        }
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Observation {
    pub(super) outcome: Outcome,
    pub(super) elapsed_ms: Option<u64>,
    pub(super) stdin_bytes: Option<u32>,
    pub(super) output_bytes: Option<u32>,
    pub(super) model: Evidence,
    pub(super) input_digest: Evidence,
    pub(super) model_digest: Evidence,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Link {
    pub(super) parent: u64,
    pub(super) slot: Slot,
    pub(super) retry: bool,
}

impl Link {
    pub(super) fn show(self, out: &mut dyn Write) -> io::Result<()> {
        writeln!(
            out,
            "{} {} {}. Fresh grant required. Earlier effects may persist.",
            if self.retry {
                "Retry of"
            } else {
                "Queued after"
            },
            self.parent,
            self.slot.name()
        )
    }
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Fact {
    Related {
        range: Option<[usize; 2]>,
        has_context: bool,
        origin: Option<(u64, u64)>,
        link: Link,
    },
    PreparedRevision {
        range: Option<[usize; 2]>,
        has_context: bool,
        entry: u64,
        revision: u64,
    },
    Prepared {
        has_context: bool,
    },
    Intent {
        preview: u64,
        route: Slot,
    },
    Revoked {
        preview: u64,
        route: Slot,
    },
    StopRequested {
        preview: u64,
        route: Slot,
    },
    Observed {
        preview: u64,
        route: Slot,
        receipt: Observation,
    },
}

pub(super) struct Run {
    range: Option<[usize; 2]>,
    link: Option<Link>,
    origin: Option<(u64, u64)>,
    pub(super) requires_live_context: bool,
    left: Route,
    right: Route,
}

#[derive(Default)]
enum Route {
    #[default]
    Unattempted,
    Revoked,
    Intent,
    StopRequested,
    Observed {
        receipt: Observation,
        stop_requested: bool,
    },
}

impl Run {
    fn new(requires_live_context: bool) -> Self {
        Self {
            origin: None,
            range: None,
            link: None,
            requires_live_context,
            left: Route::default(),
            right: Route::default(),
        }
    }

    pub(super) fn show(&self, id: u64, active: [bool; 2], out: &mut dyn Write) -> io::Result<()> {
        writeln!(
            out,
            "Comparison {id}. Provider qualification: unestablished."
        )?;
        if let Some(link) = self.link {
            link.show(out)?;
        }
        if let Some([start, end]) = self.range {
            writeln!(out, "Selected UTF-8 bytes {start}..{end} (end exclusive).")?;
        }
        if let Some((entry, revision)) = self.origin {
            writeln!(out, "Origin entry {entry} revision {revision}.")?;
        }
        for ((slot, route), active) in Slot::BOTH
            .into_iter()
            .zip([&self.left, &self.right])
            .zip(active)
        {
            let state = match route {
                Route::Unattempted => "not attempted",
                Route::Revoked => "revoked",
                Route::Intent if active => "running",
                Route::StopRequested if active => "stop requested",
                Route::Intent | Route::StopRequested => "unknown",
                Route::Observed { receipt, .. } => receipt.outcome.label(),
            };
            writeln!(out, "  {} {state}", slot.name())?;
            match route {
                Route::StopRequested if !active => {
                    writeln!(out, "    Stop requested; acknowledgment not recorded.")?;
                }
                Route::Observed {
                    receipt,
                    stop_requested,
                } => {
                    if matches!(receipt.outcome, Outcome::Stopped) {
                        writeln!(
                            out,
                            "    Owned process exit observed; downstream outcome unknown."
                        )?;
                    } else if *stop_requested {
                        writeln!(out, "    Stop requested; acknowledgment not recorded.")?;
                    }
                    writeln!(
                        out,
                        "    elapsed_ms={} stdin_bytes={} output_bytes_retained={}",
                        measured(receipt.elapsed_ms),
                        measured(receipt.stdin_bytes),
                        measured(receipt.output_bytes)
                    )?;
                    writeln!(
                        out,
                        "    receiver report: model={} input_sha256={} model_sha256={}",
                        receipt.model.label(),
                        receipt.input_digest.label(),
                        receipt.model_digest.label()
                    )?;
                }
                _ => {}
            }
        }
        Ok(())
    }
}

fn measured(value: Option<impl ToString>) -> String {
    value.map_or_else(|| "not recorded".into(), |value| value.to_string())
}

pub(super) struct Journal {
    log: Rc<dyn History>,
    last: u64,
    failed: bool,
}

impl Journal {
    pub(super) fn new(log: Rc<dyn History>) -> Self {
        Self {
            log,
            last: 0,
            failed: false,
        }
    }

    pub(super) fn disable(&mut self) {
        self.failed = true;
    }

    pub(super) fn failed(&self) -> bool {
        self.failed
    }

    pub(super) fn read(&mut self) -> io::Result<BTreeMap<u64, Run>> {
        let result = self.load();
        self.failed |= result.is_err();
        result
    }

    fn load(&mut self) -> io::Result<BTreeMap<u64, Run>> {
        let mut previews = BTreeMap::<u64, Run>::new();
        let mut last = 0;
        for (sequence, mut value) in self.log.read(Stream::Attempt)? {
            if sequence <= last {
                return Err(invalid());
            }
            last = sequence;
            let object = value.as_object_mut().ok_or_else(invalid)?;
            match object
                .remove("version")
                .and_then(|version| version.as_u64())
            {
                Some(LEGACY_VERSION)
                    if object.get("kind").and_then(Value::as_str) == Some("prepared") =>
                {
                    if object.len() != 1 {
                        return Err(invalid());
                    }
                    previews.insert(sequence, Run::new(true));
                    continue;
                }
                Some(LINKED_VERSION)
                    if matches!(
                        object.get("kind").and_then(Value::as_str),
                        Some("prepared_revision" | "related")
                    ) => {}
                Some(LEGACY_VERSION) | Some(VERSION)
                    if !matches!(
                        object.get("kind").and_then(Value::as_str),
                        Some("prepared_revision" | "related")
                    ) => {}
                _ => return Err(invalid()),
            }
            match serde_json::from_value(value).map_err(|_| invalid())? {
                Fact::Related {
                    range,
                    has_context,
                    origin,
                    link,
                } => {
                    if origin.is_some_and(|(e, r)| e == 0 || r == 0 || r >= sequence) {
                        return Err(invalid());
                    }
                    let parent = previews.get(&link.parent).ok_or_else(invalid)?;
                    if (parent.requires_live_context && !has_context)
                        || (link.retry && (parent.origin != origin || parent.range != range))
                    {
                        return Err(invalid());
                    }
                    if matches!(
                        route_at(&mut previews, link.parent, link.slot)?,
                        Route::Unattempted | Route::Revoked
                    ) {
                        return Err(invalid());
                    }
                    if range.is_some_and(|[a, b]| b <= a || b > 128 * 1024) {
                        return Err(invalid());
                    }
                    let mut run = Run::new(has_context);
                    run.range = range;
                    run.link = Some(link);
                    run.origin = origin;
                    previews.insert(sequence, run);
                }
                Fact::PreparedRevision {
                    range,
                    has_context,
                    entry,
                    revision,
                } => {
                    if entry == 0 || revision == 0 || revision >= sequence {
                        return Err(invalid());
                    }
                    if range.is_some_and(|[a, b]| b <= a || b > 128 * 1024) {
                        return Err(invalid());
                    }
                    let mut run = Run::new(has_context);
                    run.range = range;
                    run.origin = Some((entry, revision));
                    previews.insert(sequence, run);
                }
                Fact::Prepared { has_context } => {
                    previews.insert(sequence, Run::new(has_context));
                }
                Fact::Intent { preview, route } => {
                    let route = route_at(&mut previews, preview, route)?;
                    if !matches!(*route, Route::Unattempted) {
                        return Err(invalid());
                    }
                    *route = Route::Intent;
                }
                Fact::Revoked { preview, route } => {
                    let route = route_at(&mut previews, preview, route)?;
                    if !matches!(*route, Route::Unattempted) {
                        return Err(invalid());
                    }
                    *route = Route::Revoked;
                }
                Fact::StopRequested { preview, route } => {
                    let route = route_at(&mut previews, preview, route)?;
                    if !matches!(*route, Route::Intent) {
                        return Err(invalid());
                    }
                    *route = Route::StopRequested;
                }
                Fact::Observed {
                    preview,
                    route,
                    receipt,
                } => {
                    let route = route_at(&mut previews, preview, route)?;
                    let stop_requested = matches!(*route, Route::StopRequested);
                    if (!stop_requested && !matches!(*route, Route::Intent))
                        || (!stop_requested && matches!(receipt.outcome, Outcome::Stopped))
                    {
                        return Err(invalid());
                    }
                    *route = Route::Observed {
                        receipt,
                        stop_requested,
                    };
                }
            }
        }
        if last < self.last {
            return Err(invalid());
        }
        self.last = last;
        Ok(previews)
    }

    pub(super) fn record(&mut self, fact: Fact) -> io::Result<u64> {
        if self.failed {
            return Err(unavailable());
        }
        let version = if matches!(fact, Fact::PreparedRevision { .. } | Fact::Related { .. }) {
            LINKED_VERSION
        } else {
            VERSION
        };
        let mut value = serde_json::to_value(fact).map_err(io::Error::other)?;
        value["version"] = Value::from(version);
        match self.log.append(Stream::Attempt, &value) {
            Ok(sequence) if sequence > self.last => {
                self.last = sequence;
                Ok(sequence)
            }
            _ => {
                // A failed write may already have reached disk. This session
                // cannot retry that fact or authorize further delivery.
                self.failed = true;
                Err(unavailable())
            }
        }
    }
}

fn route_at(previews: &mut BTreeMap<u64, Run>, id: u64, slot: Slot) -> io::Result<&mut Route> {
    let run = previews.get_mut(&id).ok_or_else(invalid)?;
    if run.link.is_some_and(|link| link.slot.name() != slot.name()) {
        return Err(invalid());
    }
    Ok(match slot {
        Slot::Left => &mut run.left,
        Slot::Right => &mut run.right,
    })
}

fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "invalid or unsupported attempt history",
    )
}

pub(super) fn unavailable() -> io::Error {
    io::Error::other("attempt history unavailable in this session")
}
