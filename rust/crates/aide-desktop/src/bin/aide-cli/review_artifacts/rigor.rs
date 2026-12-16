//! Read-only rigor bounded context. Grain: one producer-mapped consideration,
//! one retained source range, or one ordered disposition observation. History is
//! append-only within an immutable baseline, never an accepted work assignment.
//! Literal comparisons are non-additive and do not establish semantic equivalence.
use super::*;
use std::fmt::Write as _;

pub(super) const HELP: &str = "BASELINE drift|risks|summary REPORT [CONSIDERATION]. Manifest kind=rigor pins JSON {version:1,references:[{id,role,path,sha256,revision,authority,start,end}],considerations:[{id,intent:ID|null,observed:ID|null,contradicts:[ID],tests:[ID],diagrams:[ID],uncertainty,impact,owner,category}],history:[{finding,order,action,reason,baseline,links:[ID]}],omissions:[text]}. Roles requirement|architecture|design|implementation|test|diagram|attempt; authority accepted|exploratory|proposed. References are retained UTF-8 copies under the authorized evidence root, exact SHA256, explicit revision, 1-based inclusive lines. Max 256 references, 4096 considerations/history rows, 4096 bytes/text, 16 MiB total referenced bytes. Comparisons use exact selected text: equal=aligned, different=changed, missing observed=missing, absent/nonaccepted intent=unassessed. Contradicted means the observed text exactly matches a producer-mapped counterexample reference; mappings remain producer claims, never semantic verification. Tests/diagrams/attempts are source drill-through, not execution certification. History actions proposed|dismissed|deferred|promoted|revisited need a reason and evidence links, and grant no authority. No history is written; new history requires a new immutable baseline. Summary is deterministic observed text, no model-authored explanation or accomplishment inferred.";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rigor {
    version: u32,
    references: Vec<Reference>,
    considerations: Vec<Consideration>,
    history: Vec<History>,
    omissions: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reference {
    id: String,
    role: String,
    path: String,
    sha256: String,
    revision: String,
    authority: String,
    start: usize,
    end: usize,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Consideration {
    id: String,
    intent: Option<String>,
    observed: Option<String>,
    contradicts: Vec<String>,
    tests: Vec<String>,
    diagrams: Vec<String>,
    uncertainty: String,
    impact: String,
    owner: String,
    category: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct History {
    finding: String,
    order: u64,
    action: String,
    reason: String,
    baseline: String,
    links: Vec<String>,
}

fn text(s: &str) -> Result<()> {
    if s.trim().is_empty() || s.len() > 4096 {
        return Err("rigor required text absent or over bound".into());
    }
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
    .any(|p| lower.contains(p))
    {
        return Err("rigor credential-shaped value refused".into());
    }
    Ok(())
}
// Scan all values, including fields not rendered by the selected view.
fn scan(v: &Value) -> Result<()> {
    match v {
        Value::String(s) => text(s),
        Value::Array(a) => {
            for v in a {
                scan(v)?;
            }
            Ok(())
        }
        Value::Object(o) => {
            for v in o.values() {
                scan(v)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

pub(super) fn project(a: &[&str], m: &Manifest, root: &Path) -> Result<String> {
    let id = a.get(2).ok_or("select rigor REPORT")?;
    let r = m
        .reports
        .iter()
        .find(|r| r.id == *id && r.kind == "rigor")
        .ok_or("rigor report not recorded")?;
    for value in [&r.producer, &r.scope, &r.cohort, &r.path] {
        text(value)?;
    }
    let bytes = read_bound(root, &r.path)?;
    if hash(&bytes) != r.sha256 {
        return Err("rigor report changed during read".into());
    }
    let value: Value = serde_json::from_slice(&bytes).map_err(|_| "invalid rigor JSON")?;
    scan(&value)?;
    let p: Rigor = serde_json::from_value(value).map_err(|_| "invalid rigor schema")?;
    if p.version != 1
        || p.references.len() > 256
        || p.considerations.len() > 4096
        || p.history.len() > 4096
        || p.omissions.len() > 256
    {
        return Err("rigor version or row bound".into());
    }
    let mut refs = BTreeMap::new();
    let mut total = 0usize;
    for reference in &p.references {
        token(&reference.id)?;
        valid_hash(&reference.sha256)?;
        if !matches!(
            reference.role.as_str(),
            "requirement"
                | "architecture"
                | "design"
                | "implementation"
                | "test"
                | "diagram"
                | "attempt"
        ) || !matches!(
            reference.authority.as_str(),
            "accepted" | "exploratory" | "proposed"
        ) {
            return Err("rigor reference role/authority".into());
        }
        let b = read_bound(root, &reference.path)?;
        total = total.saturating_add(b.len());
        if total > LIMIT as usize {
            return Err("rigor reference byte bound".into());
        }
        if hash(&b) != reference.sha256 {
            return Err("rigor reference digest mismatch".into());
        }
        let content = std::str::from_utf8(&b).map_err(|_| "rigor reference not UTF-8")?;
        // Entire retained file is scanned, not only the selected excerpt.
        let lower = content.to_ascii_lowercase();
        for line in lower.lines() {
            if !line.trim().is_empty() {
                text(line)?;
            }
        }
        if reference.start == 0
            || reference.end < reference.start
            || reference.end > content.lines().count()
        {
            return Err("rigor source range invalid".into());
        }
        let excerpt = content
            .lines()
            .skip(reference.start - 1)
            .take(reference.end - reference.start + 1)
            .collect::<Vec<_>>()
            .join("\n");
        text(&excerpt)?;
        if refs
            .insert(reference.id.as_str(), (reference, excerpt))
            .is_some()
        {
            return Err("duplicate rigor reference".into());
        }
    }
    let lookup = |id: &str| {
        refs.get(id)
            .ok_or_else(|| "rigor reference not recorded".to_string())
    };
    let mut ids = BTreeSet::new();
    for c in &p.considerations {
        token(&c.id)?;
        if !ids.insert(c.id.as_str())
            || c.contradicts.len() > 256
            || c.tests.len() > 256
            || c.diagrams.len() > 256
        {
            return Err("rigor consideration identity or link bound".into());
        }
        if let Some(id) = &c.intent {
            if !matches!(
                lookup(id)?.0.role.as_str(),
                "requirement" | "architecture" | "design"
            ) {
                return Err("rigor intent role".into());
            }
        }
        if let Some(id) = &c.observed {
            if !matches!(lookup(id)?.0.role.as_str(), "implementation" | "attempt") {
                return Err("rigor observed role".into());
            }
        }
        for id in &c.contradicts {
            lookup(id)?;
        }
        for id in &c.tests {
            if lookup(id)?.0.role != "test" {
                return Err("rigor test role".into());
            }
        }
        for id in &c.diagrams {
            if lookup(id)?.0.role != "diagram" {
                return Err("rigor diagram role".into());
            }
        }
    }
    let mut orders = BTreeMap::new();
    for h in &p.history {
        if !ids.contains(h.finding.as_str())
            || !matches!(
                h.action.as_str(),
                "proposed" | "dismissed" | "deferred" | "promoted" | "revisited"
            )
            || h.order == 0
            || h.links.is_empty()
            || h.links.len() > 256
        {
            return Err("rigor history identity/action/links".into());
        }
        token(&h.baseline)?;
        if orders
            .insert(&h.finding, h.order)
            .is_some_and(|last| last >= h.order)
        {
            return Err("rigor history order must increase".into());
        }
        for id in &h.links {
            lookup(id)?;
        }
    }
    let mut budget = ProjectionBudget::new();
    let mut out = format!(
        "rigor report={} sha256={} producer={} scope={} cohort={}\nProducer-mapped literal comparison; not semantic verification. No accepted work or mitigation executed. Model-authored explanation: none.\n",
        r.id, r.sha256, r.producer, r.scope, r.cohort
    );
    if p.considerations.is_empty() {
        out.push_str("Not recorded: no considerations\n");
    }
    let selected = a.get(3).copied();
    if selected.is_some_and(|s| !ids.contains(s)) {
        return Err("rigor consideration not recorded".into());
    }
    for c in p
        .considerations
        .iter()
        .filter(|c| selected.is_none_or(|id| c.id == id))
    {
        let intent = c.intent.as_deref().map(&lookup).transpose()?;
        let actual = c.observed.as_deref().map(&lookup).transpose()?;
        let fields = intent.map_or(0, |(_, s)| s.len())
            + actual.map_or(0, |(_, s)| s.len())
            + c.id.len()
            + c.category.len()
            + c.impact.len()
            + c.uncertainty.len()
            + c.owner.len()
            + c.tests
                .iter()
                .chain(&c.diagrams)
                .map(String::len)
                .sum::<usize>();
        budget.charge::<Consideration>(1, fields, fields)?;
        let state = match (intent, actual) {
            (None, _) => "unassessed",
            (Some((i, _)), _) if i.authority != "accepted" => "unassessed",
            (_, None) => "missing",
            (Some((_, i)), Some((_, o))) if i == o => "aligned",
            (_, Some((_, o))) if c.contradicts.iter().any(|id| refs[id.as_str()].1 == *o) => {
                "contradicted"
            }
            _ => "changed",
        };
        writeln!(out,"consideration={} comparison={} intended={} observed={} category={} impact={} uncertainty={} proposed_owner={} drill={} drift {} {}",c.id,state,intent.map_or("Not recorded",|(_,s)|s.as_str()),actual.map_or("Not recorded",|(_,s)|s.as_str()),c.category,c.impact,c.uncertainty,c.owner,m.baseline,r.id,c.id).unwrap();
        writeln!(
            out,
            "tests={} diagrams={}",
            if c.tests.is_empty() {
                "Not recorded".into()
            } else {
                c.tests.join(",")
            },
            if c.diagrams.is_empty() {
                "Not recorded".into()
            } else {
                c.diagrams.join(",")
            }
        )
        .unwrap();
        for h in p.history.iter().filter(|h| h.finding == c.id) {
            let fields =
                h.reason.len() + h.baseline.len() + h.links.iter().map(String::len).sum::<usize>();
            budget.charge::<History>(1, fields, fields)?;
            writeln!(
                out,
                "history order={} action={} reason={} baseline={} {} links={}",
                h.order,
                h.action,
                h.reason,
                h.baseline,
                if h.baseline == m.baseline {
                    "same baseline"
                } else {
                    "historical decision; revisit against selected baseline"
                },
                h.links.join(",")
            )
            .unwrap();
        }
        if !p.history.iter().any(|h| h.finding == c.id) {
            out.push_str("disposition=Not recorded\n");
        }
    }
    // Exact retained references remain available in every view and detail query.
    for (id, (reference, excerpt)) in &refs {
        budget.charge::<Reference>(
            1,
            excerpt.len() + reference.path.len() + reference.revision.len(),
            512,
        )?;
        writeln!(out,"reference={} role={} authority={} revision={} baseline={} source={}:{}-{} sha256={}\n{}",id,reference.role,reference.authority,reference.revision,m.baseline,reference.path,reference.start,reference.end,reference.sha256,excerpt).unwrap();
    }
    writeln!(out,"failed/omitted checks and remaining uncertainty: {:?}; no execution outcome inferred from source",p.omissions).unwrap();
    Ok(out)
}
