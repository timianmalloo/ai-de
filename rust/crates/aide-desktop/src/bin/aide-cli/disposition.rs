//! Append-only facts for exact Work obligations. Ruling 177 leaves mandatory gaps open.
//! Local review decisions and their acceptance have separate facts and live confirmations.
mod local;
use crate::{
    entries::{EntryKind, EntryStore},
    review_artifacts::Review,
};
use aide_desktop::history::Stream;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    io::{self, Write},
    time::Instant,
};
const POLICY: &str = "wl-1b/ruling-177/mandatory-coverage=none/v1";
const HELP: &str = "disposition preview WORK BASELINE HOLD|DEFER REASON | FOLLOWUP; confirm; cancel; list WORK\nConfirm requires local interactive stdin/stdout and a verified OS token identity. No actor arguments. Preview expires on restart or any failed command. Hold and Defer keep acceptance blocked. Reason and followup are retained as digests only.";
fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn err(code: &str) -> io::Error {
    io::Error::other(code.to_owned())
}
fn digest(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn token(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 128
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}
fn text(s: &str) -> bool {
    !s.trim().is_empty()
        && s.len() <= 4096
        && !s
            .chars()
            .any(|c| c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Binding {
    work: u64,
    work_digest: String,
    obligation: String,
    workspace: String,
    baseline: String,
    basis: String,
    policy: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    version: u32,
    binding: Binding,
    kind: String,
    reason_digest: String,
    followup_digest: String,
    actor: String,
}
struct Pending {
    binding: Binding,
    kind: String,
    reason_digest: String,
    followup_digest: String,
}
pub struct Disposition {
    pending: Option<Pending>,
    local: local::LocalDecision,
}
impl Disposition {
    pub fn new() -> Self {
        Self {
            pending: None,
            local: local::LocalDecision::default(),
        }
    }
    pub fn clear_pending(&mut self) {
        self.pending = None;
        self.local.clear();
    }

    pub fn handle(
        &mut self,
        entries: &EntryStore,
        review: Option<&mut Review>,
        args: &str,
        out: &mut dyn Write,
    ) -> io::Result<()> {
        let start = Instant::now();
        let result = self.execute(entries, review, args).and_then(|message| {
            require_disclosable(&message)?;
            Ok(message)
        });
        let status = if result.is_ok() { "ok" } else { "refused" };
        let message = match result {
            Ok(s) => s,
            Err(e) => {
                self.clear_pending();
                format!(
                    "REFUSED disposition: {}",
                    aide_core::privacy::safe_text(&e.to_string())
                )
            }
        };
        let result = writeln!(
            out,
            "{message}\ndisposition status={status} elapsed_us={}",
            start.elapsed().as_micros()
        );
        if result.is_err() {
            self.clear_pending();
        }
        result
    }
    fn execute(
        &mut self,
        entries: &EntryStore,
        review: Option<&mut Review>,
        args: &str,
    ) -> io::Result<String> {
        if args.len() > 16 * 1024 {
            return Err(err("DISPOSITION_INPUT_LIMIT"));
        }
        let a: Vec<_> = args.split_whitespace().collect();
        if a.is_empty() || a == ["help"] {
            self.clear_pending();
            return Ok(format!("{HELP}\n{}", local::HELP));
        }
        if local::is_command(a[0]) {
            self.pending = None;
            return self.local.execute(entries, review, &a);
        }
        if a[0] != "list" {
            self.local.clear();
        }
        match a[0] {
            "cancel" if a.len() == 1 => {
                self.pending = None;
                Ok("Disposition preview cancelled".into())
            }
            "preview" => {
                self.pending = None;
                let (head, followup) = args
                    .split_once('|')
                    .ok_or_else(|| err("DISPOSITION_USAGE"))?;
                let mut parts = head.splitn(5, char::is_whitespace);
                if parts.next() != Some("preview") {
                    return Err(err("DISPOSITION_USAGE"));
                }
                let id = parts
                    .next()
                    .and_then(|s| s.parse::<u64>().ok())
                    .ok_or_else(|| err("DISPOSITION_WORK"))?;
                let baseline = parts.next().ok_or_else(|| err("DISPOSITION_BASELINE"))?;
                let kind = parts.next().ok_or_else(|| err("DISPOSITION_KIND"))?;
                let reason = parts.next().unwrap_or("").trim();
                let followup = followup.trim();
                if !matches!(kind, "HOLD" | "DEFER")
                    || !text(reason)
                    || !text(followup)
                    || followup.contains('|')
                {
                    return Err(err("DISPOSITION_USAGE"));
                }
                for field in [baseline, reason, followup] {
                    require_disclosable(field)?;
                }
                let binding = bind(entries, review, id, baseline)?;
                records(entries)?;
                let message = format!(
                    "PREVIEW work={} kind={kind} baseline={} basis={} obligation={} policy={}\nreason={reason}\nfollowup={followup}\nacceptance=blocked; mandatory gaps remain unsatisfied; confirm or cancel",
                    binding.work,
                    binding.baseline,
                    binding.basis,
                    binding.obligation,
                    binding.policy
                );
                require_disclosable(&message)?;
                self.pending = Some(Pending {
                    binding,
                    kind: kind.into(),
                    reason_digest: hash(reason.as_bytes()),
                    followup_digest: hash(followup.as_bytes()),
                });
                Ok(message)
            }
            "confirm" if a.len() == 1 => {
                let p = self
                    .pending
                    .take()
                    .ok_or_else(|| err("DISPOSITION_NO_PREVIEW"))?;
                if bind(entries, review, p.binding.work, &p.binding.baseline)? != p.binding {
                    return Err(err("DISPOSITION_BINDING_CHANGED"));
                }
                records(entries)?;
                let actor = confirmed_actor(&p.binding.workspace)?;
                let r = Record {
                    version: 1,
                    binding: p.binding,
                    kind: p.kind,
                    reason_digest: p.reason_digest,
                    followup_digest: p.followup_digest,
                    actor,
                };
                let seq = entries
                    .history()
                    .append(Stream::Disposition, &serde_json::to_value(&r)?)?;
                Ok(format!(
                    "RECORDED disposition seq={seq} work={} kind={} actor={} basis={} obligation={} acceptance=blocked; mandatory gaps remain unsatisfied",
                    r.binding.work, r.kind, r.actor, r.binding.basis, r.binding.obligation
                ))
            }
            "list" if a.len() == 2 => {
                self.pending = None;
                let id = a[1].parse().map_err(|_| err("DISPOSITION_WORK"))?;
                work(entries, id)?;
                let mut out = String::from(
                    "Disposition history; acceptance=blocked; mandatory gaps remain unsatisfied\n",
                );
                let mut count = 0;
                let history = records(entries)?;
                for (seq, r) in &history.prior {
                    if r.binding.work == id {
                        count += 1;
                        out.push_str(&format!("seq={seq} work={id} kind={} actor={} baseline={} basis={} obligation={} policy={} reason_digest={} followup_digest={}\n",r.kind,r.actor,r.binding.baseline,r.binding.basis,r.binding.obligation,r.binding.policy,r.reason_digest,r.followup_digest));
                    }
                }
                let decisions = history
                    .local
                    .render(entries, review, &history.prior, id, &mut out);
                if count + decisions == 0 {
                    out.push_str("Not recorded\n");
                }
                Ok(out)
            }
            _ => Err(err("DISPOSITION_USAGE")),
        }
    }
}
fn require_disclosable(text: &str) -> io::Result<()> {
    if aide_core::privacy::contains_sensitive(text.as_bytes()) {
        return Err(err("DISPOSITION_SENSITIVE"));
    }
    Ok(())
}

fn work(entries: &EntryStore, id: u64) -> io::Result<&crate::entries::Entry> {
    entries
        .get(id)
        .filter(|e| {
            e.kind == EntryKind::Work
                && e.obligation
                    .as_deref()
                    .is_some_and(|s| !s.trim().is_empty())
        })
        .ok_or_else(|| err("DISPOSITION_EXPLICIT_WORK_REQUIRED"))
}
pub(super) fn checked_basis(
    entries: &EntryStore,
    review: &mut Review,
    id: u64,
    baseline: &str,
) -> io::Result<(String, String)> {
    if aide_core::privacy::contains_sensitive(baseline.as_bytes()) {
        return Err(err("DISPOSITION_BASELINE"));
    }
    let basis = review.disposition_pin(entries.workspace(), baseline)?;
    if let Some(link) = &work(entries, id)?.assignment {
        if link.baseline != baseline
            || link.manifest != basis.1
            || crate::assignments::pin(review, entries, link.source, baseline, &link.report)
                .as_ref()
                .ok()
                != Some(link)
        {
            return Err(err("ASSIGNMENT_CHANGED"));
        }
    }
    Ok(basis)
}

fn bind(
    entries: &EntryStore,
    review: Option<&mut Review>,
    id: u64,
    baseline: &str,
) -> io::Result<Binding> {
    let e = work(entries, id)?;
    if !token(baseline) {
        return Err(err("DISPOSITION_BASELINE"));
    }
    let (workspace, basis) = checked_basis(
        entries,
        review.ok_or_else(|| err("DISPOSITION_EVIDENCE_OPT_IN"))?,
        id,
        baseline,
    )?;
    Ok(Binding {
        work: id,
        work_digest: hash(e.text.as_bytes()),
        obligation: hash(e.obligation.as_deref().unwrap().as_bytes()),
        workspace,
        baseline: baseline.into(),
        basis,
        policy: hash(POLICY.as_bytes()),
    })
}
#[derive(Default)]
struct Records {
    prior: Vec<(u64, Record)>,
    local: local::LocalHistory,
}

fn validate_binding(entries: &EntryStore, b: &Binding, policy: &str) -> io::Result<()> {
    let e = work(entries, b.work)?;
    if !token(&b.baseline)
        || !digest(&b.basis)
        || b.workspace != hash(entries.workspace().as_os_str().as_encoded_bytes())
        || b.policy != policy
        || b.work_digest != hash(e.text.as_bytes())
        || b.obligation != hash(e.obligation.as_deref().unwrap().as_bytes())
    {
        return Err(err("DISPOSITION_HISTORY_MISMATCH"));
    }
    Ok(())
}

fn records(entries: &EntryStore) -> io::Result<Records> {
    let mut out = Records::default();
    let mut last = 0;
    let prior_policy = hash(POLICY.as_bytes());
    for (seq, v) in entries.history().read(Stream::Disposition)? {
        if seq <= last {
            return Err(err("DISPOSITION_HISTORY_MISMATCH"));
        }
        last = seq;
        match v["version"].as_u64() {
            Some(1) => {
                let r: Record =
                    serde_json::from_value(v).map_err(|_| err("DISPOSITION_HISTORY_SCHEMA"))?;
                validate_binding(entries, &r.binding, &prior_policy)?;
                if !matches!(r.kind.as_str(), "HOLD" | "DEFER")
                    || [&r.reason_digest, &r.followup_digest, &r.actor]
                        .into_iter()
                        .any(|s| !digest(s))
                {
                    return Err(err("DISPOSITION_HISTORY_MISMATCH"));
                }
                out.prior.push((seq, r));
            }
            Some(2) => out.local.replay(entries, &out.prior, seq, v)?,
            _ => return Err(err("DISPOSITION_HISTORY_SCHEMA")),
        }
    }
    Ok(out)
}
#[cfg(not(windows))]
fn confirmed_actor(_: &str) -> io::Result<String> {
    Err(err("DISPOSITION_PLATFORM_UNSUPPORTED"))
}
#[cfg(windows)]
fn confirmed_actor(workspace: &str) -> io::Result<String> {
    use std::io::IsTerminal;
    use windows_sys::Win32::{
        Foundation::CloseHandle,
        Security::{
            GetLengthSid, GetTokenInformation, IsValidSid, TOKEN_QUERY, TOKEN_USER, TokenUser,
        },
        System::Threading::{
            GetCurrentProcess, GetCurrentThread, OpenProcessToken, OpenThreadToken,
        },
    };
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(err("DISPOSITION_TERMINAL_REQUIRED"));
    }
    // Effective OS token, never environment/caller identity. An inaccessible
    // thread token refuses rather than silently substituting process identity.
    unsafe {
        let mut handle = std::ptr::null_mut();
        if OpenThreadToken(GetCurrentThread(), TOKEN_QUERY, 1, &mut handle) == 0 {
            if io::Error::last_os_error().raw_os_error() != Some(1008)
                || OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut handle) == 0
            {
                return Err(err("DISPOSITION_OS_IDENTITY"));
            }
        }
        struct Token(windows_sys::Win32::Foundation::HANDLE);
        impl Drop for Token {
            fn drop(&mut self) {
                unsafe {
                    CloseHandle(self.0);
                }
            }
        }
        let _token = Token(handle);
        let mut size = 0;
        GetTokenInformation(handle, TokenUser, std::ptr::null_mut(), 0, &mut size);
        if !(size_of::<TOKEN_USER>()..=65536).contains(&(size as usize)) {
            return Err(err("DISPOSITION_OS_IDENTITY"));
        }
        let mut buffer = vec![0usize; (size as usize).div_ceil(size_of::<usize>())];
        if GetTokenInformation(
            handle,
            TokenUser,
            buffer.as_mut_ptr().cast(),
            size,
            &mut size,
        ) == 0
        {
            return Err(err("DISPOSITION_OS_IDENTITY"));
        }
        let user = &*buffer.as_ptr().cast::<TOKEN_USER>();
        if IsValidSid(user.User.Sid) == 0 {
            return Err(err("DISPOSITION_OS_IDENTITY"));
        }
        let len = GetLengthSid(user.User.Sid) as usize;
        if !(8..=68).contains(&len) {
            return Err(err("DISPOSITION_OS_IDENTITY"));
        }
        let sid = std::slice::from_raw_parts(user.User.Sid.cast::<u8>(), len);
        let mut h = Sha256::new();
        h.update(b"aide-local-actor-v1\0");
        h.update(workspace.as_bytes());
        h.update(sid);
        Ok(format!("{:x}", h.finalize()))
    }
}

#[cfg(test)]
mod tests;
