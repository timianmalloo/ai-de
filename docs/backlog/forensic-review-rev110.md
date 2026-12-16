---
id: forensic-review-rev110-backlog
title: "Forensic remediation backlog — revision 110"
type: doc
status: proposed
owner: "@timianmalloo"
tags: [forensic-review, backlog, roadmap]
links:
  - { to: forensic-review-rev110, rel: documents }
  - { to: forensic-review-rev102-backlog, rel: supersedes }
  - { to: architecture, rel: relates-to }
  - { to: plan-workbench-loops-20261018, rel: relates-to }
review-by: 2027-01-09
summary: "Prioritized, proposed review actions at beae78d1, including disposition of earlier FR IDs. Existing planned waves retain their own admissions and human gates."
---

# Proposed remediation backlog

No P0 was substantiated. An **issue** is a present source or evidence gap; a **risk** is an
unobserved adverse outcome with a demonstrated exposure; a **todo** is reconciliation work.
Unless marked closed below, entries are **proposed**, not implementation authorization.
The [review](../reviews/forensic-review-rev110.md) gives locators, competing explanations and
confidence. The older review retains historical red/green evidence.

| ID | Kind / priority | Scope and consequence | Proposed change and falsifiable acceptance | Validation / dependencies | Suggested owner / next skill |
|---|---|---|---|---|---|
| [FR-012](../reviews/forensic-review-rev110.md#findings) | issue / P1 | Release verification: no hosted Build run at the snapshot; the manual alert job cannot consume its expected event | Keep manual preservation policy; design an explicit proof and alert route. Given manual Build success or failure at SHA X, publish X and its verdict; no run for Y must render as not checked, not inherit X | Run supervised manual Build and validate the status behavior on both outcomes; needs operator authorization for hosted runs and alert effects | Release / `/design-slice` |
| [FR-013](../reviews/forensic-review-rev110.md#findings) | issue / P1 | Native qualification: WL-0/WL-1a have historical attended evidence; WL-S/WL-1b have landed controls but no full attended closure established | Run the existing shell and checklist scripts on a named workspace and pinned build. Float, redock and restart a live notebook; verify checklist refusal with stale proof, distinguish intent acceptance from deliverable acceptance, and read back both. Missing receipts or acceptance of stale evidence fail the gate | Archive attended receipts and T25 evidence separately; depends on operator and authorized provider, without implementing deferred views | Operator + Test Architect / `/investigate` |
| [FR-006](../reviews/forensic-review-rev110.md#legacy-findings) | issue / P2 | App watcher import marks completion ahead of work; transient failure can hide evidence until reattach | Make completion follow successful import; make failures and retry status visible. Fail first import, regain evidence without reattach, and assert no duplicate episode | Fault-injected attach/composition test; no prerequisite | Watcher / `/investigate` |
| [FR-003](../reviews/forensic-review-rev110.md#legacy-findings) | issue / P2 | No composed independent freshness prober identified; a lost watcher event can go undetected | Compose bounded independent detection or amend the guarantee explicitly. On a dropped event an observed stale state must reach the operator or be automatically recovered, without force refresh | Product composition with injected clock and lost signal; FR-001 is closed | Core + SRE / `/design-slice` |
| [FR-005](../reviews/forensic-review-rev110.md#legacy-findings) | risk / P2 | General query/index latency, error and volume are not established as retained on the normal path | Demonstrate or add bounded, local, correlated measurements. Open/query/index plus one expected failure must leave evidence without an attached test listener | Production-composed local run; coordinate with FR-003 but independently verifiable | SRE / `/design-slice` |
| [FR-007](../reviews/forensic-review-rev110.md#legacy-findings) | risk / P2 | Effective harness permission and settings/connector scope are not equivalent to the built-in read-only lane label | Publish a version-bound capability matrix and an explicit unsupported/unknown state; verify only allowlisted benign test connectors and each lane's actual tool/egress scope before representing it as qualified | Review harness settings and validate using inert fixtures; consent for live providers; do not conflate the compile lane with general execution | Security + AI Systems / `/design-slice` |
| [FR-008](../reviews/forensic-review-rev110.md#legacy-findings) | issue / P2 | Release plan lock/pin policy and build manifests disagree | Lock dependencies and workflow refs or ratify an exception with compensating provenance. Two clean restores must match resolved graph and immutable action identities under the chosen policy | Clean CI/packaging proof; coordinate with FR-012 | Release / `/design-slice` |
| [FR-004](../reviews/forensic-review-rev110.md#legacy-findings) | risk / P2 | Class associations by simplified label can make ambiguous neighbors look certain | Resolve types by qualified identity and disclose unresolved edges; do not assert ownership without evidence. Two fully qualified same-name types must not alias | Headless duplicate-name fixture plus rendered provenance/legend evidence | Graph UX + Core / `/investigate` |
| [FR-010](../reviews/forensic-review-rev110.md#legacy-findings) | todo / P2 | Seeded agent-facing graph intent is not met by default stdio MCP; internal gateway is not exposure | Decide explicitly whether to defer, retire or qualify the graph contract. If in scope, show a workspace-scoped default registration, one bounded provenance-bearing response and explicit scope refusal | ADR or design with versioned end-to-end evidence; requires product and security review | Owner + Agent Plane / `/define-architecture` |
| [FR-014](../reviews/forensic-review-rev110.md#findings) | todo / P2 | D-1 listing, scoped graph and Sequence are different states; D-2–D-6 remain not admitted here | Separate listing, selection-scoped reach, and mapping. Require a genuinely unclassified projection row plus two entry points with different reachable graphs through the actual desktop route. Enable Sequence only after its own proof | Pinned fixture and native path; further D slices require fresh admission; do not implement under this review | Understanding Views owner / `/design-slice` |
| [FR-015](../reviews/forensic-review-rev110.md#findings) | risk / P2 | Intermittent ConsoleSplit focus loss on the actual command route; T41's test correction did not explain it | Maintain the Owner's hold. On the existing three-event trigger, retain read-only assertion-time state and distinguish route focus from asynchronous/no-focus state before proposing changes. Do not close solely on a green recount | Owner-approved route investigation with a negative control; conditional on the existing trigger, not a new wave | Leader + native shell / `/investigate` |
| [FR-016](../reviews/forensic-review-rev110.md#findings) | issue / P2 | Two compile-mode App tests timed out after emitting settings details; suite baseline is incomplete | On a dedicated Windows runner with the pinned SDK, collect body/teardown timing and completion for both named cases, isolated and in the suite. Classify product, fixture or host only after a varied input distinguishes them | Preserve the named failure and capture complete runner outcomes; no new local foreground run required | App Test Architect / `/investigate` |
| [FR-011](../reviews/forensic-review-rev110.md#legacy-findings) | risk / P3 | Dormant OTLP receiver startup has an unobserved bind/ready gap; not a normal desktop incident | If revived, make startup observe the bind result and surface unavailable until ready. An occupied local port must yield explicit failure without a live/ready claim | Local lifecycle test; only if the receiver is admitted | Watcher + SRE / `/investigate` |
| [FR-009](../reviews/forensic-review-rev110.md#legacy-findings) | todo / P3 | Current architecture pages corrected here; source comments and review-suggested/stale docs can still overstate coverage | Reconcile the highest-impact inbound docs and comments. Current diagrams agree with actual composition and all historical pages identify their baseline | Docs Explorer, API bundle and targeted source/doc checks; no wholesale freshness resets | Documentation Steward / `/document` |

**Closed from the October backlog:** FR-001/002 have joined red/green Core fixes and regression
coverage and historical operator evidence in the WL-1a acceptance. The remaining native scope
is in FR-013.

**Suggested phases:** establish same-SHA release and attended workflow evidence first; then triage
freshness, retry, observability and provider posture; then settle the graph/Understanding scope
and release contract; finally refresh outstanding documentation. Do not convert held waves,
prototypes, or previously declined scope into tickets without the Owner's admission.
