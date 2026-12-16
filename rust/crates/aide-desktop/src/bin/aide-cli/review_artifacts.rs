//! Read-only F5 producer adapters. The opt-in evidence directory is the access boundary.
//!
//! Manifest path: EVIDENCE/BASELINE.json (version 1). Required keys: workspace
//! (canonical absolute workspace), baseline, files [{path,sha256}], reports
//! [{id,kind,path,sha256,baseline,producer,scope,cohort}]. SHA-256 is lowercase hex.
//! Files pin the complete declared content scope, not HEAD alone; omissions are
//! disclosed. Report kinds: trx, cobertura, evals, proofs. No implicit discovery.
//! BASELINE tests|coverage|evals|proofs [REPORT [DETAIL]] selects one producer;
//! reports are never pooled. `trx RELATIVE-PATH [CASE]` inspects raw TRX without
//! claiming a workspace baseline. `help` documents the JSON producer schemas.
//! Readiness and Hold are advisory and read-only. This adapter cannot accept work,
//! waive obligations, grant evidence access beyond the opt-in root, or release.
//!
//! Proof JSON pins a separate artifact {path,sha256}. Each observation carries
//! id, order, baseline, workspace, content_digest, artifact_sha256, claim,
//! revision, verifier, version, policy, policy_revision, outcome. Content digest
//! is SHA256 of manifest-order UTF-8 `path=sha256\n` entries. Identity mismatches
//! refuse; a different baseline is historical, never current verification.
//! This displays qualified producer observations; it does not run a verifier.
//! Eval evidence uses the report itself or a separate evidence_sha256 pin.
//! Limits: 16 MiB/file, 250,000 XML nodes/JSON rows, 64 XML nesting levels,
//! 256 declared content files, 64 reports; paths use slash-separated tokens.
//! A store.lock marker at any root/ancestor/traversed directory refuses access.
//! Inputs must be retained copies; concurrent hostile filesystem replacement is
//! outside this read-only adapter's supported input contract.
use aide_core::assurance::{
    coverage::*, eval_samples::*, proof_verifications::*, test_attempts::*,
};
use quick_xml::{Reader, events::Event};
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::{self, Read, Write},
    path::{Component, Path, PathBuf},
    time::Instant,
};

const LIMIT: u64 = 16 * 1024 * 1024;
const ROW_LIMIT: usize = 250_000;
#[path = "review_artifacts/packet.rs"]
mod packet;
#[path = "review_artifacts/rigor.rs"]
mod rigor;
#[path = "review_artifacts/worthiness.rs"]
mod worthiness;
pub use packet::PacketBaseline;
type Result<T> = std::result::Result<T, String>;

// Bound expanded observations independently of the encoded file and row limits.
// Charge two owned copies (adapter and core), with space for indexes and
// allocation overhead. Coverage also renders the projected references in Debug.
struct ProjectionBudget(usize);

impl ProjectionBudget {
    fn new() -> Self {
        Self(16 * 1024 * 1024)
    }

    fn charge<T>(&mut self, count: usize, fields: usize, rendered: usize) -> Result<()> {
        let per_row = 2 * (size_of::<T>() + fields + 128) + rendered;
        self.0 = self
            .0
            .checked_sub(count.saturating_mul(per_row))
            .ok_or("projection byte bound exceeded")?;
        Ok(())
    }
}

fn metadata_bytes(fields: &[&str]) -> Result<usize> {
    if fields.iter().any(|s| s.len() > 4096) {
        return Err("projection metadata bound exceeded".into());
    }
    Ok(fields.iter().map(|s| s.len()).sum())
}

// Core checks each declared identity against its predecessors and scans the
// population for each declaration. Limit both comparisons and repeated bytes.
fn check_scans(count: usize, comparisons: usize, bytes: usize) -> Result<()> {
    if count.saturating_mul(comparisons) > 32_000_000
        || count.saturating_mul(bytes) > 2 * 1024 * 1024 * 1024
    {
        return Err("projection work bound exceeded".into());
    }
    Ok(())
}

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct FilePin {
    path: String,
    sha256: String,
}
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct Report {
    id: String,
    kind: String,
    path: String,
    sha256: String,
    baseline: String,
    producer: String,
    scope: String,
    cohort: String,
}
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct Manifest {
    version: u32,
    workspace: String,
    baseline: String,
    files: Vec<FilePin>,
    reports: Vec<Report>,
}

pub struct Review {
    workspace: PathBuf,
    root: PathBuf,
    // One immutable manifest per selected baseline in this session. Updates need a new ID.
    retained: BTreeMap<String, String>,
}
impl Review {
    pub fn open(workspace: &Path, evidence_root: &Path) -> io::Result<Self> {
        let workspace = workspace.canonicalize()?;
        let root = evidence_root.canonicalize()?;
        refuse_state(&root).map_err(|e| io::Error::new(io::ErrorKind::PermissionDenied, e))?;
        if !workspace.is_dir() || !root.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "review roots must be directories",
            ));
        }
        Ok(Self {
            workspace,
            root,
            retained: BTreeMap::new(),
        })
    }
    pub fn handle(&mut self, args: &str, out: &mut dyn Write) -> io::Result<()> {
        let start = Instant::now();
        let result = self.execute(args);
        let (status, text) = match result {
            Ok(s) => ("ok", s),
            Err(e) => ("refused", format!("REFUSED review: {e}")),
        };
        // Escape producer and error strings, including ESC, C1 and bidi controls.
        writeln!(out, "{}", safe(&text))?;
        writeln!(
            out,
            "review status={status} elapsed_us={}",
            start.elapsed().as_micros()
        )
    }
    fn execute(&mut self, args: &str) -> Result<String> {
        let a: Vec<_> = args.split_whitespace().collect();
        if a.is_empty() || a == ["help"] {
            return Ok(format!(
                "{HELP}\n{}\n{}\n{}",
                worthiness::HELP,
                packet::HELP,
                rigor::HELP
            ));
        }
        if a[0] == "trx" {
            if !(2..=3).contains(&a.len()) {
                return Err("usage: trx RELATIVE-PATH [CASE]".into());
            }
            let bytes = read_bound(&self.root, a[1])?;
            return trx(&bytes, "unbound", "direct", a.get(2).copied()).map(|p| {
                format!(
                    "unbound evidence={} bytes={} sha256={}\n{p}",
                    a[1],
                    bytes.len(),
                    hash(&bytes)
                )
            });
        }
        if a.len() < 2 || a.len() > 4 {
            return Err("usage: BASELINE tests|coverage|evals|proofs [REPORT [DETAIL]]".into());
        }
        let (m, _, stale) = self.load(a[0])?;
        self.project(&a, &m, stale)
    }

    // Both rendering and confirmation use the digest of these exact validated bytes.
    fn load(&mut self, baseline: &str) -> Result<(Manifest, String, bool)> {
        token(baseline)?;
        let bytes = read_bound(&self.root, &format!("{baseline}.json"))?;
        let digest = hash(&bytes);
        let m: Manifest = serde_json::from_slice(&bytes).map_err(|_| "invalid manifest JSON")?;
        if m.version != 1 || m.baseline != baseline || Path::new(&m.workspace) != self.workspace {
            return Err("manifest version, workspace or baseline mismatch".into());
        }
        if m.files.is_empty() || m.files.len() > 256 || m.reports.len() > 64 {
            return Err("manifest scope absent or over bound".into());
        }
        if let Some(old) = self.retained.get(baseline) {
            if old != &digest {
                return Err("immutable baseline manifest changed; use a new baseline ID".into());
            }
        }
        let mut seen = BTreeSet::new();
        let mut stale = false;
        for pin in &m.files {
            if !seen.insert(&pin.path) {
                return Err("duplicate content path".into());
            }
            valid_hash(&pin.sha256)?;
            // A missing or changed declared file is stale, an unsafe path is refused.
            relative(&pin.path)?;
            let b = read_bound(&self.workspace, &pin.path);
            match b {
                Ok(b) => stale |= hash(&b) != pin.sha256,
                Err(e) if e == "file unavailable" => stale = true,
                Err(e) => return Err(e),
            }
        }
        let mut ids = BTreeSet::new();
        for r in &m.reports {
            token(&r.id)?;
            metadata_bytes(&[&r.scope, &r.producer, &r.cohort])?;
            if !ids.insert(&r.id)
                || r.baseline != m.baseline
                || r.scope.is_empty()
                || r.producer.is_empty()
                || r.cohort.is_empty()
                || !matches!(
                    r.kind.as_str(),
                    "trx" | "cobertura" | "evals" | "proofs" | "worthiness" | "packet" | "rigor"
                )
            {
                return Err("duplicate report or incompatible report kind/scope/baseline".into());
            }
            valid_hash(&r.sha256)?;
            if hash(&read_bound(&self.root, &r.path)?) != r.sha256 {
                return Err("report digest mismatch".into());
            }
        }
        self.retained.insert(baseline.into(), digest.clone());
        Ok((m, digest, stale))
    }

    /// Evidence identity only. Require the same canonical root as the entry writer.
    pub fn disposition_pin(
        &mut self,
        workspace: &Path,
        baseline: &str,
    ) -> io::Result<(String, String)> {
        if workspace != self.workspace || workspace.canonicalize()? != self.workspace {
            return Err(io::Error::other("DISPOSITION_WORKSPACE"));
        }
        let (_, digest, stale) = self.load(baseline).map_err(io::Error::other)?;
        if stale {
            return Err(io::Error::other("DISPOSITION_STALE"));
        }
        Ok((hash(self.workspace.as_os_str().as_encoded_bytes()), digest))
    }

    /// Trusted local lineage for an explicit assignment writer. Never creates an assignment.
    /// Revalidates workspace content, manifest and all packet artifact pins on each call.
    pub fn packet_baseline(
        &mut self,
        workspace: &Path,
        baseline: &str,
        report: &str,
    ) -> io::Result<PacketBaseline> {
        if workspace.canonicalize()? != self.workspace {
            return Err(io::Error::other("PACKET_WORKSPACE"));
        }
        let (m, digest, stale) = self.load(baseline).map_err(io::Error::other)?;
        if stale {
            return Err(io::Error::other("PACKET_STALE"));
        }
        packet::baseline(&m, &digest, report, &self.root).map_err(io::Error::other)
    }

    fn project(&self, a: &[&str], m: &Manifest, stale: bool) -> Result<String> {
        let header = format!(
            "baseline={} {} declared_files={} (scope census supplied by producer)\n",
            m.baseline,
            if stale { "historical/stale" } else { "current" },
            m.files.len()
        );
        if matches!(a[1], "drift" | "risks" | "summary") {
            return rigor::project(a, m, &self.root).map(|s| header + &s);
        }
        if matches!(a[1], "packet" | "question") || a[1] == "readiness" && a.len() >= 3 {
            return packet::project(a, m, &self.root, stale).map(|s| header + &s);
        }
        match a[1] {
            "hold" => {
                return Ok(header
                    + "Hold: recorded in this view only; no obligation satisfied and no acceptance granted");
            }
            "readiness" => {
                return Ok(header
                    + "Hold: advisory only; mandatory obligations and disposition authority are not supplied to this read-only adapter");
            }
            "tests" | "coverage" | "evals" | "proofs" | "worthiness" => {}
            _ => {
                return Err(
                    "no acceptance/disposition/release authority; use hold or readiness".into(),
                );
            }
        }
        let kind = match a[1] {
            "tests" => "trx",
            "coverage" => "cobertura",
            v => v,
        };
        let reports: Vec<_> = m
            .reports
            .iter()
            .filter(|r| r.kind == kind && a.get(2).is_none_or(|id| r.id == *id))
            .collect();
        if reports.is_empty() {
            return Ok(header + "Not recorded: no compatible producer report");
        }
        if reports.len() != 1 {
            return Ok(header + "Select REPORT; incomparable producer cohorts are not pooled");
        }
        let r = reports[0];
        let b = read_bound(&self.root, &r.path)?;
        if hash(&b) != r.sha256 {
            return Err("report changed during read".into());
        }
        let detail = a.get(3).copied();
        let projection = match kind {
            "trx" => trx(&b, &m.baseline, &r.producer, detail)?,
            "cobertura" => coverage(&b, r, detail)?,
            "evals" => evals(&b, r, detail, &self.root)?,
            "proofs" => proofs(&b, r, detail, &m, &self.root)?,
            "worthiness" => {
                worthiness::project(&b, r, detail, &m, &self.root, &self.workspace, stale)?
            }
            _ => unreachable!(),
        };
        Ok(format!(
            "{header}report={} producer={} scope={} cohort={} evidence={} sha256={}\n{projection}",
            r.id, r.producer, r.scope, r.cohort, r.path, r.sha256
        ))
    }
}

const HELP: &str = "review evidence: trx RELATIVE-PATH [CASE]; BASELINE tests|coverage|evals|proofs [REPORT [DETAIL]]; BASELINE hold|readiness\nManifest EVIDENCE/BASELINE.json version=1: workspace=canonical absolute workspace, baseline=BASELINE, files=[{path,sha256}], reports=[{id,kind,path,sha256,baseline,producer,scope,cohort}]. All paths relative, all digests lowercase SHA256. Kind trx|cobertura|evals|proofs. Files declare the content scope; completeness is not inferred. Changed scope is historical; changed manifests/reports refuse. Raw trx is unbound and grants no readiness.\nEvals JSON: {dataset,input,route,rubric,budget,samples:[{id,result,cohort,evidence,evidence_sha256}]}; result passed|failed|ungraded|skipped|not_run. Each sample must match report cohort. Evidence is a relative retained file. evidence_sha256 is required unless evidence is the report itself.\nProofs JSON: {claim,revision,verifier,version,policy,policy_revision,artifact:{path,sha256},observations:[{id,order,baseline,workspace,content_digest,artifact_sha256,claim,revision,verifier,version,policy,policy_revision,outcome}]}; outcome verified|disproven|not_verified. content_digest=SHA256 of manifest-order path=sha256 plus newline entries. A reference alone is PresentNotVerified. No observation is synthesized.\nTRX DETAIL is testId; coverage DETAIL is filename:line; eval DETAIL is sample id; proof DETAIL is observation id. Hold/readiness never accept, waive, authorize or release. No files are written. Limits: 16 MiB/file, 250000 nodes/rows, depth 64. Paths/IDs are whitespace-delimited tokens.";

fn safe(s: &str) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if (c.is_control() && c != '\n' && c != '\t')
            || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
        {
            write!(out, "\\u{{{:x}}}", c as u32).expect("writing to String");
        } else {
            out.push(c);
        }
    }
    out
}
fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn valid_hash(s: &str) -> Result<()> {
    if s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        Ok(())
    } else {
        Err("invalid sha256".into())
    }
}
fn token(s: &str) -> Result<()> {
    if !s.is_empty()
        && s.len() <= 128
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        Ok(())
    } else {
        Err("invalid baseline/report ID".into())
    }
}
fn relative(s: &str) -> Result<()> {
    if s.is_empty()
        || s.len() > 512
        || s.contains([':', '\\'])
        || s.chars().any(char::is_control)
        || Path::new(s)
            .components()
            .any(|c| !matches!(c, Component::Normal(_)))
    {
        return Err("unsafe relative evidence path".into());
    }
    for part in s.split('/') {
        let stem = part.split('.').next().unwrap_or("").to_ascii_uppercase();
        if part.ends_with(['.', ' '])
            || matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || (stem.starts_with("COM") || stem.starts_with("LPT"))
                && stem.len() == 4
                && stem.as_bytes()[3].is_ascii_digit()
        {
            return Err("unsafe Windows path".into());
        }
    }
    Ok(())
}
fn refuse_state(path: &Path) -> Result<()> {
    // Metadata only: never open a lock or store. Check all ancestors so selecting
    // a child of a state directory cannot bypass the opt-in boundary.
    for dir in path.ancestors() {
        match fs::symlink_metadata(dir.join("store.lock")) {
            Ok(_) => return Err("local state directory with store.lock refused".into()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(_) => return Err("cannot establish absence of local state lock".into()),
        }
    }
    Ok(())
}
fn read_bound(root: &Path, rel: &str) -> Result<Vec<u8>> {
    relative(rel)?;
    refuse_state(root)?;
    let mut path = root.to_path_buf();
    for part in Path::new(rel).components() {
        path.push(part);
        if let Some(parent) = path.parent() {
            refuse_state(parent)?;
        }
        let meta = fs::symlink_metadata(&path).map_err(|_| "file unavailable")?;
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if meta.file_attributes() & 0x400 != 0 {
                return Err("reparse point refused".into());
            }
        }
        if meta.file_type().is_symlink() {
            return Err("symlink refused".into());
        }
    }
    let canonical = path.canonicalize().map_err(|_| "file unavailable")?;
    if !canonical.starts_with(root) {
        return Err("outside evidence root".into());
    }
    if let Some(parent) = canonical.parent() {
        refuse_state(parent)?;
    }
    let file = File::open(&canonical).map_err(|_| "file unavailable")?;
    if !file
        .metadata()
        .map_err(|_| "metadata unavailable")?
        .is_file()
    {
        return Err("not a regular file".into());
    }
    let mut bytes = Vec::new();
    file.take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "read failed")?;
    if bytes.len() as u64 > LIMIT {
        return Err("file exceeds 16 MiB bound".into());
    }
    Ok(bytes)
}

#[derive(Default)]
struct Node {
    name: String,
    attrs: BTreeMap<String, String>,
    text: String,
    parent: Option<usize>,
}
fn xml(b: &[u8]) -> Result<Vec<Node>> {
    let s = std::str::from_utf8(b).map_err(|_| "XML must be UTF-8")?;
    let mut reader = Reader::from_str(s);
    reader.config_mut().expand_empty_elements = true;
    let mut nodes: Vec<Node> = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    let mut remaining_text = LIMIT as usize;
    let mut append = |nodes: &mut [Node], stack: &[usize], text: &str| -> Result<()> {
        for &i in stack {
            if nodes[i].name == "UnitTestResult" {
                remaining_text = remaining_text
                    .checked_sub(text.len())
                    .ok_or("projection assertion text bound exceeded")?;
                nodes[i].text.push_str(text);
            }
        }
        Ok(())
    };
    loop {
        match reader.read_event().map_err(|_| "malformed XML")? {
            Event::Start(e) | Event::Empty(e) => {
                if nodes.len() >= ROW_LIMIT || stack.len() >= 64 {
                    return Err("XML row/depth bound exceeded".into());
                }
                if stack.is_empty() && !nodes.is_empty() {
                    return Err("multiple XML document roots".into());
                }
                let mut n = Node {
                    name: e.local_name().as_ref().to_string(),
                    parent: stack.last().copied(),
                    ..Default::default()
                };
                for a in e.attributes() {
                    let a = a.map_err(|_| "invalid XML attribute")?;
                    let k = a.key.as_ref().to_string();
                    let v = a
                        .normalized_value(quick_xml::XmlVersion::Implicit1_0)
                        .map_err(|_| "invalid XML attribute value")?
                        .into_owned();
                    if n.attrs.insert(k, v).is_some() {
                        return Err("duplicate XML attribute".into());
                    }
                }
                nodes.push(n);
                stack.push(nodes.len() - 1);
            }
            Event::End(_) => {
                stack.pop().ok_or("unbalanced XML")?;
            }
            Event::Text(e) => {
                let t = quick_xml::escape::unescape(e.as_ref()).map_err(|_| "invalid XML text")?;
                append(&mut nodes, &stack, &t)?;
            }
            Event::CData(e) => {
                append(&mut nodes, &stack, e.as_ref())?;
            }
            Event::GeneralRef(e) => {
                let raw = format!("&{};", e.as_ref());
                let t = quick_xml::escape::unescape(&raw).map_err(|_| "invalid XML entity")?;
                append(&mut nodes, &stack, &t)?;
            }
            Event::DocType(_) => return Err("DTD/entity declarations refused".into()),
            Event::Eof => break,
            _ => {}
        }
    }
    if !stack.is_empty() || nodes.is_empty() {
        return Err("incomplete XML".into());
    }
    Ok(nodes)
}
fn attr<'a>(n: &'a Node, k: &str) -> Result<&'a str> {
    n.attrs
        .get(k)
        .map(String::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("missing XML attribute {k}"))
}
fn trx(b: &[u8], baseline: &str, producer: &str, detail: Option<&str>) -> Result<String> {
    let nodes = xml(b)?;
    if nodes.first().is_none_or(|n| n.name != "TestRun") {
        return Err("expected TRX TestRun".into());
    }
    let invocation = attr(&nodes[0], "id")?;
    let common = metadata_bytes(&[producer, invocation, baseline])?;
    let mut budget = ProjectionBudget::new();
    let mut declared = BTreeSet::new();
    let mut attempts = Vec::new();
    let mut text = String::new();
    let mut executions = BTreeSet::new();
    let mut case_ordinals: BTreeMap<String, u64> = BTreeMap::new();
    let mut case_names: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for n in &nodes {
        if n.name == "UnitTestResult" {
            let fields = metadata_bytes(&[
                attr(n, "testId")?,
                attr(n, "testName")?,
                attr(n, "executionId")?,
            ])?;
            budget.charge::<TestAttemptObservation>(1, common + 2 * fields + 4, 0)?;
            case_names
                .entry(attr(n, "testId")?)
                .or_default()
                .insert(attr(n, "testName")?);
        } else if n.name == "UnitTest" {
            budget.charge::<String>(1, metadata_bytes(&[attr(n, "id")?])?, 0)?;
        }
    }
    for n in &nodes {
        if n.name == "UnitTest" && !case_names.contains_key(attr(n, "id")?) {
            declared.insert(attr(n, "id")?.to_string());
        }
        if n.name != "UnitTestResult" {
            continue;
        }
        let test_id = attr(n, "testId")?;
        let case = if case_names[test_id].len() > 1 {
            format!("{test_id}::{}", attr(n, "testName")?)
        } else {
            test_id.to_string()
        };
        declared.insert(case.clone());
        let execution = attr(n, "executionId")?;
        if !executions.insert(execution) {
            return Err("duplicate TRX execution ID".into());
        }
        let result = match attr(n, "outcome")? {
            "Passed" => TestAttemptResult::Passed,
            "Failed" => TestAttemptResult::Failed,
            "NotExecuted" => TestAttemptResult::NotRun,
            "Skipped" | "Inconclusive" => TestAttemptResult::Skipped,
            "Aborted" => TestAttemptResult::Cancelled,
            "Error" | "Timeout" => TestAttemptResult::Errored,
            _ => return Err("unsupported TRX outcome".into()),
        };
        let ordinal = case_ordinals.entry(case.clone()).or_default();
        *ordinal += 1;
        let ordinal = *ordinal;
        attempts.push(TestAttemptObservation {
            producer: producer.into(),
            invocation: invocation.into(),
            case: case.clone(),
            baseline: baseline.into(),
            occurrence_ordinal: ordinal,
            result,
            source: execution.into(),
        });
        if detail.is_some_and(|id| id == case || id == test_id) {
            text.push_str(&format!(
                "case={case} name={} attempt={} execution={execution} {result:?} assertion={}\n",
                n.attrs
                    .get("testName")
                    .map(String::as_str)
                    .unwrap_or("Not recorded"),
                ordinal,
                n.text
            ));
        }
    }
    if attempts.is_empty() && declared.is_empty() {
        return Err("TRX contains no declared cases or results".into());
    }
    if detail.is_some_and(|d| !declared.contains(d) && !case_names.contains_key(d)) {
        return Err("case not recorded".into());
    }
    let cases: Vec<_> = declared.iter().map(String::as_str).collect();
    let case_bytes: usize = cases.iter().map(|s| s.len()).sum();
    let attempt_bytes: usize = attempts.iter().map(|a| common + a.case.len()).sum();
    check_scans(
        cases.len(),
        cases.len() + attempts.len(),
        case_bytes + attempt_bytes,
    )?;
    let summary = project_test_invocation_summary(
        &TestInvocationSummarySelector {
            producer,
            invocation,
            baseline,
            declared_cases: &cases,
        },
        &attempts,
    )
    .map_err(|_| "conflicting test attempts")?;
    let counters=nodes.iter().find(|n|n.name=="Counters").map(|n|format!("producer Counters={:?} (retained as reported; result rows determine observed counts)\n",n.attrs)).unwrap_or_else(||"producer Counters=Not recorded\n".into());
    Ok(format!(
        "invocation={invocation} raw_results={} cases={} first={:?}\nfinal={:?}\n{counters}Attempt ordering is producer XML row order; chronology Not recorded. TRX NotExecuted is not_run; producer-specific skipped intent is Not recorded. Select CASE (testId) for assertion detail.\n{text}",
        attempts.len(),
        summary.final_results.total(),
        summary.first,
        summary.final_results
    ))
}

fn coverage(b: &[u8], r: &Report, detail: Option<&str>) -> Result<String> {
    let nodes = xml(b)?;
    if nodes[0].name != "coverage" {
        return Err("expected Cobertura coverage".into());
    }
    let common = metadata_bytes(&[
        &r.producer,
        &r.id,
        &r.baseline,
        &r.scope,
        &r.cohort,
        &r.path,
    ])?;
    let mut budget = ProjectionBudget::new();
    let mut file = "";
    let mut lines = Vec::new();
    let mut count = 0;
    for n in &nodes {
        if n.name == "class" {
            file = attr(n, "filename")?;
            relative(file)?;
        }
        if n.name != "line" {
            continue;
        }
        // Cobertura repeats method lines under class lines. Only the class census
        // supplies opportunities, otherwise the same source line is counted twice.
        if !n
            .parent
            .and_then(|i| nodes[i].parent)
            .is_some_and(|i| nodes[i].name == "class")
        {
            continue;
        }
        if file.is_empty() {
            return Err("coverage line without class filename".into());
        }
        let line = attr(n, "number")?
            .parse::<u64>()
            .map_err(|_| "invalid coverage line")?;
        let hits = attr(n, "hits")?
            .parse::<u64>()
            .map_err(|_| "invalid coverage hits")?;
        let (covered, total) = if n.attrs.get("branch").is_some_and(|v| v == "true") {
            let counts = attr(n, "condition-coverage")?
                .split('(')
                .nth(1)
                .and_then(|v| v.strip_suffix(')'))
                .ok_or("missing branch denominator")?;
            let (covered, total) = counts.split_once('/').ok_or("invalid branch denominator")?;
            (
                covered
                    .parse::<usize>()
                    .map_err(|_| "invalid branch count")?,
                total.parse::<usize>().map_err(|_| "invalid branch count")?,
            )
        } else {
            (0, 0)
        };
        if covered > total || total >= ROW_LIMIT - count {
            return Err("invalid/over-bound branch count".into());
        }
        count += total + 1;
        // Include the decimal line and aggregate slot suffix in every opportunity.
        let opportunity = file.len() + 64;
        budget.charge::<CoverageObservation>(
            total + 1,
            common + opportunity,
            160 + 6 * (opportunity + r.path.len()),
        )?;
        lines.push((file, line, hits, covered, total));
    }
    let mut rows = Vec::with_capacity(count);
    for (file, line, hits, covered, total) in lines {
        let id = format!("{file}:{line}");
        let mut add = |metric_kind, opportunity, covered| {
            rows.push(CoverageObservation {
                producer: r.producer.clone(),
                report: r.id.clone(),
                baseline: r.baseline.clone(),
                scope: r.scope.clone(),
                metric_kind,
                policy: r.cohort.clone(),
                opportunity,
                classification: if covered {
                    CoverageClassification::Covered
                } else {
                    CoverageClassification::Uncovered
                },
                source: r.path.clone(),
            })
        };
        add(CoverageMetricKind::Line, id.clone(), hits > 0);
        // Cobertura aggregates do not identify which individual branches were hit.
        for i in 0..total {
            add(
                CoverageMetricKind::Branch,
                format!("{id}:aggregate-slot-{i}"),
                i < covered,
            );
        }
    }
    let mut out = String::from(
        "Branch aggregate slots retain counts only; branch identity and exclusions Not recorded.\n",
    );
    for metric in [CoverageMetricKind::Line, CoverageMetricKind::Branch] {
        let p = project_coverage(
            &CoverageSelector {
                producer: &r.producer,
                report: &r.id,
                baseline: &r.baseline,
                scope: &r.scope,
                metric_kind: metric,
                policy: &r.cohort,
            },
            &rows,
        )
        .map_err(|_| "duplicate coverage opportunity")?;
        out.push_str(&format!("{metric:?} {p:?}\n"));
    }
    if let Some(id) = detail {
        if !rows.iter().any(|x| x.opportunity == id) {
            return Err("coverage source not recorded".into());
        }
        out.push_str(&format!("source={id} evidence={}\n", r.path));
    }
    Ok(out)
}

fn field<'a>(v: &'a Value, key: &str) -> Result<&'a str> {
    v.get(key)
        .and_then(Value::as_str)
        .filter(|v| !v.is_empty())
        .ok_or_else(|| format!("missing string {key}"))
}
fn number(v: &Value, key: &str) -> Result<u64> {
    v.get(key)
        .and_then(Value::as_u64)
        .ok_or_else(|| format!("missing integer {key}"))
}
fn json(b: &[u8]) -> Result<Value> {
    serde_json::from_slice(b).map_err(|_| "invalid producer JSON".into())
}
fn array<'a>(v: &'a Value, key: &str) -> Result<&'a Vec<Value>> {
    let a = v
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("missing array {key}"))?;
    if a.len() > ROW_LIMIT {
        return Err("producer row bound exceeded".into());
    }
    Ok(a)
}
fn evals(b: &[u8], r: &Report, detail: Option<&str>, root: &Path) -> Result<String> {
    let v = json(b)?;
    let mut rows = Vec::new();
    let mut names = Vec::new();
    let dataset = field(&v, "dataset")?;
    let input = field(&v, "input")?;
    let route = field(&v, "route")?;
    let rubric = field(&v, "rubric")?;
    let budget = field(&v, "budget")?;
    let samples = array(&v, "samples")?;
    let common = metadata_bytes(&[
        &r.producer,
        &r.cohort,
        &r.baseline,
        &r.baseline,
        dataset,
        input,
        route,
        rubric,
        budget,
        &r.path,
    ])?;
    let mut costs = ProjectionBudget::new();
    let mut name_bytes = 0;
    for sample in samples {
        let name = field(sample, "id")?;
        name_bytes += name.len();
        let fields = metadata_bytes(&[name, field(sample, "evidence")?])?;
        costs.charge::<EvaluationObservation>(1, common + fields, fields + 64)?;
    }
    check_scans(samples.len(), 3 * samples.len(), 3 * name_bytes)?;
    for sample in samples {
        if field(sample, "cohort")? != r.cohort {
            return Err("incompatible evaluation cohort".into());
        }
        let name = field(sample, "id")?;
        names.push(name);
        let result = match field(sample, "result")? {
            "passed" => EvaluatorResult::Passed,
            "failed" => EvaluatorResult::Failed,
            "ungraded" => EvaluatorResult::Ungraded,
            "skipped" => EvaluatorResult::Skipped,
            "not_run" => EvaluatorResult::NotRun,
            _ => return Err("unknown evaluation result".into()),
        };
        let evidence = field(sample, "evidence")?;
        let expected = if evidence == r.path {
            r.sha256.as_str()
        } else {
            field(sample, "evidence_sha256")?
        };
        valid_hash(expected)?;
        if hash(&read_bound(root, evidence)?) != expected {
            return Err("evaluation evidence digest mismatch".into());
        }
        rows.push(EvaluationObservation::new(
            &r.producer,
            &r.cohort,
            &r.baseline,
            &r.baseline,
            dataset,
            input,
            route,
            rubric,
            budget,
            name,
            0,
            result,
            evidence,
            &r.path,
        ));
    }
    let projection = project_eval_samples(
        &EvaluationSelector {
            producer: &r.producer,
            producer_version: &r.cohort,
            workspace_baseline: &r.baseline,
            content_baseline: &r.baseline,
            dataset,
            input,
            real_route: route,
            rubric_cohort: rubric,
            budget_cohort: budget,
            declared_samples: &names,
        },
        &rows,
        EvaluationAccess::ReadOnlyAuthorized,
    )
    .map_err(|_| "invalid evaluation population")?;
    if detail.is_some_and(|id| !names.contains(&id)) {
        return Err("sample not recorded".into());
    }
    let mut out = format!(
        "dataset={dataset} input={input} route={route} rubric={rubric} budget={budget} variability=Not recorded\n"
    );
    match projection {
        EvaluationProjection::NotRecorded => out.push_str("Not recorded"),
        EvaluationProjection::Recorded(p) => {
            out.push_str(&format!(
                "passed={} adjudicated={} samples={} ungraded={} skipped={} not_run={}\n",
                p.passed(),
                p.adjudicated(),
                p.samples().len(),
                p.samples()
                    .iter()
                    .filter(|s| s.result() == EvaluatorResult::Ungraded)
                    .count(),
                p.samples()
                    .iter()
                    .filter(|s| s.result() == EvaluatorResult::Skipped)
                    .count(),
                p.samples()
                    .iter()
                    .filter(|s| s.result() == EvaluatorResult::NotRun)
                    .count()
            ));
            for s in p.samples() {
                if detail.is_none_or(|id| id == s.name()) {
                    out.push_str(&format!(
                        "sample={} {:?} evidence={}\n",
                        s.name(),
                        s.result(),
                        s.evidence_target().unwrap_or("Not recorded")
                    ));
                }
            }
        }
    }
    Ok(out)
}
fn proofs(b: &[u8], r: &Report, detail: Option<&str>, m: &Manifest, root: &Path) -> Result<String> {
    let v = json(b)?;
    let artifact = v.get("artifact").ok_or("missing proof artifact pin")?;
    let artifact_path = field(artifact, "path")?;
    let artifact_hash = field(artifact, "sha256")?;
    let common = metadata_bytes(&[
        artifact_path,
        artifact_path,
        artifact_hash,
        &m.workspace,
        field(&v, "claim")?,
        field(&v, "verifier")?,
        field(&v, "version")?,
        field(&v, "policy")?,
        &r.path,
    ])?;
    let observations = array(&v, "observations")?;
    let mut costs = ProjectionBudget::new();
    for o in observations {
        let fields = metadata_bytes(&[
            field(o, "id")?,
            field(o, "baseline")?,
            field(o, "content_digest")?,
        ])?;
        costs.charge::<ProofVerificationObservation>(
            1,
            common + fields,
            fields + r.path.len() + 64,
        )?;
    }
    valid_hash(artifact_hash)?;
    if hash(&read_bound(root, artifact_path)?) != artifact_hash {
        return Err("proof artifact digest mismatch".into());
    }
    let scope = m
        .files
        .iter()
        .map(|f| format!("{}={}\n", f.path, f.sha256))
        .collect::<String>();
    let selector = ProofVerificationSelector {
        claim: ProofClaimRevision {
            claim: field(&v, "claim")?.into(),
            revision: number(&v, "revision")?,
        },
        artifact: ProofArtifactIdentity {
            artifact: artifact_path.into(),
            digest: artifact_hash.into(),
        },
        baseline: WorkspaceContentBaseline {
            workspace: m.workspace.clone(),
            content_revision: r.baseline.clone(),
            content_digest: hash(scope.as_bytes()),
        },
        verifier: ProofVerifierIdentity {
            verifier: field(&v, "verifier")?.into(),
            version: field(&v, "version")?.into(),
        },
        policy: ProofVerificationPolicy {
            policy: field(&v, "policy")?.into(),
            revision: number(&v, "policy_revision")?,
        },
    };
    let evidence = ProofEvidenceReference::AuthorizedOpaque {
        reference: artifact_path.into(),
    };
    let artifact = ProofArtifactRecord {
        identity: selector.artifact.clone(),
        evidence_reference: evidence.clone(),
    };
    let mut rows = Vec::new();
    for o in observations {
        if field(o, "workspace")? != m.workspace
            || field(o, "artifact_sha256")? != artifact_hash
            || field(o, "claim")? != selector.claim.claim
            || number(o, "revision")? != selector.claim.revision
            || field(o, "verifier")? != selector.verifier.verifier
            || field(o, "version")? != selector.verifier.version
            || field(o, "policy")? != selector.policy.policy
            || number(o, "policy_revision")? != selector.policy.revision
        {
            return Err("incompatible proof scope, artifact, verifier or policy".into());
        }
        let mut baseline = selector.baseline.clone();
        baseline.content_revision = field(o, "baseline")?.into();
        baseline.content_digest = field(o, "content_digest")?.into();
        valid_hash(&baseline.content_digest)?;
        if baseline.content_revision == r.baseline
            && baseline.content_digest != selector.baseline.content_digest
        {
            return Err("proof current content digest mismatch".into());
        }
        rows.push(ProofVerificationObservation {
            observation_id: field(o, "id")?.into(),
            observation_order: number(o, "order")?,
            claim: selector.claim.clone(),
            artifact: selector.artifact.clone(),
            baseline,
            verifier: selector.verifier.clone(),
            policy: selector.policy.clone(),
            outcome: match field(o, "outcome")? {
                "verified" => ProofVerificationOutcome::Verified,
                "disproven" => ProofVerificationOutcome::Disproven,
                "not_verified" => ProofVerificationOutcome::NotVerified,
                _ => return Err("unknown proof outcome".into()),
            },
            provenance: ProofVerificationProvenance {
                source: r.path.clone(),
                evidence_reference: evidence.clone(),
            },
        });
    }
    let p = project_proof_verifications(&selector, &[artifact], &rows)
        .map_err(|_| "conflicting proof observations")?;
    let mut out = format!(
        "claim={} revision={} verifier={} version={} policy={} state={:?} artifact={}\n",
        selector.claim.claim,
        selector.claim.revision,
        selector.verifier.verifier,
        selector.verifier.version,
        selector.policy.policy,
        p.state(),
        r.path
    );
    if detail.is_some_and(|id| !rows.iter().any(|o| o.observation_id == id)) {
        return Err("proof observation not recorded".into());
    }
    for o in p.history().observations() {
        if detail.is_none_or(|id| id == o.observation_id) {
            out.push_str(&format!(
                "observation={} baseline={} {:?} evidence={}\n",
                o.observation_id, o.baseline.content_revision, o.outcome, r.path
            ));
        }
    }
    Ok(out)
}
