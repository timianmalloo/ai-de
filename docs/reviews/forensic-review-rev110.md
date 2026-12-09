---
id: forensic-review-rev110
title: "Whole-solution forensic review — revision 110"
type: doc
status: current
owner: "@timianmalloo"
tags: [forensic-review, architecture, delivery, roadmap]
links:
  - { to: forensic-review-rev102, rel: supersedes }
  - { to: forensic-review-rev110-backlog, rel: relates-to }
  - { to: forensic-review-rev110-proof, rel: tested-by }
  - { to: architecture, rel: documents }
  - { to: spec-ai-native-ide, rel: relates-to }
  - { to: spec-workbench-loops-ux, rel: relates-to }
  - { to: plan-workbench-loops-20261018, rel: relates-to }
  - { to: plan-understanding-views, rel: relates-to }
  - { to: plan-conductor-programme, rel: relates-to }
review-by: 2027-01-09
summary: "Pinned assessment of AI-DE at beae78d1: original intent, actual product composition, release proof, and the held Workbench Loops and Understanding Views waves."
---

# Whole-solution forensic review

**Readiness: suitable for continued development; not ready to claim full original-spec or Workbench
Loops acceptance.** The evidence-first desktop architecture survives the comparison. The two P1
product defects reproduced in revision 102 were addressed in WL-0. What now blocks a stronger
verdict is release and attended workflow evidence, not a demonstrated new P0. The latest Owner
record holds further Workbench dispatch and keeps a conditional focus investigation open.

Snapshot: `beae78d18daa6632374106b8905bb4ec1575963e`, default branch `origin/main`, pack rev
110, 2026-12-09. The original checkout was fast-forwarded from `8edbca0f`; its untracked
`.mcp.json` and `docs/daydream/` were left untouched and excluded from the review baseline.
The assessment and regeneration ran in a clean linked worktree at the pinned revision. Scope:
product code, entry points, stores/migrations, embedded UI, tests/bench/probes, vendored artifacts,
workflow/release surfaces, specs/designs/decisions, and recorded Owner and audit history.
This is not an installed-release certification, a live provider or privacy audit, or a claim that
every source file was manually inspected.

## Evidence and recovered system

See [execution evidence](../proof/forensic-review-rev110.md) for commands, outcomes, and limits.
The [architecture](../architecture.md), [context/container/component map](../diagrams/component.md),
[sequence paths](../diagrams/sequence.md), [data/class model](../diagrams/class.md),
[authority layers](../diagrams/layers.md) and [generated API bundle](../_site/index.html)
give the corresponding source views. The founding sources are the
[seed sketch](../knowledge/seed-material/ai-native-ide-architecture-sketch.md) and
[`bc50c418`, the original specification](https://github.com/timianmalloo/ai-de/blob/bc50c418/docs/specs/ai-native-ide.md).
Current [spec amendments](../specs/ai-native-ide.md), ADRs and explicit Owner rulings take
precedence over old plan schedules; prototypes are not acceptance.

| Boundary | Recovered state and confidence |
|---|---|
| Desktop → workspace daemon | **Verified source:** `src/AiDe.App/ViewModels/MainWindowViewModel.cs:253` connects or launches through `ShellBootstrap`; `src/AiDe.Daemon/Program.cs` takes the workspace lock and serves the pipe. WPF/AvalonDock hosts the desktop, not the fact authority. |
| Repository → extraction → facts → projections | **Verified source:** `WorkspaceCore.cs:42,408–498` composes projections and stamps contents; `WorkspaceSchema` owns facts, versions and caches. The graph is derived evidence, not a generated editable model. Extractor fidelity and liveness aren't properties imported from SQLite. |
| Authoring → execution → record | **Verified source:** `WorkbenchShell.cs:3680,3731–3735` opens the attempt host; `WorkbenchRecords.cs:57–130` separates journey/notebook versions, attempt identity and outcome facts. `AttemptStateFold` projects those events; retry/Stop/live native workflow are separate oracles. |
| Harness → coordination/observation | **Verified source:** `src/AiDe.Mcp/Tools.cs:152–158` dispatches five identity/board/episode operations, not the internal Core graph gateway; the watcher keeps separate attribution/scoring data. **Flagged:** provider/harness versions and live effective permissions. |
| Packaging → operator | **Verified source:** Windows build/publish and test evidence jobs exist in `.github/workflows/build.yml`; Build, alert, Pages, Docs Health and UI Craft are manual-only at the pin. A source-defined path is not a published current build. |

**Architecture review.** Evidence and projections remain deterministic; a model can help compile,
explain or execute within a lane, not decide evidence, consent, or acceptance. The architecture
change from the seed's proposed graph technology to SQLite and default daemon composition is a
design evolution, not a product omission. The original cross-repo and agent-facing graph ambition
is not established by the delivered single-workspace query/coordination evidence. The meaningful
dependency is the operator moving from evidence to a bounded, deliberate action and back to an
auditable result; a new perspective name neither completes nor abandons that journey.

**Design and implementation coverage.** Reviewed durability and schema boundaries (workspace
facts, draft/envelope history, Workbench and watcher records); idempotency and concurrency
(workspace epochs, attempts, Stop, join/ref fencing); security/privacy (repository content,
owner-scoped pipe, embedded views, connector and data egress boundaries); release/supply chain
(pins, preservation workflow, package/rebuild posture); operations/performance (frame bounds,
freshness, Activity retention, route-flake measurement); testing (Core/App suites, retained
route proof and attended evidence limits); native UX/accessibility (keyboard/focus and missing
attended journeys); and documentation/traceability (typed graph, receipts and API regeneration).
See the [threat model](../security/ai-native-ide-threat-model.md) and
[privacy review](../security/ai-native-ide-privacy-review.md) for historical designs. One release
risk spans both: local stores and a narrow bridge do not constrain all cloud egress. Full
accessibility certification, provider-side retention/authorization, SBOM/signing, load/SLO
qualification and rollback rehearsal were **not observed**. Mobile and multi-tenant service
operations are **N/A** to the local Windows desktop architecture reviewed.

## Original spec versus current product

The founding job was to inspect and trust the real system, retain and revisit decisions, and
coordinate/dispatch across sessions without losing context. Factory/Review/Understand adds two
local loops; it does not substitute notebook correctness for the original evidence surfaces.
“Partial” below means a shipped path or pinned component proof, not a waived criterion.

| Original acceptance family | At `beae78d1` | Remaining proof or scope |
|---|---|---|
| US-1 Implemented architecture | **Partial.** Code/Bicep facts, daemon-backed queries and source read paths exist. WL-0 corrected the fixed-revision refresh and oversized entry-point cases. | Exercise changed source through the desktop; prove code-to-infra view and stale/failure disclosure. D-4 is still deferred. |
| US-2 Domain/data | **Partial.** Native class view and static model are present. | Qualified relationship provenance and ambiguity (FR-004); Crow's-foot keys/cardinality/associative entities (D-3). |
| US-3 Processes/dependencies | **Partial.** Static type-level sequence and dependency evidence are present. | Do not present them as runtime causality; distinguish D-1 selection/mapping from D-2 data flow. Activity and full bounded-impact acceptance unproven here. |
| US-4 Repository knowledge | **Partial.** Knowledge projection/Explorer and graph artifacts exist. | Fixture-to-pane parity, backlinks/health and guarded model handoff were not re-demonstrated; internal gateway does not make them a public agent tool (FR-010). |
| US-5 Session/worktree coordination | **Partial.** Sessions, board, attributed episodes and independent pack coordination exist. | Conflict/stale/read-failure behavior on the current perspective journey and WL-6 read projection. Old SH-4.1 proof is not current WL-6 proof. |
| US-6 Deliberate dispatch | **Partial.** Receipts and lane/attempt wiring exist; real-lane evidence is narrowly scoped. | User-attended valid/invalid readiness, target generation, dispatch, Stop, receipt and reopen; prove no double effect when retried. |
| US-7 Audit history | **Partial.** Audit and dispatch ledgers, viewer and compilation envelopes exist. | One composed prompt/response history with redaction, explicit missing duration and readback after restart; not established by a receipt or the repository audit site. |
| US-8 Workspace chrome | **Partial.** Docked native shell, terminal, perspectives and narrow command-route tests exist. | Live desktop layout/recovery and keyboard/contrast proof; T41 did not explain the intermittent focus loss. |

Graph grounding: `architecture → implements → spec-addendum-c-perspectives` and
`architecture → implements → spec-addendum-d-compile-step` in the architecture context packet.
The accepted compile spec and implemented advisory gate are not proof that unrestricted agentic
compilation shipped. The older Addenda C/D waves are a historical schedule; per-step ownership,
model/provider availability and remaining interactive proof still come from the latest decisions.

## Remaining waves and authorization

Source hierarchy for this table: [latest obligations](../../.agents/briefs/workbench-loops/obligations.md),
[architecture ordering](../architecture.md#workbench-loops--two-journeys-one-local-workbench-2026-10-18),
then [coordination plan](../coordination/coordination-workbench-loops.md) and its dated handoffs.
Use these as predecessors, not as permission to dispatch.

| Wave / seam | Classification | Predecessor, gate or next actor |
|---|---|---|
| WL-0 evidence foundation | **Joined**; Core red/green verified; GUI steps 2–4 were folded into the accepted WL-1a demo | Keep the [WL-0 proof](../proof/workbench-loops-wl-0.md) and its earlier caveat historical. The demo precedes the reviewed pin. |
| WL-1a revision → attempt | **Accepted** on 2026-10-19 at `52f83032`; T17d/e close the readback/disposal reopening | [Acceptance and limits](../proof/workbench-loops-wl-1a.md#acceptance-owner-2026-10-19): the Owner relayed the operator's report; T17e joined after the demo baseline and covers a different path. Native IME and unsent draft persistence belong to WL-2. |
| WL-S shell/kinds/slot migration | **Landed controls** including command-route/float work; not a new full native acceptance receipt | Leader reconciles older draft proof with later joins and awaits desk run; Owner gates. |
| WL-1b fold/service/checklist | **Landed controls**, including accepted T35 CHK6 copy pin; full-slice acceptance not established | Bring exact close receipt, T25 evidence and human checklist walk separately; Owner disposition before progression. |
| WL-1c system journey/origin-preserving bridge | **Planned, not established as landed** | Follows WL-1b; adoption must retain origin, not transfer approval, and carry actor attribution. |
| WL-2 intelligent authoring/draft persistence; WL-3 profile qualification | **Planned**; existing primitives/host support do not close either | After WL-1c, parallel only with disjoint scope. Check unsent-draft wording against actual persistence; use shared route labels and version-bound profiles. |
| WL-4 execution/evals | **Planned beyond current attempt host** | After WL-2 and WL-3; qualify replay/idempotency, queues, failure and Stop on actual claimed paths. |
| WL-5 exact-revision PR review/assessment | **Planned** | After execution foundation; first producer owes a per-kind payload schema. Assessment retains evidence; separate human disposition. |
| WL-6 coordination | **Planned** | Pack authorities → rebuildable read model → only then commands. Historical SH-4.1 and T38/T39 join controls are not the product workflow. |
| T39–T41 follow-ons | **Accepted with scope**; focus intermittency remains open conditionally | Latest Owner holds Factory dispatch. Leader watches; reopen the focus question after three events on the route-driven shape, with read-only capture. No node is authorized by this review. |
| Understanding Views D-0 / D-1 | **D-0 implemented** with bounded query and native chord evidence; **D-1 listing landed**, mapping intentionally gated | D-1 needs separate evidence for classification, selection-scoped reach, and Sequence mapping (FR-014). |
| Understanding Views D-2–D-6 | **Deferred**: entry-point data flow, ER, code/infra views, deriver + eval, Conductor round trip | Require fresh Owner admission; retain each oracle in the [D plan](../plans/understanding-views.md) and [horizon ruling](../notes/understanding-views-owner-n14.md). |
| Legacy Conductor / pack | **Partial.** Agent-plane Phase 1 closure and witnessed F5 do not establish every oracle or Phase 2+ | [Front-door proof](../proof/conductor-front-door.md) distinguishes witnessed from absent evidence; [programme](../plans/conductor-programme.md) leaves Phase 2 host/board/converge behind N1/N4/N6 and Phase 3 behind Phase 2 plus N1/N5. Phase 4 unverified. Pack follow-ons retain their own consent; no inferred assignment. |
| Older Daydream / collaboration tracks | **Partial, separate from WL and Understanding.** Desktop watcher composes a recorder (`WorkbenchShell.cs:2794,2929,2942`); this does not establish every D1–D5/C1–C5 milestone. | The [two-track plan](../plans/daydream-and-collaboration-slices.md) separates observation/store/lifecycle/pane/offline seam from standing/fleet/health/settings/privacy. Do not infer individual acceptance from a recorder or import loop. |

The October factory browser proposal was an exploration. The accepted October 18 direction
maintains two journeys: an investigation may close with no work item, and adopting a change
retains its origin without inheriting approval. See the
[direction record](../notes/workbench-loops-direction.md) and [UX contract](../specs/workbench-loops-ux.md)
(spec frontmatter remains `review`; ADRs 0039–0045 are accepted).
Provider rollout, cross-repo proof, and original deferred D views are not made complete by that decision.

## Findings

| ID / class | Evidence and confidence | Disconfirmation, consequence |
|---|---|---|
| FR-012 · release · issue/P1 | **Verified:** exact-SHA GitHub Actions lookup returned no run. `0a9dad68` made workflows manual. `main-status.yml:30,39,47–50` has only the manual trigger but still conditions on `github.event.workflow_run` and reads its payload. Earlier [scheduled Build](https://github.com/timianmalloo/ai-de/actions/runs/37181591363) ran another SHA; Build/Core jobs passed but its goal-state gate failed. | Manual-only preservation is deliberate, not itself a defect. The alert seam does not consume the event it expects, and prior status does not qualify the pin. A manual Build plus observed alert delivery keyed to its SHA would disconfirm the operational gap. No remote action was triggered. |
| FR-013 · acceptance · issue/P1 | **Verified proof gap:** WL-1a and the folded WL-0 GUI steps were accepted on `52f83032`. WL-S requires its own walk-through, and WL-1b's script and measurements do not establish its operator acceptance. Latest obligations retain demos and a desk run. | Historical acceptance and later focused controls disconfirm “no GUI proof”; they do not qualify the full current journeys. No new native workflow failure is claimed by this row. |
| FR-014 · traceability · todo/P2 | **Verified** listing-only admission and disabled Sequence (`EntryPointsSurface.cs:11–30`; [admission](../notes/understanding-views-owner-d1-mapping-impl.md)). `EntryPointsProjectionTests.cs:26–40` uses classified cases in its nominal never-drop test; `EntryPointsSurfaceTests.cs:25` tests presentation and emitted actions, not desktop destinations. **Flagged** full selection-scoped acceptance. | Disabled Sequence is deliberate, not evidence that selection is broken. Exercise truly unclassified projection data and a two-entry-point desktop route; separately qualify mapping before enabling Sequence. |
| FR-015 · native operability · risk/P2 | **Verified recorded sample:** T41 closed a command-route test-oracle gap; latest Owner record still reports intermittent route focus failure about 1 in 13 attempts. **Flagged** current rate/cause; no independent prevalence claim. | Green recount and accepted gate invalidate neither the recorded failure nor the Owner's HOLD. A new same-shape event supplies evidence toward the existing three-event trigger, not authorization to fix. |
| FR-016 · test reliability · issue/P2 | **Verified on this host:** two `TheCompileModeControlTests` cases reached settings/selection output and then hit the 90-second pumped-STA timeout. The App suite was stopped before a complete result; Core completed. | Output disconfirms “settings never opened,” not an App hang or test teardown cause. Separate pinned-SDK and desktop-runner conditions before attributing this to the product or linking it to ConsoleSplit. |

### Legacy findings

| Prior ID | Current disposition and countercheck |
|---|---|
| FR-001 / FR-002 | **Closed.** Join `01527266`, `WorkspaceCore.cs:460–461`, `ProjectionService.cs:704–750`, `DirtyEditSurvivesReindexTests` and `EveryOperationFitsTheFrameTests`. The historical user demo adds the folded GUI steps; it is not a new smoke run at this pin. |
| FR-003 | **Retain, Verified source gap.** Production search for `FreshnessProber` found its declaration and explanatory references, not a composed caller. Manual refresh and watcher events are not an independent lost-signal detector. |
| FR-004 | **Retain, Inferred effect.** Prior duplicate simple-name/ownership ambiguity remains a hypothesis tied to `ClassHierarchyModel.cs`'s simplified-name association lookup, not a claim that real projects rendered wrong. Test qualified duplicates to close it. |
| FR-005 | **Retain, Inferred deployed visibility.** Core emits activity, and attempt/terminal/composition records do retain specific measurements. No general normal-path query/index retention was established from the listener inventory. |
| FR-006 | **Retain, Verified state ordering.** `WorkbenchShell.cs:2925–2929` sets the import flag first, and the enclosing recovery path does not reset it; attach resets at 2668. Transient loss for one attach is the inferred consequence, not a reproduced incident. |
| FR-007 | **Retain, stated residual.** `GovernedRunHost.cs:87–95` distinguishes compile pinning from settings-loaded connector tools. The narrower compile lane does not prove wide-run effective permission. No exploit alleged. |
| FR-008 | **Retain, Verified policy drift.** [Release plan](../release/ai-native-ide-release-plan.md#required-ci-and-release-gates-before-phase-1-dependencies) calls for immutable action pins/locked resolution, while `Directory.Packages.props:17` intentionally floats AvalonEdit and workflow references use tags. Existing JS lockfiles do not falsify the NuGet finding. |
| FR-009 | **Partially corrected.** This review refreshes the primary maps and navigation; source comments and other inbound artifacts were not semantically recertified. |
| FR-010 | **Retain as decision, Verified exposure gap.** Shipped stdio schema/dispatch does not register Core graph queries. This is a scope/intent decision, not an authorization bypass. |
| FR-011 | **Retain dormant, Verified code shape.** `WatcherHost.cs:211–226` discards receiver task and returns before observing the bind inside the receiver. No normal desktop startup caller found; only qualifies if OTLP is revived. |

## Independent challenge and residuals

Enterprise Architecture: **PASS-WITH-CONDITIONS**, evidenced architectural direction; not
original-workflow clearance. It challenged the agent-facing graph, and treated freshness/byte
closure as unproven until newer controls were inspected. Those Core controls and their scope are
now distinguished from the open shell proof. Distributed Systems: **PASS-WITH-CONDITIONS** for
the wave reconciliation, **not** clearance for later delivery/ordering/replay changes. It
specifically challenged treating a narrow T41 join, draft proof, or witnessed F5 as whole-wave closure.
Test Architect: **BLOCK on full readiness**, not on reporting these results. The challenge
found the later WL-1a acceptance receipt and the weak D-1 unclassified oracle; both are
reflected above. It confirmed that the manual workflow gate does not prove alert delivery and
that the T41 red/green applies only to the test-control gap. The required product proof stays open.
Review source evidence and residuals do not clear Security, Data, Privacy, accessibility, AI,
or Release for new implementation or general rollout. No hard veto was self-cleared.

| Status | Result |
|---|---|
| **Completed** | Source reconstruction, original-intent and wave crosswalk, verified and conditional findings, and a proposed backlog. |
| **Remaining** | Exact-SHA hosted release proof, operator-attended WL-S/WL-1b evidence, and explicit disposition of held/deferred scope. |
| **Best next action** | Triage the [backlog](../backlog/forensic-review-rev110.md) and obtain the operator's desk/demo evidence before authorizing another Workbench node. |
