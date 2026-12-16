---
id: kb-rust-factory-measurement
title: "Evidence, metrics and qualification fixtures for AI-DE"
type: knowledge
status: in-review
owner: "@timianmalloo"
phase: discovery
tags: [evals, proof, coverage, metrics]
links:
  - { to: kb-rust-ai-software-factory, rel: relates-to }
  - { to: kb-operational-and-test-dashboards, rel: relates-to }
  - { to: kb-agentic-session-observability, rel: relates-to }
review-by: "2027-03-10"
summary: >-
  Defines candidate result grains and denominators, illustrates a review report, and lists
  how to quantify workbench improvement without turning absence of telemetry into success.
---

# Evidence and measurements

[Overview](../../../previews/knowledge/rust-ai-software-factory/index.html) · [Sources](../../../previews/knowledge/rust-ai-software-factory/sources.html) · [Open questions](../../../previews/knowledge/rust-ai-software-factory/open-questions.html)

**Inferred domain sketch, not a schema.** In Authoring, a notebook revision is the immutable input reference for preparation. In Execution, an attempt preserves that input, actual route and ordered observations. In Understanding, an index snapshot binds the facts about a checkout and its scope. In Assurance, a claim has evidence and a disposition; independent verification is not a mutation of the original report. Layout is outside these records. This follows the model in the [Workbench Loops spec](../../../docs/specs/workbench-loops-ux.html) and extends its measurement framing for the proposed overview.

## Do not mix the grains

| Evidence surface | One observation is exactly | Measures and what must not be added |
|---|---|---|
| **Test result** | One case attempt in a named runner invocation, suite/target and exact checkout snapshot. Keep retry order. | Pass/fail/error/skipped counts are additive only over disjoint cases or attempts at the stated grain. Report both first-attempt and final outcomes for retries; `passed / (passed + failed + errored)` is a candidate decisive-result rate, not total-suite coverage. Always show skipped, cancelled and not run separately. |
| **Coverage** | One recorded eligible/covered opportunity or one source report at a declared adapter grain, metric kind, scope and snapshot. | Rates are non-additive. Show `covered / eligible`, line and branch separately, and exclusions, generated code and changed-scope policy. Union matching opportunities across shards, not percentages or duplicate instrumented lines. If no compatible denominator exists, show not measured. |
| **Eval** | One suite-revision/case/sample outcome in an exact input, route, fixture and evaluator/rubric cohort. | Show `passed / adjudicated`, sample size, ungraded/skipped/not run, repeated samples and variability; don't pool incompatible cases, rubric versions, tool access or budgets. Compare paired outcomes, observed spend/tokens and latency, with intervals when justified by the sample design. |
| **Proof verification** | One verification observation for one versioned claim and artifact identity, at known scope and time. | Distinguish evidence present, verified, disproven, stale and not verified. A source/test path or a digest identifies evidence; it does not establish that the check is relevant or correct. A summary is derived from these observations. |
| **Index coverage** | One snapshot plus the requested and examined scopes for one extractor version/configuration. | Show readable/indexed/skipped scopes and disclosed category limits, not invented perfect coverage. A filtered view's node count and an index's source coverage are not the same measure. |
| **Run time and spend** | One attempt event/span or attributable provider-reported usage observation in its native units. | Duration in ms; p50 and p95 are non-additive. Sum disjoint attributable usage only; native subscription usage or a missing provider supply is **not recorded**, not zero cost. |

**History and compatibility (Inferred).** Retain producer version, scope, revision (including dirty state), configuration and source artifact reference as recorded. If a judge, adapter or coverage rule changes, start a new cohort; don't overwrite what an older report meant. Separate stable aggregate dimensions from candidate result rows; derive latest status and distributions. Where possible, retain the original result under its retention policy so a derived report can be rebuilt. A join that needs a missing commit, case identity, source span or coverage kind must say so.

## An illustrative Review surface

No values below were measured. The sample shows what a specialist could drill into without searching a wall of logs.

| Signal | Example card | Drill-through |
|---|---|---|
| **Test passes** | 24 pass, 0 fail, 2 skipped; 1 first-attempt failure then pass | Invocation, environment, case IDs, retries and scoped output |
| **Changed-branch coverage** | 5 of 6 eligible changed branches exercised; one branch unexercised | Exact file/revision, missed branch, excluded/generated entries and report producer |
| **Eval** | 7 of 8 planned cases adjudicated; 6 of those 7 passed. Degraded-network case not run. | Dataset, harness/model, rubric, sample outputs, budget, reason for missing result |
| **Proof** | “One send after reconnect”: verification missing | Claim, expected oracle, attempt receipt, artifact version and verification history |
| **Disposition** | Needs evidence: human decision pending | Named obligation, approval authority and the prior decision on the baseline |

Do not roll these cards into a universal “readiness score.” A reviewer may find an untested branch irrelevant to the obligation, or reject a fully covered change where the oracle cannot fail. Keep that judgment explicit and separate from the facts.

## Measure the step beyond the CLI

| Scenario | Read back from | What would disconfirm a win |
|---|---|---|
| Open a large, cold workspace and start a draft while indexing; switch back from a map. | Normal-path first-use span, content snapshot, query duration, coverage counters, input/render latency and task observation. Compare p50/p95 distributions, cold and warm, after recording build, hardware and sample count. | Slower first use, focus loss or more wrong source attributions at comparable scope. The Rust spec's **1,500 visible nodes** is a provisional fixture size, not a scale result. |
| Explain a dependency and tell a known missed edge from an absent dependency. | Fixture labels plus click-to-source, coverage, provenance and keyboard path telemetry. Compare time and correctness against CLI/editor search. | Operators confidently report a scoped or unsupported edge as absent; a keyboard user cannot reach equivalent details. |
| Compare two qualified routes and recover after an interrupted receipt. | Prepared input/route identities and observed transcript/receipt, attempt outcomes and reconnect traces; record which actor/tool produced each event. | Silent fallback, lost attribution, accidental duplicate dispatch or confusing the two routes. |
| Ship/reject a candidate with a retained failing oracle and at least one unavailable result. | Test, coverage, eval and proof producer records, artifact identifiers and reviewer outcomes. Compare the time to correct disposition with CLI/editor/CI. | Missing evidence displayed as a pass, more mistaken approvals, or no navigable path to identify why. |
| Disable a contribution, then restore the layout and open the same artifact. | Lifecycle/compatibility events and access logs, plus layout and keyboard readback. | Restoring a removed panel loses the draft, silently adds privilege, or prevents access to evidence. |

Use the [Rust parity spec](../../../docs/specs/rust-port.md) fixtures and a public or synthetic representative repo. Add representative worktrees, history, multi-target C#, missing dependencies, wide fan-out and partial indexes. Record data and permission limitations. For future product work, put correlation in spans and structured events; keep unbounded identities out of metric labels and keep prompts, credentials and repository contents out of telemetry. The corpus contains no product timing, evaluator calibration or framework performance measurements.
