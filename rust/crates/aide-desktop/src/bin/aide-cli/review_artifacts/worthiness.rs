//! Grain: one consideration, source assertion, and claimed execution link.
//! Links alone are claims. Authorized exact-bound stdout traces are producer
//! observations, never independent assertion verification.
use super::*;

pub(super) const HELP: &str = "BASELINE worthiness [REPORT [CONSIDERATION]]: manifest report kind=worthiness. JSON: {trx_report,environment,window,authorized_trace_producers?:[producer],considerations:[{id,reason,assertions:[{id,test_id,source,line,oracle,executions:[executionId]}]}]}. Source is a manifest-pinned workspace path; line is 1-based. Environment/window are explicit producer declarations, not independently measured. TRX report must share producer/scope/cohort. A matching execution alone never qualifies. Optional direct UnitTestResult/Output/StdOut lines use AIDE_ASSERTION_V1 followed by JSON {producer,run_id,assertion_id,test_id,execution_id,source,sha256,line,oracle,environment,window,result,runtime_ns?:u64,cost_microusd?:u64}. Each line is at most 4096 bytes; at most 4096 traces/report. Producer must equal the report producer and be explicitly authorized in the pinned assessment. All identity/source/oracle/context fields must match exactly; result Passed|Failed must equal the attempt outcome. Duplicate qualifying traces refuse. Authorization policy and trace execution provenance remain producer declarations within the explicitly authorized evidence root, not independent attestation. Runtime is per oracle in ns, cost in microUSD; overlapping measurements are not additive and missing values are Not recorded. A missing mapping is not zero coverage. Redundant candidates are advisory and never deleted. Historical source bytes are not reconstructed from changed workspace files.";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Assessment {
    #[serde(default)]
    authorized_trace_producers: Vec<String>,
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

// Grain: one oracle result observed by an explicitly authorized producer for
// one exact attempt. Runtime and spend are per-result, never summed across
// potentially overlapping assertions. Authorization is pinned input policy,
// not cryptographic attestation or a permission granted by this reader.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Trace {
    producer: String,
    run_id: String,
    assertion_id: String,
    test_id: String,
    execution_id: String,
    source: String,
    sha256: String,
    line: usize,
    oracle: String,
    environment: String,
    window: String,
    result: String,
    runtime_ns: Option<u64>,
    cost_microusd: Option<u64>,
}

fn traces(bytes: &[u8]) -> Result<BTreeMap<String, Vec<Trace>>> {
    // The shared parser already validates XML and resource bounds. Read only
    // direct TRX attempt stdout: error messages and unrelated nested XML cannot
    // substitute for the instrumentation channel.
    let mut reader = Reader::from_str(std::str::from_utf8(bytes).map_err(|_| "invalid TRX UTF-8")?);
    reader.config_mut().expand_empty_elements = true;
    let mut stack = Vec::new();
    let mut execution = String::new();
    let mut stdout = String::new();
    let mut result: BTreeMap<String, Vec<Trace>> = BTreeMap::new();
    let mut count = 0;
    loop {
        match reader.read_event().map_err(|_| "invalid trace XML")? {
            Event::Start(e) => {
                let name = e.local_name().as_ref().to_string();
                if name == "UnitTestResult" {
                    for a in e.attributes() {
                        let a = a.map_err(|_| "invalid trace attribute")?;
                        if a.key.as_ref() == "executionId" {
                            execution = a
                                .normalized_value(quick_xml::XmlVersion::Implicit1_0)
                                .map_err(|_| "invalid trace execution")?
                                .into_owned();
                        }
                    }
                }
                stack.push(name);
            }
            Event::Text(e)
                if stack == ["TestRun", "Results", "UnitTestResult", "Output", "StdOut"] =>
            {
                stdout.push_str(
                    &quick_xml::escape::unescape(e.as_ref()).map_err(|_| "invalid trace text")?,
                );
            }
            Event::CData(e)
                if stack == ["TestRun", "Results", "UnitTestResult", "Output", "StdOut"] =>
            {
                stdout.push_str(e.as_ref())
            }
            Event::GeneralRef(e)
                if stack == ["TestRun", "Results", "UnitTestResult", "Output", "StdOut"] =>
            {
                stdout.push_str(
                    &quick_xml::escape::unescape(&format!("&{};", e.as_ref()))
                        .map_err(|_| "invalid trace entity")?,
                );
            }
            Event::End(_) => {
                if stack == ["TestRun", "Results", "UnitTestResult", "Output", "StdOut"] {
                    for line in stdout.lines() {
                        if let Some(json) = line.strip_prefix("AIDE_ASSERTION_V1 ") {
                            count += 1;
                            if count > 4096 || json.len() > 4096 {
                                return Err("assertion trace bound exceeded".into());
                            }
                            let t: Trace = serde_json::from_str(json)
                                .map_err(|_| "invalid assertion trace")?;
                            metadata_bytes(&[
                                &t.producer,
                                &t.run_id,
                                &t.assertion_id,
                                &t.test_id,
                                &t.execution_id,
                                &t.source,
                                &t.sha256,
                                &t.oracle,
                                &t.environment,
                                &t.window,
                                &t.result,
                            ])?;
                            result.entry(execution.clone()).or_default().push(t);
                        }
                    }
                    stdout.clear();
                }
                stack.pop();
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(result)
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
    if a.authorized_trace_producers.len() > 64 {
        return Err("trace authorization bound exceeded".into());
    }
    for p in &a.authorized_trace_producers {
        token(p)?;
    }
    let traces = traces(&trx_bytes)?;
    let invocation = attr(&nodes[0], "id")?;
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
                let matching: Vec<_> = traces
                    .get(e)
                    .into_iter()
                    .flatten()
                    .filter(|t| {
                        a.authorized_trace_producers.contains(&t.producer)
                            && t.producer == report.producer
                            && t.run_id == invocation
                            && t.assertion_id == s.id
                            && t.test_id == s.test_id
                            && t.execution_id == *e
                            && t.source == s.source
                            && t.sha256 == pin.sha256
                            && t.line == s.line
                            && t.oracle == s.oracle
                            && t.environment == a.environment
                            && t.window == a.window
                            && !["Not recorded", ""].contains(&a.environment.as_str())
                            && !["Not recorded", ""].contains(&a.window.as_str())
                            && ["Passed", "Failed"].contains(&t.result.as_str())
                            && n.attrs.get("outcome") == Some(&t.result)
                    })
                    .collect();
                if matching.len() > 1 {
                    return Err("duplicate qualifying assertion trace".into());
                }
                if selected {
                    if let Some(t) = matching.first() {
                        out.push_str(&format!("observed assertion={} execution={} result={} trace_producer={} producer-policy=pinned-assessment evidence={} runtime_ns={} cost={} (producer-observed, not independently attested)\n",
                            s.id, e, t.result, t.producer, report.path,
                            t.runtime_ns.map(|v| v.to_string()).unwrap_or_else(|| "Not recorded".into()),
                            t.cost_microusd.map(|v| format!("{v} microUSD")).unwrap_or_else(|| "Not recorded".into())));
                        if t.runtime_ns.is_none() || t.cost_microusd.is_none() {
                            out.push_str("efficiency concern: incomplete measurements; producer did not record runtime or monetary cost; overlapping oracle intervals are not additive\n");
                        }
                    } else {
                        out.push_str("observed assertion execution=Not recorded: no authorized exact-bound oracle trace; matching test identity alone is insufficient; efficiency concern: no qualified runtime/cost\n");
                    }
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
    out.push_str("Failure then retry success may suggest flakiness; established nondeterminism=Not recorded. Trace runtime/cost is producer-observed per oracle when present; TRX test duration is not oracle runtime. Consideration census is declared, completeness not verified.\n");
    Ok(out)
}
