---
id: spec-rust-workbench-execution-goal
title: "AI-DE execution goal: from the native shell to a Rust workbench"
type: spec
status: in-review
owner: "@timianmalloo"
phase: specification
tags: [rust, windows, terminal, migration, workbench, assurance]
links:
  - { to: spec-ai-de-rust-port, rel: refines }
  - { to: spec-workbench-loops-ux, rel: refines }
  - { to: spec-understanding-views, rel: depends-on }
  - { to: mockup-prompt-shell, rel: depends-on }
  - { to: note-prompt-shell-entry, rel: depends-on }
  - { to: kb-rust-ai-software-factory, rel: depends-on }
  - { to: proof-prompt-shell-preview, rel: depends-on }
  - { to: architecture, rel: relates-to }
review-by: "2027-06-08"
summary: >-
  Defines the behavior, user journeys and release evidence that qualify AI-DE's Windows Rust
  replacement. The native shell gets the first keystroke; optional tools connect governed execution,
  large-repository understanding and review evidence without changing native authority.
---

# AI-DE execution goal: from the native shell to a Rust workbench

The port is complete when a developer can move an existing AI-DE workspace to the Rust release, keep working in the same kind of native shell without a setup ritual, and reach the source and evidence needed to make a better decision about a change. Merely launching a Rust window is not a port. A richer workbench that gets in the way of a one-line shell task also misses the goal.

**Status:** In review; the shell-first direction is approved, not the architecture or release. **Tier:** T2.

[Offline spec](../../previews/workbench/rust-workbench-execution-goal.html) · [Canonical Markdown](../../docs/specs/rust-workbench-execution-goal.md) · [Shell-first prototype](../../previews/workbench/prompt-shell/index.html) · [Research overview](../../previews/knowledge/rust-ai-software-factory/index.html) · [Prior Rust parity spec](../../docs/specs/rust-port.md) · [Workbench Loops](../../docs/specs/workbench-loops-ux.html)

## Part A — Functional specification

### A1. Starting point, scope and outcome

The job starts with an existing checkout, a native harness the developer already knows, and, for an existing AI-DE user, history worth preserving. The simplest job ends in the shell. The richer job starts when the developer chooses to inspect a compiled prompt, compare routes, follow a code relationship or check what a change actually proved. Those activities should share identity and evidence, not force the same workflow.

**Legacy is a reference, not an entry gate.** The operator directed the Rust workbench to start from existing AI-DE without waiting for a legacy parity baseline. Keep `beae78d18daa6632374106b8905bb4ec1575963e` and G0 findings as dated reference evidence. Qualify the new workflows against F1–F9, using synthetic or copied workspaces, without waiting for the legacy census or a matched legacy run. A claim that the candidate can read, migrate or recover an existing store, speak an existing wire protocol, or match a legacy result still requires evidence for that exact version and scope. Missing reference evidence is neither a pass nor a reason to block unrelated Rust work.

| Existing seam | What carries across | What changes or must first be established |
|---|---|---|
| `AiDe.App`: shell/terminal, Workbench, composer, native providers | Usable shell and host navigation; window/layout and supported session recovery; original terminal stream, keys, resize, interrupt and process lifecycle; preserved rich authoring | Standard repo arrival changes from focused Work draft to focused native shell or live native harness. Qualified native profile binding remains available; terminal use does not depend on AI-DE discovery. G1 proves candidate launch, focus and restore. |
| `AiDe.Core` and `AiDe.Daemon`: workspace, local store, projections, IPC | Workspace isolation, trustworthy writes and versioned client compatibility during transition; retained canonical records and rebuildable projections | Trace what the pinned build writes, queries and restores. Do not promise internal wire compatibility outside the declared transition range. |
| `AiDe.Core`: extraction, indexing, diagrams and source navigation | Supported languages, typed relationships, source ranges, evidence limits and query bounds | Grouped overview → scoped relationship → exact source is required at the qualified scale. Prove C# semantic bindings on known fixtures; static sequences remain static, not runtime proof. |
| `AiDe.Core` and `AiDe.App`: prompt compilation, governed execution and native routing | Exact prepared request, permission, actual route and ordered observations; native credentials and controls stay native | Preview and comparison are on demand. Product capture or sending cannot be inferred from native text. A comparator cannot borrow authority from the active native session. |
| Watcher, `AiDe.Mcp`, coordination and episode/proof readers | Scoped tool inventory, registration/refusals, restart and replay, existing proof pointers, native and external authorities | Confirm exposed versus internal operations. Coordination remains a read model over its authorities, not a second issuer of consent or rulings. |
| Workbench Loops work and investigation; Review | Preserve shipped records and views. Keep work and understanding as distinct purposes with explicit bridges. | Accepted Workbench Loops requirements are target obligations, not a shipment claim. Add minimum Review drill-through for test results, coverage, evals and proofs. Admit new producers only through named, qualified inputs. |

**Reconciliation.** Use RP as committed at `4cad5b72` and [Workbench Loops](../../docs/specs/workbench-loops-ux.html) at `beae78d1`. This spec replaces the default-entry behavior in RP-01 and RP Parts B/C, and the October proposal's *Terminal's retained role*, for normal repo arrival. It retains RP-02–06, RP-01's early Files/offline use and native qualification, and the Workbench Loops permission and attempt semantics (notably AC-E04b). Factory remains the home perspective. The notebook remains the durable authoring path when selected, not where every prompt starts. The old parity document's candidate to spike is not a production decision. This spec changes no release or data authority.

**Commitment boundary.** Required by full-goal release: a Windows-first Rust product runtime, the approved shell-first interactions, two qualified comparison routes, a bounded large-repo path, four independent assurance signals, and demonstrated internal composition of built-in contributions. Keep the functional obligations explicitly retained in this spec. Prove supported history and tool compatibility where F8/F9 require it; do not claim across-the-board legacy parity. Workbench Loops requirements not demonstrated on the original build remain target behavior. No proposed deferral counts as resolved without explicit owner approval of a spec change.

**Operator scope decision (2026-12-11): accessibility-specific work is deferred until after the port.** This includes new assistive modes or integrations, Narrator and other screen-reader behavior, dedicated UI Automation accessibility qualification, and a full WCAG audit or conformance claim. G0 records the affected accessibility-only rows as **deferred**, not passed; they are not prerequisites for G1-G3. Keep the platform defaults and basic control semantics. Native keyboard input, focus and escape, text selection and clipboard, Unicode/IME composition, and the scoped semantic list are core interactions and still require proof on Windows. The deferral does not waive an applicable external obligation.

**Not in scope:** macOS/Linux shipment, immediate replacement of installed copies, a new credential broker or billed API fallback, public plugin ABI/marketplace, a general IDE, CAD modeler, computational kernel, arbitrary media ingestion, a hosted product, or automatic merge/push/release. Rich modalities for this release are native streams, text/code/structured context, diagrams/source, and inspectable results and artifacts. No claim that Rust alone improves latency, semantic coverage or review accuracy.

**Users and core scenario.** A developer opens a known checkout and types into the native process while indexing continues. They explicitly paste a question into Tools, inspect its effective input, compare it on two qualified routes and keep working in the shell while both run. One result points to a source relationship, so the developer opens Understand at the same snapshot. A reviewer follows that run and change into Review, distinguishes an unexecuted eval from skipped tests and a coverage gap, inspects the proof and records a disposition. A maintainer can start at Understand without opening Factory work or authorizing a run. A release operator can admit or roll back the candidate without making any of these records unrecognizable.

### A2. Conceptual model and history

Conform to [Workbench Loops A4](../../docs/specs/workbench-loops-ux.html#a4-conceptual-domain-model). These are domain boundaries, not process or table boundaries. Entities have enduring identity; immutable descriptions and references are value objects. Roots point to other roots by identity.

| Context / aggregate root | Entities and value objects | One invariant |
|---|---|---|
| Workspace / Checkout | Checkout entity; content snapshot, scope and source location values | Every source lookup and evidence link resolves against a named checkout and exact snapshot, including dirty contents. |
| Native interaction / Session | Native session entity; observed process/input owner and external harness identity references | Only the native input owner interprets ordinary keys; no governed draft or attempt is implied by typing. |
| Intent / Work intent and Investigation (separate roots) | Work intent owns accepted revision and obligations; Investigation owns question, findings and scope | Work acceptance names its deliverable and baseline; Investigations conclude independently of Work. |
| Authoring / Draft or Notebook | Editable authoring entity; immutable saved revisions, selected ranges and ordered context values | An edit cannot rewrite a saved revision or an already prepared input. A native line is not a Draft until the user expressly brings text over. |
| Execution / Attempt | Attempt entity; exact prepared input, scope, native binding and permission references; ordered observations | One dispatch has one immutable prepared input. Observed actual-route provenance is distinct from the requested route and remains unknown if not established; a missing receipt cannot become success or failure. |
| Authority / Permission decision | Decision entity; actor, concrete action, scope, destination, effect, expiry values | No decision authorizes any other action or route, and a model result does not create one. |
| Assurance / Assessment | Assessment entity; versioned claims, dispositions and evidence references | A current assessment cannot count incompatible or missing evidence as verified or turn a result into human acceptance. |
| Assurance / Checklist | Checklist and obligation entities; evidence state, acknowledgment and policy-permitted disposition values | Acknowledging an obligation cannot satisfy it. A disposition can address a gap only under applicable policy on the current accepted baseline; the missing evidence remains missing. |
| Workbench / Saved layout | Layout entity; stable view references and selection values; a contribution's identity is not an evidence producer | Docking, hiding, disabling or restoring a view cannot mutate or grant access to its content. |

A **comparison** is a user-facing grouping of two independently governed route decisions and their attempts if dispatched. Both use the same effective input and scoped context. It has a stable reference for reopening; it grants no permission and carries no third outcome. The tool draft, active native session, intended binding, observed actual route, and each dispatched attempt are distinct. A **snapshot** describes content, not just HEAD. **Evidence** describes an observation, not an author's claim about their own quality.

**Logical grain and readers.** Keep producer, time, snapshot, scope, policy and schema/evaluator version with each observation as applicable. A new interpretation must not rewrite a prior result. Retain the source artifact within its retention policy; views derive currentness and summary from facts, not from copied status flags.

| Signal | Writer and observation grain | Reader and aggregation rule |
|---|---|---|
| Test result | Runner: one case attempt in one invocation | Review projects counts at a declared grain; separate first/final results and keep skipped, cancelled, errored and not-run cases distinct. Only disjoint counts add. |
| Coverage | Instrumentation report: one eligible/covered opportunity or one report at a declared scope and metric kind | Review computes covered/eligible on matching opportunities, not a sum of percentages; separate line/branch, exclusions and generated code. No compatible denominator → **Not measured**. |
| Eval | Named evaluator: one case sample at an exact dataset, input, route, rubric and budget cohort | Review shows passed/adjudicated, sample size, ungraded/skipped/not run and variability; incompatible cohorts cannot be pooled. Rates are non-additive. |
| Proof | Verifier: one verification observation of a versioned claim and artifact identity | Review distinguishes present, verified, disproven, stale and not verified. A path or digest only identifies evidence. |
| Index/usage | Extractor: one observed scope census per snapshot/configuration; attempt/provider: one attributable timing or usage observation | Understand separately renders indexed scope vs displayed subgraph. Latency percentiles and rates are non-additive; sum only disjoint attributable usage in compatible units. Absent measurement is **Not recorded**. |

### A3. Stories and qualification oracles

Each row gives a user story and falsifiable **Given / When / Then** outcomes. “No change” means read the state or observe the recipient, not merely inspect a return code. Implementation Proof Packs must link each ID to the executed oracle and preserved evidence; none of these are claims of Rust implementation.

| ID / job | Given / When / Then | Release oracle |
|---|---|---|
| F1 · Developer: start typing immediately | **Given** a trusted workspace and an available native process with index/provider readiness held pending, **when** it opens normally, **then** the native process receives the first keystroke; Files remains usable and there is no notebook, Work Item, model chooser or AI-DE prepare step. **Given** a clean offline Windows image and no signed-in harness, **when** the developer opens the repo, **then** they can browse Files and explicitly open and edit a multiline draft without network, credentials or ready indexing. **Given** no repo or a process launch failure, **when** arrival fails, **then** show the reason and recovery; route no bytes elsewhere. | Real Windows child input transcript, offline Files/draft interaction and faulted launch; matched native CLI. |
| F2 · Developer: preview without sending | **Given** an unsent native line and a running native session, **when** Tools opens and the user types, pastes or explicitly copies available text, **then** the independent draft can show the exact effective text and included context without dispatch or private buffer capture. **Given** the inspector closes or the draft changes, **when** the user returns or prepares again, **then** return focus without overwriting native input and invalidate only affected rich preparation. | Read recipient streams, active draft/revisions and focus; test a harness with no opt-in copy capability. |
| F3 · Developer: compare routes deliberately | **Given** two eligible, named bindings to different models and exact effective input plus context, **when** the developer explicitly authorizes each listed route, **then** each permitted dispatch creates an attributable attempt with the same prepared bytes and scope, and records the observed route, limits and outcome separately. **Given** duplicate/unavailable binding, changed draft/context/route/policy, revocation between sends, interrupted transport or conflicting results, **when** requested or resumed, **then** refuse stale or unauthorized effects, retain any permitted result, show partial/contradicted/unknown accurately, and never retry an uncertain effect automatically. | Scripted receivers, faulted receipts and actual separately qualified native versions. Edit a referenced dirty file at unchanged HEAD after preview and between sends; expect zero stale sends and retention of any permitted prior result. Withhold actual-route evidence: do not infer it from the request or count the run as qualified. Test Stop on one route while the active terminal uses the same harness; observe all three recipients. |
| F4 · Maintainer: understand a large repository | **Given** the representative repo with multiple packages/worktrees, known relationships, a dirty edit at unchanged HEAD, unsupported inputs and a query over the imposed limits, **when** the maintainer opens Understand, narrows a path and inspects source, **then** graph and semantic list resolve the same scope, typed link, source range, provenance, coverage and omissions. **Given** absent/stale/partial evidence, **when** a detail cannot be established, **then** disclose it, retain access to Files or last labeled snapshot, and never show “no relationship” as a conclusion of omission. | Known-edge and known-omitted fixtures; graph/list/source agreement, old/new snapshot check, per-language correctness including C# binding. |
| F5 · Reviewer: decide from evidence | **Given** an exact baseline with retrying/skipped tests, branch gaps or no compatible coverage, an unadjudicated eval and a proof reference without verification, **when** the reviewer opens Review and drills into each signal, **then** counts and states agree with producers and the route, snapshot and retained authorized evidence are reachable. **Given** an updated head, changed rubric or inconclusive evidence, **when** refreshed or assessed, **then** keep the old result historical and do not mix cohorts. With mandatory evidence missing, neither a saved review, acknowledgment, model claim nor stale/unauthorized disposition may accept the work. | Golden producer fixtures and rendered drill paths. Seed missing mandatory proof and test acknowledgment, Hold, refusal and an explicitly policy-permitted current disposition. Only the last may address the obligation without labelling the proof verified. |
| F6 · Developer: choose work or understanding by intent | **Given** the same PR, **when** asked to “Explain” versus “Assess readiness and record a decision,” **then** the first can conclude as an investigation without work, and the second retains a declared deliverable and obligations. **Given** a finding worth acting on, **when** promotion is requested or cancelled, **then** create a linked proposed work item only on confirmation and leave the original intact. | Two real end-to-end paths with the same starting object; restart, reopen and inspect both histories. |
| F7 · Product contributor: extend without a new shell | **Given** two distinct first-party additions (e.g. a source inspector and a proof view), **when** integrated under the common contribution contract, **then** both join named workbench navigation, focus, selection and layout restoration without changing each other's logic or owning repository/permission facts. **Given** an unavailable or incompatible contribution, **when** its saved layout opens, **then** show a useful fallback without dropping other layout/content or executing a privileged action. | Two real contributions using the same lifecycle, selection and scope contract; disable one, restore and read back navigation/permissions. No public compatibility claim. |
| F8 · Operator: retain history, isolation and tools | **Given** supported legacy records and golden wires/events, **when** opened by the candidate, independently replayed and cut between writes/replies, **then** export and restore the same identities, bytes, order, scope, authority and uncertainty; exposed tools and refusals match the supported contract. **Given** malformed, unsupported or another workspace's data, **when** presented, **then** fail visibly without corruption, widened access, false liveness or repeated effects. | Copied store, normalized export diff, mixed-version matrix, replay fixtures, crash recovery and standalone MCP calls. No two writers to one authority. |
| F9 · Release operator: qualify, switch and recover | **Given** a qualified, signature-verified candidate and recoverable original workspace, **when** the authorized human transfers authority for that named workspace, **then** only the selected runtime may write; neither stale writer is admitted and an uncertain handoff halts writes. **Given** rollback is invoked or the handoff is interrupted, **when** authority and history are recovered, **then** both pre-port and candidate-era required records remain usable without replaying effects, and the original checkout and vendor credentials remain untouched. | Rehearse signed offline install/upgrade/uninstall and fault recovery in both directions. Attempt an unauthorized switch and writes from both stale contenders. Create candidate-era data, roll back, then reopen through the prior product or an explicitly approved recovery reader. Compare identity, bytes, order, authority and unknown outcomes; a pre-upgrade copy alone fails. |

**F3 comparison authority.** One explicit confirmation may cover the two visibly selected routes; it must yield separately scoped, single-use, expiring authorization for each. Bind the approving actor, exact prepared bytes and content snapshot, native profile/binding, model, destination, bounds and allowed effect. The trusted dispatch boundary revalidates each immediately before sending. No dispatch without a verifiable grant, no silent fallback, and concrete native tool approvals still apply. The comparison's input/output/cancel controls apply to its own attempts only, even when the terminal runs the same harness. Cancelling before send produces no send; Stop after send is a request until explicitly acknowledged. Preview itself makes no remote call and grants no capture, dispatch or future consent. If separate model-backed preparation is supported, it requires its own visible action, scoped authorization and eval.

**Crosswalk for the G0 ledger.** These families supply the initial mapping, not a substitute for one row per retained criterion. Workbench Loops' [traceability matrix](../../docs/specs/workbench-loops-ux.html) expands the individual cases.

| Existing requirement family | Destination or qualification path |
|---|---|
| RP-01, RP-03; Workbench Loops US-E01–E04, US-R01–R03, US-H01–H02, US-A01, US-D01, US-L01 | F1–F3/F8 plus native composition and original notebook/attempt/stop/refusal oracles; the initial surface is the intentional change. |
| RP-04; Workbench Loops US-S01–S03, US-U01, US-B01–B02 | F4/F6 and independent investigation, two-way Work/Understand bridges, and semantic extraction proof in G2. |
| Workbench Loops US-J01, US-W01–W03, US-P01–P02, US-T01–T02, US-G01 | F5/F6 plus exact intent and obligation history, explicit preparation, independent proof and scoped disposition. |
| RP-02, RP-05, RP-06; Workbench Loops US-C01–C02, US-D02 | F8/F9 plus data rehearsal, historical reads, versioned tool/policy replay and installation. |
| Workbench Loops NFR-01–NFR-12, UX-01–UX-06, UI-01–UI-06 | Retain applicable oracles across A4 and Parts B/C. Change only first arrival as stated, not durable authoring, review or native controls. |

### A4. Non-functional requirements and governance

| Quality attribute | Release requirement and measurement |
|---|---|
| Functional suitability / integrity | All F1–F9 and advertised compatibility paths have an explicit oracle and owner. No lost/duplicate committed observation, crossed input, wrong-scope send or false approval in the negative matrix. |
| Performance efficiency | Keep Workbench Loops budgets on the approved large corpus: p95 under 2 s for initial selected view/affected refresh, under 100 ms selection/focus, under 250 ms filtering, under 50 ms editor input at 100k characters. Apply the 50 ms p95 target to native echo under controlled local input. Measure first usable keystroke, cold/warm startup, idle/private memory and installer footprint on the candidate. Report p50/p95, configuration and at least 30 observations per timing case. Provider wait time is reported separately. Require a matched baseline only for a relative performance claim. |
| Reliability and safety | Save/receipt acknowledgments survive restart; failed refresh leaves an explicitly stale earlier result. Stop and inspect remain available under bounded output, index work or provider delay. Uncertain execution is not redispatched; one failed route cannot erase a sibling's evidence. |
| Core usability | No host steps before native use. Keep the six inherited Workbench Loops NFR-04 tasks. Add a plain prompt, opt-in effective-text inspection, scoped dependency to source, interrupted comparison, and finding why an assurance signal is incomplete. Against the same native CLI/editor/CI, show no median interaction-time regression on the plain task; show fewer context-transfer steps for scoped-source and assurance tasks with no accuracy regression. Use matched outputs and counterbalanced order. Part C governs functional native interaction; dedicated accessibility qualification is deferred. |
| Compatibility and flexibility | Pin OS builds, install prerequisites, store and IPC compatibility window, extraction coverage, and harness client/profile/capability matrix before claiming support. Qualify the claimed support set at G3. No ad hoc protocol compatibility or cross-platform promises. |
| Maintainability / testability | Reuse underlying authorities, or record the approved change to each. Evidence producers and rendered consumers agree on one seeded scenario. First-party contributions pass F7 without a public plugin system. |
| Security, privacy and retention | Native credentials stay native. No automatic AI-DE capture of raw native scrollback. New persistent capture of raw transcripts and sensitive artifacts is opt-in; protect retained copies locally and show expiry/deletion and content unavailable distinct from missing evidence. Every open, drill, restore and export applies current workspace permissions. Preserve historical records under their existing approved retention policy; do not silently broaden capture or migrate raw content into diagnostics. No prompt bytes, credentials or repo content in diagnostic telemetry, including crash reports. Use synthetic sentinels in both authorized and denied paths. Design and Privacy must qualify retention defaults, recovery and export policy; provider retention is a separate disclosed boundary. |
| Observability and incident readiness | Normal-path startup/input, indexing/query and rendering timings identify delays; coverage and bounds report omitted scope; execution observations correlate attempt, route capability, output volume, refusal, latency and available usage. Review projection provenance and errors expose missing/incompatible inputs; upgrade/restore records show admission, failure and recovery. No sensitive identifiers in metric labels. Missing measurements stay **Not recorded**; record actual units. Operator can identify the last known safe point without replay. |

**Boundary set.** Empty/missing repo or tool, offline operation, stale/empty/dirty/partial index, ambiguous source, unsupported language or version, oversized streams/graphs, malformed and untrusted inputs, concurrent writers, expired or changed permission, lost receipt, corrupt legacy record, stopped child, duplicate events, split/restore and denied artifact access. Run faults on synthetic/public copies, not on live repositories.

**STRIDE dispositions and privacy.** Spoofing: derive identities and scope from the trusted owner of each action; wrong workspace/profile/permission refuses F3/F8. Tampering: pin input/snapshot and separate history from mutable current views (F2/F5/F8). Repudiation: correlate action, observed route, permission and evidence without recording secrets (F3/F8). Disclosure: gate attached context and export; preview and rendered artifacts do not open new access or egress (F2/F7/F8). Denial of service: finite query, stream, time, attempt and IPC budgets with cancellation and visible bounds (F3/F4/F8). Elevation: a note, peer, model, UI view or missing receipt cannot authorize work (F3/F5/F7/F8). Design must verify negative fixtures, supply chain and license scope, and supported adapter/installer trust. The CoachApp examples in the governance guide are not AI-DE requirements.

Each affected qualification gate requires a boundary-to-control ledger: source/actor, operation and allowed scope, trusted enforcement point or named inherited control, refusal fixture and observed recipient/state. Cover workspace reads, egress, grants, cancellation, process control, artifact reads/exports, consent stores, external tools and authority transitions. Observe the control fail red before trusting it. A refusal must have zero unauthorized reads/disclosures, sends, process actions or writes, not just a “Denied” response. An uncovered trust boundary holds the affected gate; risk accepted by the owner stays explicit and does not masquerade as an enforced control.

**AI allocation.** Inherit LOA **H (Long-Horizon Agent)** for deliberate bounded work and **D (Grounded Synthesizer)** for answers grounded in inspected evidence. Basic native input, shell navigation, history, compilation validation, route/permission checks, metric derivation and verification readback are deterministic T0/T1 work. T2/T3 qualified routes may classify, synthesize or plan on request; T4 adversarial work is bounded and justified for consequential contested cases. No AI-DE model call for shell arrival or compiling deterministic inputs; any model-backed compilation stage is stated separately with its scope, authorization and eval. Proposal, model route selection, invocation, independent verification and release/disposition are not interchangeable.

### A5. Execution milestones: enter with evidence, exit with a decision

Architecture may order independent slices differently. These gates govern qualification and authority, not when an independent slice can start. G0 is reference work; it does not gate G1 or G2. G1 must not require durable write authority. G2 joins against the G1 shell and declared compatibility contracts, and G3 joins the required G2 evidence with platform and release qualification.

| Gate | Exit evidence required | Fails safely by |
|---|---|---|
| G0 · Retain legacy reference evidence | Preserve the version-pinned inventory, goldens and observed/source-only distinctions where available. Capture an additional legacy fixture only when needed for a named compatibility, migration or comparison claim. | Keep uncharacterized claims open; do not reopen unrelated product gates or treat old missing evidence as a pass. |
| G1 · Qualify the shell and contribution seams | Reachable Windows slice: first key goes to a real native process before index readiness; offline Files and opt-in draft remain usable without a signed-in harness; Tools preserves text/focus; navigate source and semantic list on a copy. Prove functional keyboard input, focus return and IME through the native host, layout restore with/without a contribution, offline prerequisites and isolation. No product write cutover. | Keep the prior host supported if a candidate fails an indispensable path. Fix or evaluate another candidate; no toolkit gets a pass by preference. |
| G2 · Qualify the richer workflows and supported compatibility | Independently qualify migration/state/wire, terminal plus exact execution, semantic/scale navigation, and assurance/coordination. Execute F2–F8 and every required inherited oracle on the supported composition: include work→investigation→active-work return (AC-B02a), Stop acknowledgment distinct from requested (AC-R03b) and assertion-level test analysis (AC-T01a). Supply faulted and end-to-end proofs, qualified live provider versions where required plus safe synthetic tests. Prove deliberate activation, withdrawal and backward read/recovery for each slice. | Single authoritative writer per workspace throughout. Use isolated copies for comparison. If a mixed version is unsupported, refuse explicitly; keep previously admitted authority and history. |
| G3 · Adopt, roll back and retire | All required ledger rows and joined oracles pass on one signed candidate with privacy, security/data and release reviews. Disclose the deferred accessibility work, without claiming conformance. Exercise desktop, core, daemon and MCP paths and identify the installed Rust code that owns each authority; no required first-party .NET runtime or Roslyn bridge. The named operator admits the workspace and candidate, rehearses both handoff directions including new records, then separately authorizes broader release and retirement. | Incorrect writes, loss of provenance, authority ambiguity, or required parity failures suspend rollout. Revert to proven authority when recovery is safe; otherwise halt writes. Keep recovery artifacts for the approved window. A required WPF or Roslyn bridge is a labeled transition, never “full Rust.” |

**Done means** the G3 decision has named evidence for existing behavior, intentional UX differences and new capabilities separately. At spec time none of G0–G3 has passed for a Rust implementation.

### A6. Evidence and flagged decisions

| Claim or open question | Basis | Confidence |
|---|---|---|
| Developers should start in their actual shell and pull in help only when it earns its place. | User's CLI++ direction and “looks a lot better” prototype feedback; [decision note](../../docs/notes/prompt-shell-entry.md), [offline proof](../../docs/proof/prompt-shell-preview.md). | **Verified** as direction and browser fixture behavior; native results unmeasured. |
| Current source separates native I/O, governed execution, workspace queries and evidence. | [Architecture recovery](../../docs/architecture.md#current-implementation-recovery--2026-10-17), [baseline source trace](../../previews/knowledge/rust-ai-software-factory/state-of-the-art.html), RP pinned commit. | **Verified** as source and documentation, not a deployment census. |
| Claude Code, Antigravity and Copilot show terminal/fleet/artifact patterns; JupyterLab, Mathematica and Mathcad put work beside its inputs and outputs; Zed/VS Code and CAD workbenches provide compositional precedents. | [Named comparables and primary-source ledger](../../previews/knowledge/rust-ai-software-factory/comparables.html). | **Verified** as documented examples. Feature equivalence and measured gains are not established. |
| An integrated path from exact input to exact source and evidence improves review. | [Research hypotheses and measures](../../previews/knowledge/rust-ai-software-factory/data-and-constants.html); F4/F5 and the paired evaluation in A4. | **Inferred**; fewer clicks without correct attribution does not settle it. |
| Do native input and focus, semantic parity, real provider routing and reversible format support all qualify? | [Disconfirming cases](../../previews/knowledge/rust-ai-software-factory/open-questions.html); RP and G0–G3. | **Flagged**; require Windows execution, feature-by-version tests and recovery rehearsal. |

**Deferred decisions.** These decisions block the named gate, not the specification of intended behavior. Leave anything unqualified visibly unavailable rather than weakening the oracle.

| Decision still open | Needed for | Recommendation and evidence that settles it |
|---|---|---|
| Supported baseline, compatibility and rollback window | G0, G3 | Owner pins the exact production support matrix and window before implementation parity claims. Show characterization and recovery with candidate-era data. |
| Windows host and contribution isolation | G1 | Pick after exercising the native terminal, input and focus return, isolated views, restore and offline installer on a reachable slice. Keep the prior host if an indispensable path fails. |
| Rust C# semantic parity | G2, G3 | Compare normalized qualified evidence with the pinned extractor. Retain the bridge only as a transition, or obtain approval for an exact, disclosed scope change. |
| Comparison bindings and evidence producers, access and retention | G2, G3 | Qualify two effective models by exact route and admit only named producers with traceable scope and observed access/refusal behavior. Publish the access, recovery and retention policy before release. |

## Part B — UX specification

### B1. Jobs, navigation and wireframe

The default user is keyboard-proficient and mid-task; the primary measure is whether they can type without noticing the workbench. A maintainer needs a navigable map and exact source, not a wall of files. A reviewer needs to know what they can trust, not a universal score. Users relying on assistive tech need the same actions, sources and disclosures.

| Place | Structure and responsibility |
|---|---|
| **Factory** | A short workspace/input-owner header, optional Files navigation and the full-width terminal at rest. **Tools** and a brief hint disclose **Preview compiled** and **Compare models** in a bounded inspector that can close or dock and never takes the terminal's key bindings. Notebook, work intents, coordination and saved runs remain reachable without being first-use prerequisites. |
| **Understand** | One host action from Factory; grouped overview with searchable outline and scoped graph/list. Current scope, coverage, provenance and source detail stay together. The same paths can be followed by keyboard without a canvas. Explicitly pin a snapshot or return to current; don't silently change the scope of a retained investigation. |
| **Review** | Change/baseline and obligations first. Separate **Tests**, **Coverage**, **Evals**, **Proofs** views; each opens its producer detail, source or attempt if available. A Readiness/Disposition action records a human decision, never renames absent evidence. The header makes stale or incomparable baselines visible. |

At rest, there is no blank second pane for a comparison not requested. Parallel reads can be docked; on a narrow window they stack without hiding Stop, return or evidence status. History, selections, active native process and unsent text survive perspective changes. When the developer explicitly navigates into a tool they can type there; background events never seize focus.

### B2. Flows and acceptance

```mermaid
flowchart TD
    open[Open repo] --> usable{Repo and native process available?}
    usable -- No --> repair[Show named problem and recover or choose repo]
    repair --> open
    usable -- Yes --> shell[Factory: first key to native session]
    shell -- Native shell or harness --> shell
    shell -- Tools --> draft[Separate tool draft: type paste or explicitly copy]
    draft -- Preview --> preview[Inspect effective text and included context: no send]
    preview -- Edit or change scope --> draft
    draft -- Compare --> ready{Two eligible routes and current preparation?}
    ready -- No --> held[Explain why and retain draft]
    held --> draft
    ready -- Yes --> confirm[Review exact input routes and permissions]
    confirm -- Cancel --> draft
    confirm -- Confirm --> running[Two independent attempts]
    running -- Active --> inspect[Follow or return to native session]
    inspect --> shell
    running -- Complete or interrupted --> result[Attributed results: partial stopped contradicted or unknown if applicable]
    result -- Inspect receipt --> receipt[Exact attempt and observed receipt]
    result -- Open cited source --> cited[Understand at pinned snapshot]
    result -- Review this run --> runReview[Review at the run baseline]
    receipt -- Back --> result
    cited -- Back --> result
    runReview -- Back --> result
    result -- Explicit new draft --> draft
    preview -- Back to terminal --> shell
    result -- Back to terminal --> shell
    draft -- Back to terminal --> shell
```

```mermaid
flowchart TD
    entry[Factory or a scoped repo and PR link] --> purpose{What does the user want?}
    purpose -- Understand --> scope[Understand: name question and snapshot]
    scope --> coverage{Usable evidence?}
    coverage -- Absent stale or partial --> recover[Show limits: open Files or refresh scope]
    recover -- Refresh --> scope
    recover -- Keep bounded result --> finding
    coverage -- Yes --> source[Grouped view then scoped relationship then source]
    source --> finding[Keep finding or close investigation]
    finding -- Explicit promotion --> work[Factory: proposed work and obligations]
    finding -- Back --> entry
    purpose -- Deliver or assess readiness --> work
    work --> review[Review: exact change baseline and separate signals]
    review --> drill[Open evidence and its source or attempt]
    drill --> authority{Allowed to record a disposition?}
    authority -- No --> readOnly[Inspect only: no disposition]
    readOnly --> review
    authority -- Yes --> sufficient{Current evidence satisfies obligations?}
    sufficient -- No --> pending[Show gaps and record Hold with reasons]
    pending -- Explicit policy permitted resolution --> decision
    pending --> review
    sufficient -- Yes --> decision[Record explicit human disposition]
    decision -- Return to work or source --> entry
```

| UX oracle | Trace |
|---|---|
| Native-only work takes zero host interactions after normal arrival. Tools is visible and keyboard reachable from host navigation; Preview and Compare are each at most two host activations from Factory. Closing from any tool state returns to the native caret or a named recovery target if the process has ended. | F1–F3 |
| The inspector works while a comparison is pending, but actions on it cannot paste into, reconfigure or stop an unrelated native session. Cancel or refusal preserves both input contexts. One stopped/unknown attempt remains inspectable even when its sibling succeeds. | F2–F3 |
| One host action reaches Understand; graph → source and outline → same source are equivalent on the pinned corpus. A missing edge or stale graph has a keyboard path to current Files/reindex and does not lose the saved scope. | F4/F6 |
| From a result, Inspect receipt, Open cited source and Review this run are separate actions with exact attempt/snapshot/baseline. Back restores the originating result, selection and scroll position. Navigation never prepares or sends. From Review on a baseline, each signal reaches its scoped detail in at most two activations. Historical, missing, denied and incomparable records explain why and give a safe return. A reviewer without disposition authority can still inspect authorized evidence; an authorized reviewer can record Hold for gaps. | F3–F6 |
| Restore an arrangement with a removed contribution: other panes, draft and selection remain reachable, and the user can dismiss or replace the unavailable view without restoring privileges. | F7 |

## Part C — UI specification

### C1. Archetype and intent

**Selection:** `PerspectiveShell` parent from [Workbench Loops C1](../../docs/specs/workbench-loops-ux.html#c1-archetype-medium-and-visual-intent); inherit and retain the approved **B1 Keyboard Velocity** slice for Factory entry. The dominant job is issuing native input, not reading a generative thread or filling out a notebook. The notebook remains an explicit computational-notebook-like authoring surface (no general kernel). Understand pairs a bounded spatial view with a semantic outline; Review is an evidence-led technical inspection surface, not a narrative stream.

`PromptShell { Type:OLTP; Arch:SPA; Layout:MasterDetail; Density:Compact; Nav:TopBar+FloatingContext; Viewport:DesktopBound; Input:KeyboardFirst+PrecisionPointer; Color:DarkAdaptive; Type:Utilitarian; Depth:Flat; Sync:LocalFirst; Persistence:Session; Feedback:Instant+Confirmed; Motion:None; Pacing:Freeform; Transition:HardCut; A11y:WCAG_2.2_AA+ReducedMotion; x-platform:windows; }`

The accessibility facet records the design target, not a port qualification or conformance claim.

The B1 deviation is **serial full-width native input by default**; master/detail appears only for optional parallel reading. “SPA” is the grammar's interaction descriptor, not a toolkit decision. Use [DESIGN.md](../../DESIGN.md) shell and prompt roles: Cascadia Mono for native terminal text, Segoe UI for host chrome, existing spacing, focus, surface and adaptive colors. Use [Windows keyboard guidance](https://learn.microsoft.com/en-us/windows/apps/develop/input/keyboard-interactions) and native UI Automation for the desktop medium. The visual target is immediate, legible and expandable, not staged, crowded or ambiguous.

### C2. Observable states and presentation

| Surface | Required states, copy and behavior |
|---|---|
| Native shell | Name workspace and input owner; show opening, ready, unavailable, disconnected and stopped. Example: “Terminal disconnected. Reconnect or open a new shell.” Do not make a pending index or sign-in look like a locked editor. |
| Tools and comparison | Closed/empty/editing/preparing/prepared/invalidated/refused/running/partial/stopped/contradicted/unknown/completed. “This preview has not been sent”; “Input changed. Preview again”; “Outcome unknown. Check the native session before trying again.” Show exact context, route and action; expose permission, progress and retry/stop separately. No action on copy, reveal or dismiss. |
| Understand | Loading, empty, unsupported, stale, partial, ready and refresh failed with last-known evidence; show both displayed graph bound and index coverage. “Some files were not indexed. Open coverage details.” Allow lookup by precise symbol or source range alongside direct selection. |
| Review and restore | Empty, loading, compatible/current, stale, not run, skipped, missing/ungraded, not measured, access denied, invalid, contradictory and failed inputs; a removed view has a clear fallback. “Coverage not measured: no compatible branch report”; “Access denied. Return to the review.” Preserve authorized navigation without disclosing denied content. No use of green to conflate successful transport, evidence and approval. |

Each route keeps its own state and independent output. With one successful sibling, render the following fault cases without replacing or relabelling that result:

| Route state | Text and safe action |
|---|---|
| Refused before dispatch | “Not sent: permission changed.” Show reason and return to preparation; never send silently. |
| Stop not acknowledged | “Stop requested. Waiting for the harness.” Keep Inspect and Back reachable; do not label it stopped yet. |
| Lost receipt | “Outcome unknown. Check the native session before trying again.” Inspect permitted observations or receipt status, not automatic replay. |

Every interactive component has default, hover, focus, active, success and disabled-with-reason where applicable. When Tools opens, put focus in the chosen tool with a named native-return action. Provide a discoverable keyboard route to host controls and a way out of the terminal that does not repurpose keys needed by the supported native TUI. Preserve readable and selectable terminal text and scrollback during streaming. After Stop disappears, move focus to that route's receipt/status only if focus was on Stop. After process loss, preserve focus if unaffected; otherwise place it on Reconnect or the named recovery action. Show refused, stop acknowledged, disconnected, unknown and completed states without shifting unrelated focus.

**Functional native interaction.** Exercise routine keyboard operation, visible focus and focus order, selection and clipboard, correction and Stop, IME composition, mixed DPI and 100/150/200% scaling, light/dark and narrow-window reflow through the real host. Keep standard control names and roles, readable contrast, stable reading position and status text that does not rely on color alone. Do not introduce essential motion or override platform defaults. Browser checks only prove the corresponding browser fixture behavior. New accessibility-specific behaviors and their dedicated qualification are deferred under the operator scope decision.

**AI interaction.** HAX: disclose capabilities/limits, time services by context, support dismissal, correction and undo where genuinely available, and explain why outcomes differ or cannot be known. Use Shape-of-AI patterns for context inspection, explicit action approval, attribution/citations, visible progress and alternative result comparison. A contradiction is shown, not resolved by a merged answer; a change to an AI-DE draft cannot modify a native session's history. Evidence is navigable even if model service is unavailable.

**Technical UI.** For Review and quantitative index views, apply TQ1–TQ12: sortable/filterable dense tables with hierarchy, aligned tabular values, explicit counts/units/denominators and consistent precision. Seed a baseline change while a refresh is pending: the old result must stay labeled historical, with recomputing/error disclosed. Seed an eval with insufficient samples: show exact observed counts, denominators, versions and assumptions; do not show an estimated rate with no defensible uncertainty basis. If continuous color fields are used, require a perceptually uniform, colorblind-safe scale and labeled legend; no rainbow. Provide readable table alternatives; no ornamental charts required. Update deterministic views as evidence changes; do not replay tests, tools or model calls on edit. Reproducibility means inspect inputs and the executed record, not automatic execution. Test interaction budgets from A4 on the G0 representative corpus and disclose supported bounds instead of marketing a demo node count as repo capacity.

## Review and handoff

**Gate status:** independently reviewed, for owner acceptance. No production framework, permission policy, durable format, baseline expansion or cutover is approved by this document.

| Specification gate · 2026-12-10 | Independent reviewer | Initial challenge and revised exit | Verdict |
|---|---|---|---|
| Functional suitability and traceability | Test Architect | A green F-series could hide inherited contract loss, missing offline use, false acknowledgment and rollback from only a pre-upgrade copy. Revised A2–A5 require the pinned per-criterion ledger, discriminating negative cases and readback after candidate-era writes. | **Pass with conditions.** Spec blockers resolved; red-first execution and populated implementation Proof Pack remain mandatory. |
| Structure then Surface | UX & Accessibility, reviewing the two layers in order | The comparison result could not reach its source or review, and native escape, focus recovery and mixed-result states were underspecified. B2/C2 now require distinct deep links and Back, terminal escape/readability, visible Hold and route-specific recovery. | **Pass** for the spec. No native WCAG conformance certified. |
| Authority, disclosure and recovery | Security & Identity Architect | One confirmation could hide shared authority, and denial, retention and handoff lacked verifiable boundaries. F3/F5/F9 and A4/G0–G3 require separately scoped grants, isolated process control, observable no-effect refusal, authorized evidence access and fenced recovery. | **Pass** for the spec. Privacy, security, data and release evidence remains gated. |

**Handoff:** Baseline characterization and `/define-architecture` are the next delivery decisions, not authorization to implement or release. The evidence still needed includes real Windows behavior, profile and model qualification, C# semantic parity, evidence adapter and policy qualification, and recovery of candidate-era records. Benefits remain a hypothesis until measured against native CLI/editor/CI. A lost receipt or provider-side retention cannot be settled by a host view.
