//! Local review bounded context. One immutable packet per report/base/head;
//! one judgment per concern/actor/baseline. Changes require a new manifest ID.
//! Producer declarations are evidence, not independent verification or authority.
use super::*;

pub(super) const HELP: &str = "BASELINE packet REPORT [ARTIFACT]; BASELINE question REPORT QUESTION; BASELINE readiness REPORT. Manifest kind=packet pins a version=1 JSON artifact: {version,pr,base,head,groups:[{id,boundary,before,after,intent,production:[manifest path],tests:[manifest path],evidence:[artifact ID]}],omissions:[text],artifacts:[{id,path,sha256,kind:diff|source}],questions:[{id,question,answer,evidence:[artifact ID],inference,absence}],concerns:[{id,category,reason}],judgments:[{concern,outcome,actor,reason,base,head,owner,follow_up}]}. Exact base/head are 40 or 64 lowercase hex. Categories: authority, credentials, destructive-persistence, privacy, release, domain-invariant, architecture, contradictory-intent, incomplete-analysis. Outcomes: fixed, false-positive, intentional, deferred, needs-decision. All judgments remain producer-declared; readiness never accepts or grants remote permission. Opening creates no assignment. Explicit assignments are written by the work-entry owner using packet_baseline. Artifact bytes are retained copies, never executed. Credentials are refused; no remote fetch.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PacketBaseline {
    pub baseline: String,
    pub manifest_sha256: String,
    pub report: String,
    pub packet_sha256: String,
    pub pr: String,
    pub base: String,
    pub head: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Packet {
    version: u32,
    pr: String,
    base: String,
    head: String,
    groups: Vec<Group>,
    omissions: Vec<String>,
    artifacts: Vec<Artifact>,
    questions: Vec<Question>,
    concerns: Vec<Concern>,
    judgments: Vec<Judgment>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Group {
    id: String,
    boundary: String,
    before: String,
    after: String,
    intent: String,
    production: Vec<String>,
    tests: Vec<String>,
    evidence: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Artifact {
    id: String,
    path: String,
    sha256: String,
    kind: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Question {
    id: String,
    question: String,
    answer: String,
    evidence: Vec<String>,
    inference: String,
    absence: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Concern {
    id: String,
    category: String,
    reason: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Judgment {
    concern: String,
    outcome: String,
    actor: String,
    reason: String,
    base: String,
    head: String,
    owner: Option<String>,
    follow_up: Option<String>,
}

fn revision(s: &str) -> Result<()> {
    if !matches!(s.len(), 40 | 64)
        || !s
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err("packet requires exact base/head".into());
    }
    Ok(())
}
// Fail closed on credential-shaped content before rendering any producer text.
// This is defense in depth, not a claim to identify every possible secret.
fn public_text(s: &str) -> Result<()> {
    let lower = s.to_ascii_lowercase();
    if [
        "authorization:",
        "bearer ",
        "-----begin",
        "password=",
        "password\":",
        "api_key",
        "access_token",
        "ghp_",
        "github_pat_",
        "sk-",
        "sig=",
        "credential=",
        ".env",
    ]
    .iter()
    .any(|v| lower.contains(v))
    {
        return Err("packet credential-shaped content refused".into());
    }
    Ok(())
}
fn required(s: &str) -> Result<()> {
    if s.trim().is_empty() || s.len() > 4096 {
        return Err("packet required text absent or over bound".into());
    }
    Ok(())
}
fn load(m: &Manifest, id: &str, root: &Path) -> Result<(Packet, String)> {
    let r = m
        .reports
        .iter()
        .find(|r| r.id == id && r.kind == "packet")
        .ok_or("packet report not recorded")?;
    let bytes = read_bound(root, &r.path)?;
    if hash(&bytes) != r.sha256 {
        return Err("packet digest mismatch".into());
    }
    let p: Packet = serde_json::from_slice(&bytes).map_err(|_| "invalid packet JSON")?;
    // Inspect values rather than field names: category=credentials is valid metadata.
    fn inspect(v: &Value) -> Result<()> {
        match v {
            Value::String(s) => public_text(s),
            Value::Array(a) => {
                for v in a {
                    inspect(v)?;
                }
                Ok(())
            }
            Value::Object(o) => {
                for v in o.values() {
                    inspect(v)?;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
    // The typed schema rejects recursive structures before this bounded traversal.
    let v: Value = serde_json::from_slice(&bytes).map_err(|_| "invalid packet JSON")?;
    inspect(&v)?;
    revision(&p.base)?;
    revision(&p.head)?;
    required(&p.pr)?;
    if p.version != 1
        || p.groups.is_empty()
        || p.groups.len() > 256
        || p.artifacts.len() > 64
        || p.questions.len() > 256
        || p.concerns.len() > 256
        || p.judgments.len() > 1024
        || p.omissions.len() > 256
    {
        return Err("packet version or row bound".into());
    }
    let mut ids = BTreeSet::new();
    let mut total = 0usize;
    for a in &p.artifacts {
        token(&a.id)?;
        valid_hash(&a.sha256)?;
        if !ids.insert(a.id.as_str()) || !matches!(a.kind.as_str(), "diff" | "source") {
            return Err("packet artifact identity/kind".into());
        }
        public_text(&a.path)?;
        let b = read_bound(root, &a.path)?;
        total = total.saturating_add(b.len());
        if total > LIMIT as usize {
            return Err("packet aggregate artifact byte bound".into());
        }
        if hash(&b) != a.sha256 {
            return Err("packet artifact digest mismatch".into());
        }
        public_text(std::str::from_utf8(&b).map_err(|_| "packet artifact must be UTF-8")?)?;
    }
    let links = |refs: &[String]| -> Result<()> {
        if refs.is_empty() || refs.len() > 64 || refs.iter().any(|s| !ids.contains(s.as_str())) {
            return Err("packet inspected evidence absent or unknown".into());
        }
        Ok(())
    };
    let mut groups = BTreeSet::new();
    for g in &p.groups {
        token(&g.id)?;
        if !groups.insert(&g.id) {
            return Err("duplicate packet group".into());
        }
        for s in [&g.boundary, &g.before, &g.after, &g.intent] {
            required(s)?;
        }
        links(&g.evidence)?;
        if g.production.len() + g.tests.len() > 256 {
            return Err("packet source bound".into());
        }
        for path in g.production.iter().chain(&g.tests) {
            if !m.files.iter().any(|p| &p.path == path) {
                return Err("packet source outside manifest scope".into());
            }
        }
    }
    let mut questions = BTreeSet::new();
    for q in &p.questions {
        token(&q.id)?;
        if !questions.insert(&q.id) {
            return Err("duplicate packet question".into());
        }
        for s in [&q.question, &q.answer, &q.inference, &q.absence] {
            required(s)?;
        }
        links(&q.evidence)?;
    }
    let mut concerns = BTreeSet::new();
    for c in &p.concerns {
        token(&c.id)?;
        required(&c.reason)?;
        if !concerns.insert(&c.id)
            || !matches!(
                c.category.as_str(),
                "authority"
                    | "credentials"
                    | "destructive-persistence"
                    | "privacy"
                    | "release"
                    | "domain-invariant"
                    | "architecture"
                    | "contradictory-intent"
                    | "incomplete-analysis"
            )
        {
            return Err("packet concern identity/category".into());
        }
    }
    let mut judgments = BTreeSet::new();
    for j in &p.judgments {
        required(&j.actor)?;
        required(&j.reason)?;
        if !concerns.contains(&j.concern)
            || !judgments.insert((&j.concern, &j.actor))
            || j.base != p.base
            || j.head != p.head
            || !matches!(
                j.outcome.as_str(),
                "fixed" | "false-positive" | "intentional" | "deferred" | "needs-decision"
            )
        {
            return Err("packet judgment identity/outcome/baseline".into());
        }
        if matches!(j.outcome.as_str(), "deferred" | "needs-decision")
            && (j.owner.as_deref().is_none_or(|s| s.trim().is_empty())
                || j.follow_up.as_deref().is_none_or(|s| s.trim().is_empty()))
        {
            return Err("packet outstanding judgment requires owner/follow-up".into());
        }
    }
    Ok((p, r.sha256.clone()))
}
pub(super) fn baseline(
    m: &Manifest,
    digest: &str,
    report: &str,
    root: &Path,
) -> Result<PacketBaseline> {
    let (p, sha) = load(m, report, root)?;
    Ok(PacketBaseline {
        baseline: m.baseline.clone(),
        manifest_sha256: digest.into(),
        report: report.into(),
        packet_sha256: sha,
        pr: p.pr,
        base: p.base,
        head: p.head,
    })
}
pub(super) fn project(a: &[&str], m: &Manifest, root: &Path, stale: bool) -> Result<String> {
    let id = a.get(2).ok_or("select packet REPORT")?;
    let (p, sha) = load(m, id, root)?;
    let mut out = format!(
        "packet report={id} sha256={sha} pr={} base={} head={}\nproducer-declared analysis; assignment=Not recorded (opening never creates one); remote permission=none\n",
        p.pr, p.base, p.head
    );
    match a[1] {
        "question" => {
            let q = p
                .questions
                .iter()
                .find(|q| Some(q.id.as_str()) == a.get(3).copied())
                .ok_or("question not recorded; select QUESTION ID")?;
            out += &format!(
                "question={} {}\nanswer={} inspected={:?}\ninference={}\nabsence={}\n",
                q.id, q.question, q.answer, q.evidence, q.inference, q.absence
            );
        }
        "packet" => {
            if let Some(id) = a.get(3) {
                let art = p
                    .artifacts
                    .iter()
                    .find(|v| v.id == *id)
                    .ok_or("artifact not recorded")?;
                let bytes = read_bound(root, &art.path)?;
                if hash(&bytes) != art.sha256 {
                    return Err("packet artifact changed during read".into());
                }
                let text =
                    std::str::from_utf8(&bytes).map_err(|_| "packet artifact must be UTF-8")?;
                public_text(text)?;
                out += text;
            } else {
                for g in &p.groups {
                    out += &format!(
                        "group={} boundary={}\nbefore={}\nafter={}\nintent={} production={:?} tests={:?} inspected={:?}\n",
                        g.id,
                        g.boundary,
                        g.before,
                        g.after,
                        g.intent,
                        g.production,
                        g.tests,
                        g.evidence
                    );
                }
                for art in &p.artifacts {
                    out += &format!(
                        "artifact={} kind={} path={} sha256={} (packet REPORT ARTIFACT)\n",
                        art.id, art.kind, art.path, art.sha256
                    );
                }
                out += &format!(
                    "omitted={:?}; completeness not independently verified\n",
                    p.omissions
                );
                for q in &p.questions {
                    out += &format!("question={} {}\n", q.id, q.question);
                }
            }
        }
        "readiness" => {
            if a.len() != 3 {
                return Err("usage: BASELINE readiness REPORT".into());
            }
            out += "acceptance=blocked; advisory local review; policy/authority not recorded\n";
            if stale {
                out += "stale evidence cannot satisfy current obligations\n";
            }
            for c in &p.concerns {
                out += &format!(
                    "mandatory human judgment={} category={} reason={}\n",
                    c.id, c.category, c.reason
                );
            }
            for j in &p.judgments {
                out += &format!(
                    "judgment concern={} outcome={} actor={} reason={} base={} head={} owner={:?} follow_up={:?} (producer-declared; no remote approval)\n",
                    j.concern, j.outcome, j.actor, j.reason, j.base, j.head, j.owner, j.follow_up
                );
            }
            out += "saving judgments does not satisfy an obligation; explicit policy disposition belongs to work entries\n";
        }
        _ => unreachable!(),
    }
    Ok(out)
}
