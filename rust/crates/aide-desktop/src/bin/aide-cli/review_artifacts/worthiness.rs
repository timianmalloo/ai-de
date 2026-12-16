//! Grain: one consideration, source assertion, and claimed execution link.
//! All links are producer observations, never independent assertion verification.
use super::*;

pub(super) const HELP: &str = "BASELINE worthiness [REPORT [CONSIDERATION]]: manifest report kind=worthiness. JSON: {trx_report,environment,window,considerations:[{id,reason,assertions:[{id,test_id,source,line,oracle,executions:[executionId]}]}]}. Source is a manifest-pinned workspace path; line is 1-based. Environment/window are explicit producer declarations, not independently measured. TRX report must share producer/scope/cohort. Every link remains a producer claim; neither source text nor a matching TRX execution proves that the assertion ran. A missing mapping is not zero coverage. Redundant candidates are advisory and never deleted. Historical source bytes are not reconstructed from changed workspace files.";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Assessment {
    trx_report: String,
    environment: String,
    window: String,
    considerations: Vec<Consideration>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Consideration {
    id: String,
    reason: String,
    assertions: Vec<Assertion>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Assertion {
    id: String,
    test_id: String,
    source: String,
    line: usize,
    oracle: String,
    executions: Vec<String>,
}

pub(super) fn project(
    bytes: &[u8],
    r: &Report,
    detail: Option<&str>,
    m: &Manifest,
    root: &Path,
    workspace: &Path,
    stale: bool,
) -> Result<String> {
    let a: Assessment = serde_json::from_slice(bytes).map_err(|_| "invalid worthiness JSON")?;
    metadata_bytes(&[&a.environment, &a.window])?;
    if a.environment.trim().is_empty() || a.window.trim().is_empty() {
        return Err("environment/window absent; use explicit Not recorded".into());
    }
    if a.considerations.len() > 4096 {
        return Err("worthiness row bound exceeded".into());
    }
    let report = m
        .reports
        .iter()
        .find(|t| t.id == a.trx_report && t.kind == "trx")
        .ok_or("worthiness TRX report not recorded")?;
    if report.scope != r.scope || report.cohort != r.cohort || report.producer != r.producer {
        return Err("incomparable worthiness/TRX scope, cohort or producer".into());
    }
    let trx_bytes = read_bound(root, &report.path)?;
    if hash(&trx_bytes) != report.sha256 {
        return Err("TRX changed during read".into());
    }
    // Reuse all existing TRX identity, outcome and resource checks.
    let summary = trx(&trx_bytes, &m.baseline, &report.producer, None)?;
    let nodes = xml(&trx_bytes)?;
    let attempts: BTreeMap<_, _> = nodes
        .iter()
        .filter(|n| n.name == "UnitTestResult")
        .map(|n| Ok((attr(n, "executionId")?, n)))
        .collect::<Result<_>>()?;
    let passed = attempts
        .values()
        .filter(|n| n.attrs.get("outcome").is_some_and(|v| v == "Passed"))
        .count();
    let failed = attempts
        .values()
        .filter(|n| n.attrs.get("outcome").is_some_and(|v| v == "Failed"))
        .count();
    let mut out = format!(
        "worthiness baseline={} environment={} window={} (producer-declared; comparability not independently verified)\npassed={passed} denominator={} failed={failed} (all TRX attempt rows; not case rate)\nverified assertion execution=Not recorded; mappings and execution links below are producer claims\n{summary}",
        m.baseline,
        a.environment,
        a.window,
        attempts.len()
    );
    let mut ids = BTreeSet::new();
    let mut assertion_ids = BTreeSet::new();
    let mut oracles = BTreeMap::new();
    let mut mapped = BTreeSet::new();
    let mut budget = ProjectionBudget::new();
    let mut sources = BTreeMap::new();
    if detail.is_some_and(|id| !a.considerations.iter().any(|c| c.id == id)) {
        return Err("consideration not recorded".into());
    }
    for c in &a.considerations {
        token(&c.id)?;
        if !ids.insert(&c.id) || c.reason.trim().is_empty() {
            return Err("duplicate consideration or missing reason".into());
        }
        metadata_bytes(&[&c.reason])?;
        let selected = detail.is_none_or(|id| id == c.id);
        if selected {
            out.push_str(&format!("consideration={} reason={}\n", c.id, c.reason));
        }
        if c.assertions.is_empty() && selected {
            out.push_str(&format!("missing consideration={}: no demonstrated target assertion; execution of a green test alone is insufficient\n", c.id));
        }
        for s in &c.assertions {
            token(&s.id)?;
            if !assertion_ids.insert(&s.id) || s.oracle.trim().is_empty() || s.line == 0 {
                return Err("duplicate assertion or absent source/oracle".into());
            }
            budget.charge::<Assertion>(
                1,
                metadata_bytes(&[&s.source, &s.oracle, &s.test_id])?,
                0,
            )?;
            let pin = m
                .files
                .iter()
                .find(|p| p.path == s.source)
                .ok_or("assertion source outside pinned scope")?;
            if !sources.contains_key(&s.source) {
                let bytes = read_bound(workspace, &s.source)?;
                budget.charge::<u8>(bytes.len(), 0, 0)?;
                let digest = hash(&bytes);
                let text = String::from_utf8(bytes).map_err(|_| "assertion source not UTF-8")?;
                budget.charge::<String>(text.lines().count(), 0, 0)?;
                let lines: Vec<String> = text.lines().map(str::to_owned).collect();
                sources.insert(s.source.clone(), (digest, lines));
            }
            let (digest, lines) = &sources[&s.source];
            // Changed workspaces cannot supply the old source bytes. Preserve the
            // pinned historical assessment without displaying replacement source.
            let source_text = if *digest == pin.sha256 {
                lines
                    .get(s.line - 1)
                    .map(String::as_str)
                    .ok_or("assertion line outside source")?
            } else if stale {
                "Not recorded: historical source bytes unavailable"
            } else {
                return Err("assertion source changed during read".into());
            };
            budget.charge::<u8>(source_text.len(), 0, 0)?;
            if selected {
                out.push_str(&format!(
                    "assertion={} source={}:{} sha256={} oracle={} source_text={}\n",
                    s.id, s.source, s.line, pin.sha256, s.oracle, source_text
                ));
            }
            let key = (&s.source, s.line, &s.oracle, &s.test_id);
            if let Some(prior) = oracles.insert(key, &s.id) {
                if selected {
                    out.push_str(&format!("redundant candidate={} with={prior}: same source/oracle/test; efficiency measurement=Not recorded; no deletion authorized\n", s.id));
                }
            }
            let mut seen = BTreeSet::new();
            for e in &s.executions {
                budget.charge::<String>(1, e.len(), 0)?;
                if !seen.insert(e) {
                    return Err("duplicate assertion execution link".into());
                }
                let n = attempts
                    .get(e.as_str())
                    .ok_or("assertion execution not recorded in TRX")?;
                if attr(n, "testId")? != s.test_id {
                    return Err("assertion execution test identity mismatch".into());
                }
                mapped.insert(e.as_str());
                if selected {
                    out.push_str(&format!(
                        "producer-claimed assertion={} execution={} outcome={} evidence={}\n",
                        s.id,
                        e,
                        attr(n, "outcome")?,
                        report.path
                    ));
                }
            }
            if s.executions.is_empty() && selected {
                out.push_str("assertion execution=Not recorded\n");
            }
        }
    }
    for (e, n) in &attempts {
        if !mapped.contains(e) {
            out.push_str(&format!(
                "unmapped execution={e} test={} target assertion=Not recorded\n",
                attr(n, "testId")?
            ));
        }
    }
    out.push_str("Failure then retry success may suggest flakiness; established nondeterminism=Not recorded. Duration/cost measurements=Not recorded. Consideration census is declared, completeness not verified.\n");
    Ok(out)
}
