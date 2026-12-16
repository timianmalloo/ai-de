//! Local review decisions document an evidence gap. Acceptance refers to that
//! decision alone. Neither fact is evidence for the underlying obligation.
use super::{
    Binding, Record, bind, confirmed_actor, digest, err, hash, records, require_disclosable, text,
    token, validate_binding, work,
};
use crate::{entries::EntryStore, notebook::Notebook, review_artifacts::Review};
use aide_desktop::history::Stream;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    io,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const POLICY: &str = "local-review-v1";
const WINDOW: Duration = Duration::from_secs(300);
const DELIVERABLE: &str = "Deliverable: review-decision";
const DONE: &str = "Done when: Record and accept the local review decision";
const EXCLUSIONS: &str =
    "Not in scope: Implementation, production, release, merge, push, remote approval";
const LIMITS: &str = "Local review decision only. Mandatory evidence remains unsatisfied. Implementation acceptance stays blocked.";
pub(super) const HELP: &str = "Local development review decisions (Windows interactive console only):
  disposition decision-template BASELINE GAP
  disposition declare WORK REV BASELINE local-review-v1 GAP | FOLLOWUP
  disposition confirm-decision
  disposition accept-decision DECISION-SEQ
GAP: tests-not-recorded, coverage-incompatible, eval-unadjudicated, proof-unverified.
FOLLOWUP: request-producer-evidence, rerun-verification.
Save the template in the Work notebook, edit Goal, and declare the current saved revision.
Recording and acceptance each require a distinct desktop confirmation within five minutes of the preceding step. Reopening history never restores live confirmation.";

pub(super) fn is_command(command: &str) -> bool {
    matches!(
        command,
        "decision-template" | "declare" | "confirm-decision" | "accept-decision"
    )
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
enum Gap {
    TestsNotRecorded,
    CoverageIncompatible,
    EvalUnadjudicated,
    ProofUnverified,
}

impl Gap {
    fn label(self) -> &'static str {
        match self {
            Self::TestsNotRecorded => "tests-not-recorded",
            Self::CoverageIncompatible => "coverage-incompatible",
            Self::EvalUnadjudicated => "eval-unadjudicated",
            Self::ProofUnverified => "proof-unverified",
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
enum Followup {
    RequestProducerEvidence,
    RerunVerification,
}

impl Followup {
    fn label(self) -> &'static str {
        match self {
            Self::RequestProducerEvidence => "request-producer-evidence",
            Self::RerunVerification => "rerun-verification",
        }
    }
}

// The closed labels are inspectable while keeping free-form personal text out
// of disposition history. The exact user-authored goal lives in the notebook.
fn choice<T: serde::de::DeserializeOwned>(label: &str) -> io::Result<T> {
    serde_json::from_value(serde_json::Value::String(label.into()))
        .map_err(|_| err("DISPOSITION_LOCAL_USAGE"))
}

fn template(baseline: &str, gap: Gap, goal: &str) -> String {
    format!(
        "{DELIVERABLE}\nGoal: {goal}\n{DONE}\n{EXCLUSIONS}\nScope: {baseline}\nEvidence gap: {}",
        gap.label()
    )
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Declaration {
    binding: Binding,
    revision: u64,
    revision_digest: String,
    reason: Gap,
    followup: Followup,
}

impl Declaration {
    // Notebook::open validates the revision ledger and returns exact saved bytes.
    // The global sequence orders notebook and disposition facts in the same store.
    fn intent(&self, entries: &EntryStore, before: u64) -> io::Result<String> {
        let work = self.binding.work;
        let mut notebook = Notebook::new();
        notebook
            .handle(
                entries,
                &format!("open {work} {}", self.revision),
                &mut io::sink(),
            )
            .map_err(|_| err("DISPOSITION_LOCAL_REVISION"))?;
        let head = entries
            .history()
            .read(Stream::Revision)?
            .into_iter()
            .rev()
            .find_map(|(seq, event)| {
                (seq < before && event["owner"].as_u64() == Some(work)).then_some(seq)
            });
        if head != Some(self.revision) {
            return Err(err("DISPOSITION_LOCAL_REVISION_STALE"));
        }
        let body = notebook.prepared()?;
        validate_intent(&body, &self.binding.baseline, self.reason)?;
        require_disclosable(&body)?;
        Ok(body)
    }

    fn summary(&self, entries: &EntryStore, body: &str) -> io::Result<String> {
        let b = &self.binding;
        let obligation = work(entries, b.work)?.obligation.as_deref().unwrap();
        if !text(obligation) || obligation.len() > 512 {
            return Err(err("DISPOSITION_LOCAL_OBLIGATION"));
        }
        let output = format!(
            "work={} revision={} revision_sha256={} workspace={} baseline={} basis={} obligation={} policy={}\n{}\nMandatory obligation: {}\nReason: {} (documented in the saved intent)\nFollow-up: {}\nScope of action: local history only, one write per confirmation, fan-out=0.\n{LIMITS}",
            b.work,
            self.revision,
            self.revision_digest,
            b.workspace,
            b.baseline,
            b.basis,
            b.obligation,
            b.policy,
            body.trim_end(),
            obligation,
            self.reason.label(),
            self.followup.label(),
        );
        require_disclosable(&output)?;
        Ok(output)
    }

    fn conflicts_with_prior(&self, prior: &[(u64, Record)]) -> bool {
        let b = &self.binding;
        prior.iter().any(|(_, r)| {
            r.binding.work == b.work
                && r.binding.obligation == b.obligation
                && r.binding.baseline == b.baseline
                && r.binding.basis == b.basis
        })
    }
}

fn validate_intent(body: &str, baseline: &str, gap: Gap) -> io::Result<()> {
    let mut lines = body.lines();
    if lines.next() != Some(DELIVERABLE) {
        return Err(err(
            "DISPOSITION_LOCAL_INTENT: set Deliverable to review-decision",
        ));
    }
    let goal = lines.next().and_then(|line| line.strip_prefix("Goal: "));
    if !goal.is_some_and(|goal| text(goal) && goal.len() <= 240) {
        return Err(err(
            "DISPOSITION_LOCAL_INTENT: supply a Goal of 1 to 240 bytes",
        ));
    }
    for (field, expected) in [
        ("Done when", DONE),
        ("Not in scope", EXCLUSIONS),
        ("Scope", &format!("Scope: {baseline}")),
        ("Evidence gap", &format!("Evidence gap: {}", gap.label())),
    ] {
        if lines.next() != Some(expected) {
            return Err(err(&format!(
                "DISPOSITION_LOCAL_INTENT: correct {field} using decision-template BASELINE GAP"
            )));
        }
    }
    if lines.next().is_some() {
        return Err(err(
            "DISPOSITION_LOCAL_INTENT: remove extra lines or conflicting fields",
        ));
    }
    Ok(())
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Decision {
    declaration: Declaration,
    actor: String,
    confirmed_at: u64,
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
enum Fact {
    Decision {
        decision: Decision,
    },
    Acceptance {
        decision_seq: u64,
        actor: String,
        accepted_at: u64,
    },
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Event {
    version: u32,
    fact: Fact,
}

#[derive(Default)]
pub(super) struct LocalHistory {
    decisions: BTreeMap<u64, Decision>,
    acceptances: BTreeMap<u64, (u64, u64)>,
}

impl LocalHistory {
    pub(super) fn replay(
        &mut self,
        entries: &EntryStore,
        prior: &[(u64, Record)],
        seq: u64,
        value: serde_json::Value,
    ) -> io::Result<()> {
        let event: Event =
            serde_json::from_value(value).map_err(|_| err("DISPOSITION_HISTORY_SCHEMA"))?;
        match event.fact {
            Fact::Decision { decision } => {
                let d = &decision.declaration;
                validate_binding(entries, &d.binding, POLICY)?;
                let body = d.intent(entries, seq)?;
                if !digest(&decision.actor)
                    || decision.confirmed_at == 0
                    || d.revision_digest != hash(body.as_bytes())
                    || self.conflict(d, prior, None)
                {
                    return Err(err("DISPOSITION_HISTORY_MISMATCH"));
                }
                self.decisions.insert(seq, decision);
            }
            Fact::Acceptance {
                decision_seq,
                actor,
                accepted_at,
            } => {
                let decision = self
                    .decisions
                    .get(&decision_seq)
                    .ok_or_else(|| err("DISPOSITION_HISTORY_MISMATCH"))?;
                let d = &decision.declaration;
                d.intent(entries, seq)?;
                if actor != decision.actor
                    || !valid_interval(decision.confirmed_at, accepted_at)
                    || self.conflict(d, prior, Some(decision_seq))
                {
                    return Err(err("DISPOSITION_HISTORY_MISMATCH"));
                }
                self.acceptances.insert(decision_seq, (seq, accepted_at));
            }
        }
        Ok(())
    }

    fn conflict(
        &self,
        declaration: &Declaration,
        prior: &[(u64, Record)],
        own_seq: Option<u64>,
    ) -> bool {
        declaration.conflicts_with_prior(prior)
            || own_seq.is_some_and(|seq| self.acceptances.contains_key(&seq))
            || self.decisions.iter().any(|(&seq, record)| {
                Some(seq) != own_seq && record.declaration.revision == declaration.revision
            })
    }

    pub(super) fn render(
        &self,
        entries: &EntryStore,
        mut review: Option<&mut Review>,
        prior: &[(u64, Record)],
        work: u64,
        out: &mut String,
    ) -> usize {
        use std::fmt::Write as _;
        let mut count = 0;
        for (&seq, decision) in &self.decisions {
            let d = &decision.declaration;
            let b = &d.binding;
            if b.work != work {
                continue;
            }
            count += 1;
            // A readback reports a durable outcome even when its inputs have since changed.
            let currentness = if d.conflicts_with_prior(prior) {
                "conflict"
            } else if d.intent(entries, u64::MAX).is_err() {
                "historical"
            } else if let Some(review) = review.as_deref_mut() {
                match super::checked_basis(entries, review, b.work, &b.baseline) {
                    Ok((workspace, basis)) if workspace == b.workspace && basis == b.basis => {
                        "current"
                    }
                    _ => "baseline-no-longer-verified",
                }
            } else {
                "baseline-not-checked"
            };
            writeln!(out, "seq={seq} kind=local-review-decision work={work} revision={} revision_sha256={} actor={} workspace={} baseline={} basis={} obligation={} policy={} reason={} followup={} confirmed_unix={} currentness={currentness}",
                d.revision, d.revision_digest, decision.actor, b.workspace, b.baseline, b.basis,
                b.obligation, b.policy, d.reason.label(), d.followup.label(), decision.confirmed_at).unwrap();
            if let Some((acceptance, time)) = self.acceptances.get(&seq) {
                writeln!(out, "seq={acceptance} decision={seq} local-review-deliverable=accepted-at-recording accepted_unix={time}").unwrap();
            } else {
                out.push_str("local-review-deliverable=unaccepted\n");
            }
        }
        count
    }
}

enum Pending {
    Declaration(Declaration),
    Recorded { seq: u64, decision: Decision },
}

#[derive(Default)]
pub(super) struct LocalDecision {
    pending: Option<(Instant, Pending)>,
}

impl LocalDecision {
    pub(super) fn clear(&mut self) {
        self.pending = None;
    }

    pub(super) fn execute(
        &mut self,
        entries: &EntryStore,
        review: Option<&mut Review>,
        args: &[&str],
    ) -> io::Result<String> {
        self.with_confirmation(entries, review, args, &mut Console)
    }

    fn with_confirmation(
        &mut self,
        entries: &EntryStore,
        review: Option<&mut Review>,
        args: &[&str],
        human: &mut impl Human,
    ) -> io::Result<String> {
        let pending = self.pending.take();
        match args {
            ["decision-template", baseline, gap] if token(baseline) => Ok(template(
                baseline,
                choice(gap)?,
                "Review the documented evidence gap",
            )),
            [
                "declare",
                id,
                revision,
                baseline,
                policy,
                reason,
                "|",
                followup,
            ] => {
                if *policy != POLICY {
                    return Err(err("DISPOSITION_LOCAL_POLICY"));
                }
                let mut binding = bind(entries, review, number(id)?, baseline)?;
                binding.policy = POLICY.into();
                let mut declaration = Declaration {
                    binding,
                    revision: number(revision)?,
                    revision_digest: String::new(),
                    reason: choice(reason)?,
                    followup: choice(followup)?,
                };
                let body = declaration.intent(entries, u64::MAX)?;
                declaration.revision_digest = hash(body.as_bytes());
                check_history(entries, &declaration, None)?;
                let summary = declaration.summary(entries, &body)?;
                self.pending = Some((Instant::now(), Pending::Declaration(declaration)));
                Ok(format!(
                    "LOCAL REVIEW DECISION PREVIEW\n{summary}\nUse disposition confirm-decision to review the recording prompt."
                ))
            }
            ["confirm-decision"] => {
                let Some((started, Pending::Declaration(declaration))) = pending else {
                    return Err(err("DISPOSITION_LOCAL_NO_PREVIEW"));
                };
                let actor = authorize(entries, review, &declaration, started, None, human)?;
                let decision = Decision {
                    declaration,
                    actor,
                    confirmed_at: now()?,
                };
                let seq = append(
                    entries,
                    Fact::Decision {
                        decision: decision.clone(),
                    },
                )?;
                let message = format!(
                    "RECORDED local review decision seq={seq} actor={} confirmed_unix={} local-review-deliverable=unaccepted\n{LIMITS}\nUse disposition accept-decision {seq} for a separate acceptance prompt.",
                    decision.actor, decision.confirmed_at
                );
                self.pending = Some((Instant::now(), Pending::Recorded { seq, decision }));
                Ok(message)
            }
            ["accept-decision", requested] => {
                let requested = number(requested)?;
                let Some((started, Pending::Recorded { seq, decision })) = pending.filter(|(_, pending)| matches!(pending, Pending::Recorded { seq, .. } if *seq == requested)) else {
                    return Err(err("DISPOSITION_LOCAL_NO_RECEIPT"));
                };
                let actor = authorize(
                    entries,
                    review,
                    &decision.declaration,
                    started,
                    Some((seq, &decision)),
                    human,
                )?;
                let accepted_at = now()?;
                if !valid_interval(decision.confirmed_at, accepted_at) {
                    return Err(err("DISPOSITION_LOCAL_EXPIRED"));
                }
                let acceptance = append(
                    entries,
                    Fact::Acceptance {
                        decision_seq: seq,
                        actor,
                        accepted_at,
                    },
                )?;
                Ok(format!(
                    "ACCEPTED local review-decision deliverable seq={acceptance} decision={seq} work={} revision={} accepted_unix={accepted_at}\n{LIMITS}",
                    decision.declaration.binding.work, decision.declaration.revision
                ))
            }
            _ => Err(err("DISPOSITION_LOCAL_USAGE")),
        }
    }
}

fn number(s: &str) -> io::Result<u64> {
    crate::positive_id(s).map_err(|_| err("DISPOSITION_LOCAL_USAGE"))
}

fn check_history(
    entries: &EntryStore,
    d: &Declaration,
    confirmed: Option<(u64, &Decision)>,
) -> io::Result<()> {
    let history = records(entries)?;
    if let Some((seq, decision)) = confirmed
        && history.local.decisions.get(&seq) != Some(decision)
    {
        return Err(err("DISPOSITION_LOCAL_NO_RECEIPT"));
    }
    if history
        .local
        .conflict(d, &history.prior, confirmed.map(|(seq, _)| seq))
    {
        return Err(err("DISPOSITION_LOCAL_CONFLICT"));
    }
    Ok(())
}

fn authorize(
    entries: &EntryStore,
    review: Option<&mut Review>,
    d: &Declaration,
    started: Instant,
    confirmed: Option<(u64, &Decision)>,
    human: &mut impl Human,
) -> io::Result<String> {
    let review = review.ok_or_else(|| err("DISPOSITION_EVIDENCE_OPT_IN"))?;
    let mut current = || {
        if started.elapsed() >= WINDOW {
            return Err(err("DISPOSITION_LOCAL_EXPIRED"));
        }
        if let Some((_, decision)) = confirmed
            && !valid_interval(decision.confirmed_at, now()?)
        {
            return Err(err("DISPOSITION_LOCAL_EXPIRED"));
        }
        validate_binding(entries, &d.binding, POLICY)
            .map_err(|_| err("DISPOSITION_BINDING_CHANGED"))?;
        let body = d.intent(entries, u64::MAX)?;
        let (workspace, basis) =
            super::checked_basis(entries, review, d.binding.work, &d.binding.baseline)?;
        if hash(body.as_bytes()) != d.revision_digest
            || workspace != d.binding.workspace
            || basis != d.binding.basis
        {
            return Err(err("DISPOSITION_BINDING_CHANGED"));
        }
        check_history(entries, d, confirmed)?;
        Ok(body)
    };
    let body = current()?;
    let actor = human.actor(&d.binding.workspace)?;
    if confirmed.is_some_and(|(_, decision)| decision.actor != actor) {
        return Err(err("DISPOSITION_LOCAL_ACTOR_CHANGED"));
    }
    let (title, prompt) = match confirmed {
        Some((seq, _)) => (
            "Accept local review decision",
            format!("Accept only the review-decision deliverable recorded as decision {seq}?"),
        ),
        None => (
            "Record local review decision",
            "Record this review decision and keep its deliverable unaccepted?".into(),
        ),
    };
    let summary = d.summary(entries, &body)?;
    human.approve(title, &format!("{prompt}\n\n{summary}\nActor: {actor}"))?;
    current()?;
    if actor != human.actor(&d.binding.workspace)? {
        return Err(err("DISPOSITION_LOCAL_ACTOR_CHANGED"));
    }
    Ok(actor)
}

fn now() -> io::Result<u64> {
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| err("DISPOSITION_LOCAL_CLOCK"))?
        .as_secs();
    if time == 0 {
        return Err(err("DISPOSITION_LOCAL_CLOCK"));
    }
    Ok(time)
}

fn valid_interval(confirmed: u64, accepted: u64) -> bool {
    accepted
        .checked_sub(confirmed)
        .is_some_and(|delta| delta < WINDOW.as_secs())
}

fn append(entries: &EntryStore, fact: Fact) -> io::Result<u64> {
    entries.history().append(
        Stream::Disposition,
        &serde_json::to_value(Event { version: 2, fact })?,
    )
}

trait Human {
    fn actor(&mut self, workspace: &str) -> io::Result<String>;
    fn approve(&mut self, title: &str, summary: &str) -> io::Result<()>;
}

struct Console;

impl Human for Console {
    fn actor(&mut self, workspace: &str) -> io::Result<String> {
        let actor = confirmed_actor(workspace)?;
        physical_console()?;
        Ok(actor)
    }

    fn approve(&mut self, title: &str, summary: &str) -> io::Result<()> {
        desktop_confirm(title, summary)
    }
}

#[cfg(windows)]
fn physical_console() -> io::Result<()> {
    // The locked windows-sys feature set omits these two kernel32 bindings.
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn WTSGetActiveConsoleSessionId() -> u32;
        fn ProcessIdToSessionId(process_id: u32, session_id: *mut u32) -> i32;
    }
    let mut process_session = 0;
    // SAFETY: both calls have the Win32 ABI. The output points to a writable DWORD.
    let (active, found) = unsafe {
        (
            WTSGetActiveConsoleSessionId(),
            ProcessIdToSessionId(std::process::id(), &mut process_session),
        )
    };
    if found == 0 || active == u32::MAX || process_session == 0 || process_session != active {
        return Err(err("DISPOSITION_LOCAL_CONSOLE_REQUIRED"));
    }
    Ok(())
}

#[cfg(windows)]
fn desktop_confirm(title: &str, summary: &str) -> io::Result<()> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        IDYES, MB_DEFBUTTON2, MB_ICONQUESTION, MB_SETFOREGROUND, MB_YESNO, MessageBoxW,
    };
    let title: Vec<_> = title.encode_utf16().chain([0]).collect();
    let summary: Vec<_> = summary.encode_utf16().chain([0]).collect();
    // SAFETY: the UTF-16 buffers are terminated and live across the synchronous call.
    let choice = unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            summary.as_ptr(),
            title.as_ptr(),
            MB_YESNO | MB_DEFBUTTON2 | MB_ICONQUESTION | MB_SETFOREGROUND,
        )
    };
    if choice != IDYES {
        return Err(err("DISPOSITION_LOCAL_DECLINED"));
    }
    Ok(())
}

#[cfg(not(windows))]
fn physical_console() -> io::Result<()> {
    Err(err("DISPOSITION_PLATFORM_UNSUPPORTED"))
}

#[cfg(not(windows))]
fn desktop_confirm(_: &str, _: &str) -> io::Result<()> {
    Err(err("DISPOSITION_PLATFORM_UNSUPPORTED"))
}

#[cfg(test)]
#[path = "local_tests.rs"]
mod tests;
