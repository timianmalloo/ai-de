---
id: spec-repository-startup
title: "Repository startup: files now, conversation first"
type: spec
status: proposed
owner: "@timianmalloo"
phase: workbench
tags: [startup, workbench, native-harness, indexing]
links:
  - { to: spec-workbench-loops-ux, rel: refines }
  - { to: spec-addendum-d-compile-step, rel: relates-to }
  - { to: review-ui-repository-startup, rel: relates-to }
review-by: "2027-03-10"
summary: >-
  Specifies the first-run and return flows for immediately browsing files and writing a free-form
  prompt while indexing prepares Understand and qualified native routes become available.
---

# Repository startup: files now, conversation first

## Part A — Functional

**Problem.** Repository open presently asks the operator to connect several workflows before they can type or understand what was loaded. The core scenario is returning to a trusted local repository with a usable native harness: choose the repository once, see files, type ordinary prose, and know where a deliberate send will go. The occasional reader can choose Understand instead without creating or sending work.

**Conceptual model (DDD).** In Workspace Entry, a **workspace** is the repository and checkout being shown. Its identity owns the invariant that file inventory, index status and navigation all name that checkout; an old completion cannot become another checkout's state. A **conversation** is the workspace's existing session; its aggregate records durable turns separately from the mutable **draft** and never transfers one workspace's draft to another. A **native route** is a value describing the explicitly known executable/profile/capability state, not a credential. A **prepared request** is the existing immutable input and route snapshot eligible for explicit dispatch; route, policy or input changes invalidate it. An **index snapshot** is the existing revisioned projection and coverage; the **index run** is its producing operation, not an attribute that makes an older snapshot current. No new durable schema is authorized here; derive startup status from the current sources. No numeric measures are persisted by this spec.

| Story | Acceptance (Given / When / Then) |
|---|---|
| RE-01 Open without a wizard | Given a permitted local repository, when the operator opens it, then Files and a focused, editable free-form draft appear without a modal, chosen purpose, authentication result, or graph. Focus remains on the draft until the operator moves it. A returning session's saved draft and selection are not replaced; deliberate New Session starts a separate draft. A failed/canceled repository open does not create a session or start an index. |
| RE-02 Index without waiting | Given a permitted local checkout, the host verifies its resolved identity, current trust and file containment. Unknown, untrusted or revoked checkouts are browse-only; revocation fences publication. Only the parse-only extraction path (for C#, the Roslyn `CSharpExtractor` and `CSharpProjectReader`) may run automatically: no build evaluation, package restore, hooks or repository-controlled subprocesses, even in a trusted checkout. Repeat open or ordinary manual Index joins the active run; force never overlaps its writer. Ready, partial, canceled, failed and unsupported are distinct. Retry is available for retryable outcomes; a matching stale snapshot remains browsable and labelled while trust permits. Switching repos detaches or cancels the old run. Tests through startup must fail if a denied/revoked checkout publishes, an out-of-root link is read, or startup invokes execution or restore. |
| RE-03 Use the native default | A saved workspace route wins only when positively reverified. An application default or the sole qualified route is eligible only when no workspace route was saved. With neither an eligible preference nor a unique qualified route, present Choose harness; an unavailable saved route offers explicit reselection or recheck. Open and credential changes are passive: no native launch or sign-in without a deliberate action. Given a request prepared on A, when A becomes invalid while B qualifies, then keep the draft, invalidate the review, send nothing, and require explicit selection and a fresh review before B can be used. No account, provider or API-key fallback. Recognize Copilot, Claude, Codex, Gemini CLI and Antigravity as distinct targets with actual states; keep the other AC-H01 targets. Missing adapter/protocol qualification is not missing installation. |
| RE-04 Write and prepare | Given no route or a failed probe, when the window opens or credentials change, then the writer still accepts and retains multiline Markdown, code and history. Rich/source behavior follows AC-E01; indexed completion may be unavailable, basic editing is not. Free-form text starts immediately. Existing governed fields remain required at preparation where the policy applies; expose them on demand, and never manufacture a user's consent, scope or exact input. Routing and preparation disclosures stay available before any explicit Send. |
| RE-05 Conversation and execution | Given a valid prepared request, only explicit Send may start a run. Recheck the exact executable, native profile, account, billing route and permission posture; pass a sanitized child environment per ADR-0042 so an inherited key cannot override that route. Render existing execution events with outcome, attribution, tools, permissions and recoverable errors. Pin each attempt to its submitted input and actual route. Test zero implicit launches and refusal on changed identity. A deliberate native launch is not a sandbox for repository hooks or extensions. New events do not steal scroll/focus from earlier output. |
| RE-06 Pivot to Understand | Given Files and an open conversation, when the operator chooses Understand, then show current index state or matching grouped map and offer the evidence-first drill-down. An unindexed file does not imply a graph match. Return in one action to the same workspace, draft, caret and run. Retain file tree and source as orientation/evidence rather than treating typing and understanding as two setup modes. |

**Non-goals.** New billing/API clients, secret ingestion, hidden fallback, enabling unqualified harnesses, model-backed route selection, forced reindexing, new indexer, Sequence enablement, a new editor framework, or schema migration.

**Quality and governance.** ISO 25010: suitability (six stories above), performance (Part C), compatibility (dirty/unchanged revisits and existing sessions), interaction/accessibility (Part C), reliability (duplicate opens and late completions), security (trust, explicit native route, no implicit permissions), maintainability (reuse existing editor, projections, route and attempt contracts), flexibility (capabilities by harness/version, not assertions across families), safety (no startup execution or unrequested submission). Local file inventory must be bounded and must not follow a link outside the permitted root or open protected datasets; no prompt, path, credential, environment values or native account identifiers in default telemetry. Add start, readiness, coverage, duration and outcome measurements on normal paths. Release incrementally with the existing explicit session and index routes as recovery. The AI tier is human-authored text with deterministic routing/preparation policy and explicit native tool execution; optional assist may not be required to start (existing governed orchestration, not a new autonomous model loop).

## Part B — UX

The primary keyboard operator wants a first useful keystroke, not a setup exercise. A first-time user needs an example prompt and proof that the correct repository opened. A returning user needs session continuity. A read-only visitor needs Files and Understand before committing to a conversation.

```mermaid
flowchart TD
    A[Open repository] --> B{Accessible checkout?}
    B -- No --> C[Explain and choose another repository]
    B -- Yes --> D[Files and focused free-form conversation]
    D --> E[Queue safe incremental indexing]
    D --> F[Resolve existing native route without blocking draft]
    E --> G{Index result}
    G -- Ready or reused --> H[Grouped map available in Understand]
    G -- Partial --> P[Label coverage and offer retry]
    G -- Failed --> I[Explain failure and show matching stale snapshot]
    G -- Canceled --> Q[Show canceled; offer retry]
    G -- Unsupported or browse-only --> U[Explain boundary; keep Files usable]
    P --> R{Retry?}
    I --> R
    Q --> R
    R -- Yes --> E
    R -- No --> D
    U --> D
    F --> J{Qualified native route?}
    J -- Yes --> K[Show route; prepare and send only on request]
    J -- No or ambiguous --> L[Draft remains; offer choose, recheck or native sign-in]
    L --> S{Route recovery}
    S -- Cancel or still not ready --> D
    S -- Qualified --> K
    D --> M[Understand pivot]
    M --> H
    M --> G
    H --> D
```

**Information architecture.** Repo identity and the Work/Understand switch are always visible. Main column: transcript above a free-form composer, visible destination, then explicit prepare/send. Supporting column: Files with exact-name find; collapse it, do not hide it by default on standard desktop width. On narrow docks, retain the composer and expose Files as a single named panel action. Index is a quiet status line with evidence and retry; it is neither an alert for ordinary progress nor a modal. No purpose, tier, account or worktree form before drafting; advanced settings remain reachable. Never auto-pivot or move focus on completion.

**Flow constraints.** Zero additional required clicks to start typing after repository selection; one keyboard-reachable action between Work and Understand. Test that the first keystroke reaches Prompt after the permission decision. Status updates must neither move focus nor reannounce unchanged text. Explicit route selection/native connect preserves the draft on cancel and success; after success, the operator still reviews before sending. On failed view rendering, keep file navigation and offer **Return to Work**; activating it restores Work and focuses Prompt if available, otherwise its editor recovery control. Closing help or review returns focus to its invoker if it survives, otherwise Prompt or its recovery control. Returning from Understand focuses the same Prompt selection and caret. D1's unavailable sequence notice remains in Understand only.

## Part C — UI

**Archetype:** D1 Generative Stream Thread inside the existing PerspectiveShell. The dominant job is composing and reading a stream, not completing a wizard. Adapt D1 to Windows/WPF/WebView2, desktop-bound, keyboard-first, local-first, with a persistent file master list and hard-cut perspective switching. Use `DESIGN.md` roles for text, surface, contrast, focus and status. No new decorative motion; follow-latest is explicit and respects reduced motion. Windows keyboard guidance is the native reference; high-contrast theme must map through system roles.

| State | Required copy or behavior |
|---|---|
| No repo / loading / access failed | “Open a repository.” After selection show the named repo and non-blocking discovery. On refusal, say what failed and offer another path without implying that anything opened. |
| No turns / active / earlier output / stopped | “What would you like to work on?” Keep editable prompt separate from the ordered transcript; expose controls only when supported. Reading earlier output offers “Follow latest”; distinguish stop requested from acknowledged. |
| Route checking / ready / unavailable / multiple | “Checking existing harnesses”; “Using [harness] · [local profile label when known]”; “[Harness] needs sign-in” only with evidence; otherwise “Not verified” or “Choose a harness to send.” Always retain draft. |
| Index queued / running / ready / stale / partial / failed / unsupported | Report phase, elapsed seconds and known scope counts; omit unknown denominator. Display distinct ready/supported, partial, failed and stale copy with correct actions. Preserve usable Files and revision evidence. |
| Hover / focus / disabled / crowded | Tokenized, visually distinct focus; accessible name plus state and reason, never color alone. Disabled send has a nearby actionable explanation. Virtualize Files and history; offer exact-name find. Never hide the route or compositor in overflow. |

**Performance and accessibility oracles.** Provisional acceptance budgets on an isolated Windows fixture of 10,000 files: once workspace permission resolves, first editable input and first file batch each within 2 seconds at p95 over 20 cold runs. Separately, hold analysis and route verification behind test barriers. Every gated run must show the first file batch and accept a first keystroke before either barrier is released; releasing either must not move focus or lose text. Record fixture, host, version, counts and cold/warm state; revise targets only from measurements. Prove tab order (including WPF/WebView handoff), visible focus, Narrator, 200% scaling, high contrast, and enough targets/contrast to meet WCAG 2.2 AA. Headless tests do not clear native accessibility.

**Composed workspace-oracle (RE-01/02/06).** Hold checkout A's index completion, switch to B with a same-named file, and type in B. Then release A and deliver a partial B result. Fail if B shows A's files, status or graph; if B's partial result is labelled ready; if an unindexed B file claims a graph match; or if Work → Understand → Work changes B's draft, caret or attached run.

**AI trust.** HAX G1/G2 (real capability and limitations), G7/G8/G9 (invoke/dismiss/correct without losing draft), G11 (route and preparation explained), G12/G16 (resume continuity and exact scope/effect). Wayfinder = optional inline example; Governor = explicit prepare/send and native permission boundary; Trust builder = route identity, provenance, stale and unknown states. Wrong results can be corrected without altering submitted evidence. Do not show made-up quotas, usage, progress or reasoning. No pricing changes.

## Evidence, amendments and gates

- **Verified:** user feedback and the source anchors in the linked critique. AC-E01, AC-R02 and AC-H01/H02 already require quality, attribution and native profile reuse. ADR-0033 defaults task class. This proposal changes *entry sequencing and primary presentation*, not the compile or permission contracts. The explicit configuration sheet remains a secondary entry. Existing “workbook first” and manual-index copy must be reconciled in dependent acceptance surfaces before release.
- **Inferred:** this placement reduces first-use cognitive load because it removes compulsory decisions before the first useful action. Measure via time to first edit and one-action pivot, not anecdote alone.
- **Flagged:** which harness/version/profile actually qualifies; source census time on real repositories; production keyboard and visual quality. Do not assert a cross-profile default by enumerating executables.
- **Independent specification gates (2026-12-10):** UX/IA PASS (route and index recovery, return paths); Security & Identity PASS (checkout admission, parse-only index, passive discovery, exact dispatch); Test Architect PASS-WITH-CONDITIONS (acceptance oracles are falsifiable; no red-first or composed application result yet).
- **Gates pending:** composed red-first and green application proof, independent native WCAG/Windows proof, and implementation-level security qualification. Strong counterexamples: simultaneous A/B attachment, stale first-send route, installed but unqualified provider, and partial snapshot while typing. None can be removed from implementation proof.
