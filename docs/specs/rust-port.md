---
id: spec-ai-de-rust-port
title: "AI-DE Rust port: preserve the workbench, replace the runtime"
type: spec
status: proposed
owner: "@timianmalloo"
phase: discovery
tags: [rust, desktop, parity, migration]
links:
  - { to: architecture, rel: depends-on }
  - { to: spec-workbench-loops-ux, rel: refines }
  - { to: spec-understanding-views, rel: relates-to }
  - { to: adr-0042-native-harness-profile-binding, rel: depends-on }
  - { to: adr-0043-notebook-editor-codemirror-canonical-source, rel: relates-to }
review-by: "2027-03-10"
summary: >-
  Defines behavior and exit gates for replacing AI-DE's first-party .NET runtime with Rust.
  Tauri 2 is the first candidate to qualify, not a production dependency decision.
---

# AI-DE Rust port: preserve the workbench, replace the runtime

## Part A — Functional

**Problem.** A full Rust port should leave a smaller, maintainable Windows desktop stack without giving up the things that make AI-DE useful: a conversation and tool stream that behaves like a rich CLI; an evidence-linked map of a repository; and a durable record of what was reviewed, sent, and actually ran. Rust is a constraint of this proposal, not evidence that the app will become faster, leaner, safer or portable.

**Baseline and provenance.** GitHub `timianmalloo/ai-de` `main` was read at `beae78d18daa6632374106b8905bb4ec1575963e`. This is the public baseline. Do not import unpublished review or .NET 11 commits into a fork by default. The conversation-first startup intent (Files immediately, background indexing, editable free-form Work, one-action Understand, reusing qualified native profiles) is a target behavior; it is neither a claim about that commit nor a second scope for this specification. Record its accepted spec revision before baselining parity.

**People and jobs.** The developer opens an existing repository and expects to type before discovery finishes. A maintainer starts with packages, relationships, entry points and evidence, not a wall of files. An operator wants to know which native profile ran, what it received, and how to recover without rerunning it. Core keyboard actions must work without mouse-only or hidden canvas controls. The product evidence is the reported empty discovery panes, editor not available before harness authorization, ambiguous index warning and misleading Copilot installation copy; their presence on a new shell must be tested, not assumed.

**Model and invariants.** In Workspace, a checkout and its stable identity bound inputs, revision and visibility; an index snapshot is evidence about that exact checkout with coverage and omissions. In Session, a conversation owns draft continuity and ordered turns. In Execution, one attempt owns immutable prepared input and route identity; status is derived from ordered facts and never inferred from a missing reply. A native route is a capability/profile value, not a credential. In Evidence, a fact is a versioned assertion with provenance; views and classifications derive from facts. Store grain is inherited per baseline table/event contract: for example, an execution event is one ordered observation for one attempt, not an overwritten last status. Key identities, history and derivations are parity invariants; do not add a duplicate storage model to support the old UI. Rates and latency percentiles are derived, not summed across runs.

**Scope.** Replace first-party desktop, operational core, daemon, MCP surface and their Windows interactions. Preserve behavioral contracts, not WPF APIs, internal type names, or pixel copies. Rust owns the product runtime and operational authority; audited JavaScript assets may render and edit content. Existing Python/PowerShell pack tooling and installed native agent binaries are external tools, not runtime components to rewrite. A Roslyn sidecar is a bounded migration bridge, not a full-Rust exit; do not promise Rust-only C# semantics by switching to a syntax parser and calling the result equivalent. Non-goals: macOS/Linux shipping, new billing paths, undocumented binary compatibility, new model features, and claiming currently unqualified or undispatched Sequence paths are complete.

| ID | Given / When / Then |
|---|---|
| RP-01: Windows starts and works offline | Given a clean supported Windows image, when the signed candidate is installed and opened on a synthetic trusted checkout, then first Files and a focused multiline draft are usable before held index and route dependencies release. Never require network or credentials to browse and draft. Compare cold/warm time, idle/private memory and installer footprint to the baseline on the same host; report p50/p95 and samples, not guessed savings. |
| RP-02: Store and wire are round-trip safe | Given a copy of a baseline fixture with revisions, notebook state, prepared requests, closed and in-flight attempts, when the candidate opens and handles it, then canonical exports preserve IDs, source bytes, order, coverage, consent and outcome; no record disappears or duplicates. Run old client/new server and new client/old server for the declared transition range; unsupported versions return explicit errors. Hold a compatible rollback copy; never allow concurrent writers or first-run automatic destructive conversion. |
| RP-03: Terminal and governed execution hold their boundaries | Given a redirected route, stale permission, disconnect, interrupted ConPTY session, malformed UTF-8/ANSI stream or lost dispatch reply, when it is exercised against the candidate, then there is no silent fallback, duplicated send, crossed terminal input, leaked secret, or orphaned child. After reconnect, replay transcript events with correct attribution; report unknown when no receipt exists. Use baseline fixture, then separately qualify active versions of native providers. |
| RP-04: Coverage and semantic honesty | Given fixtures for multi-target C#, virtual/interface calls, missing packages, Python/TypeScript imports, XAML, malformed input, conversion/link boundaries and scope caps, when extracting or rebuilding, then compare normalized nodes, typed edges, coordinates, provenance and boundary diagnostics with the baseline. Any intentional difference must be named, evidenced, and accepted before cutover. A class relationship must not substitute for a runtime sequence claim. |
| RP-05: Watcher, board and tools survive independent hosts | Given a fixture of versioned local events from supported harnesses, when the candidate watches, restarts and replays reordered or duplicate data, then registration, active episodes, proof pointers, liveness and board/write refusals agree with the baseline. MCP probes cover permissions, malformed requests and unavailable capabilities. A dropped or unauthenticated event never becomes a successful write. |
| RP-06: Replacement can be reversed | Given an upgrade with existing repositories, sessions and permissions, when rollout is stopped or reverted, then the operator can reopen the prior product without losing committed evidence or turning consent into a different capability. Test clean install, offline prerequisite guidance, upgrade, rollback and uninstall in disposable Windows images; untouched origin checkout and vendor credentials survive every path. |

**Measured targets and governance.** ISO 25010 suitability is the six criteria; functional interaction follows Part C. The [execution goal](rust-workbench-execution-goal.md) defers new accessibility-specific behavior and dedicated qualification until after the port. Reliability covers crash/replay, cap, duplication and refusal; performance uses matched p50/p95 cold and warm fixtures; compatibility covers formats and current supported provider versions; security covers path/IPC isolation, provenance, permission, secrets and egress; maintainability counts dependencies/build surfaces, not lines of Rust; flexibility does not mean promising another OS; safety requires human admission and rollback. Default telemetry must measure startup gates, index coverage/time, render timing, terminal queue/drop state, dispatch receipts and failures without recording prompt bytes, tokens/keys or profile identifiers. Reuse native harness ownership and the existing bounded compile→prepare→explicit-dispatch architecture. Rust does not change model tiers or create a new orchestration loop.

### What must actually move

| Baseline surface | Port requirement | Proof before replacing |
|---|---|---|
| `AiDe.App` windowing, perspective layout, composer, terminal, graph and diagrams | Native menus, restore, keyboard, input and focus; reuse only compatible audited web surfaces, with a new typed host bridge | Same in-scope interactive scenario replay in both products; functional Windows input and signed installer |
| `AiDe.Core/Store`, `Facts`, `Projections` and `WorkspaceCore` | Preserve SQLite history, IDs and deterministic views; keep data-reader changes separable from write authority | Baseline→candidate→baseline on copies, historical exports, rebuild and restore after killed write |
| `AiDe.Daemon` and `AiDe.Core/Ipc` | Preserve workspace identity, negotiated capability, framing limits, named-pipe trust and reconnect semantics during transition | Golden wire captures and Windows mixed-version matrix; no arbitrary command/file IPC |
| `AiDe.Core/Extraction` | Port classifiers and supported languages; qualify the harder C# semantic binding separately | Per-language parity corpus including explicit omissions, incremental equivalence and cancellation |
| `AgentPlane`, `Compilation`, `Dispatch`, `Sessions`, `Terminal` | Maintain route proof, exact request and native permission semantics, ConPTY resize/interrupt and job cleanup | Scripted harness plus actual separately qualified versions; adversarial input/output, no ambient-key override |
| `Watcher`, `AiDe.Mcp`, coordination readers and episode proof | Read existing contract, local/external governance and evidence, not just happy-path activity | Cross-harness golden append/replay, no-bypass refusal, scoped MCP behavior and fail/unknown disclosure |
| Fixtures, probes, build, signing and distribution | Reuse behavioral expectations; replace runner and installer packaging, not the tests' oracles | Hosted headless rings and dedicated attended Windows path; verify artifact identity and rollback |

## Part B — UX

**Structure.** Open the existing workspace into Work: repository identity and a Files column, conversational turns and a command-aware editor, visible route/readiness, explicit preparation and sending. A provider selector is exceptional, not part of the first-open path. Understand is a one-action pivot to a bounded grouped map with search and entry points. Drill into a scoped map/class/qualified sequence, then source and provenance. The pivot is not a second session.

```mermaid
flowchart TD
    A[Open checkout] --> B{Allowed to browse?}
    B -- No --> C[Explain; choose another checkout]
    C --> A
    B -- Yes --> D[Files and focused Work draft]
    D --> E{Ready to prepare?}
    E -- Not qualified --> F[Choose or recheck native route]
    F -- Cancel or unavailable --> D
    F -- Qualified --> E
    E -- Yes --> G[Review exact input and route]
    G -- Edit or route changed --> D
    G -- Explicit Send --> H[Attributed stream and outcome]
    H --> D
    D --> I[Understand]
    I --> J{Current index evidence?}
    J -- Partial or stale --> K[Show coverage and valid recovery]
    J -- Ready --> L[Grouped map and scoped paths]
    J -- Unavailable --> M[Files and explanation]
    K --> D
    L --> D
    M --> D
```

**Experience parity.** All setup, no-network, no-route, refusal and retry paths preserve the draft unless the operator discards it. Reading earlier turns stays stable as output arrives. Inspecting an unindexed file does not invent a graph match. Graph traversal has a keyboard-accessible semantic list alternative with the same scope, disclosures and source links. Windows focus and terminal input ownership need just as much characterization as IPC; a browser-renderer screenshot is insufficient.

## Part C — UI and framework qualification

**Archetype.** D1 Generative Stream Thread for Work (the dominant task is formulating and following a conversation); C-family spatial overview with semantic list equivalent inside Understand. First view is conversation, not a wizard or global graph. Reuse `DESIGN.md` roles and the established vocabulary. Show no-repo/working/empty/partial/stale/refused/failed/completed states; use standard control names, focus indicators and explanatory status. Keep commands discoverable via keyboard, preserve cursor or focus on return, show meaningful status changes without repeating each chunk, and keep platform defaults. Core qualification requires IME, 200% scaling, routine keyboard operation, clipboard and focus across dock/float changes. Reserve the existing AI trust patterns: exact review, native controls, attributable stream and disclosure of unknowns.

| Candidate | Verified source | Fit judgment |
|---|---|---|
| **Tauri 2 / system WebView** | [Process model](https://v2.tauri.app/concept/process-model/), [capabilities](https://v2.tauri.app/security/capabilities/), [Windows distribution](https://v2.tauri.app/distribute/windows-installer/). The baseline already ships `src/AiDe.App/Web/composer.mjs` and a bundled CodeMirror asset; its current native bridge is not Tauri's bridge. | **First to qualify.** Best candidate for retaining rich editor behavior and building around a Rust authority. Inferred, not benchmarked. Must prove Windows WebView focus, functional terminal and graph navigation, detachable window ownership, least-privilege commands and offline WebView distribution. Do not assume custom commands are window-scoped by default. |
| Slint | [Official desktop guide](https://docs.slint.dev/latest/docs/slint/). Documents its declarative UI language, widget layer and Rust integration. | Revisit if system WebView fails the native qualification. An alternate must carry the cost and licensing/redistribution review of rehosting or replacing editor, terminal and graph controls. No accessibility or packaging parity claim. |
| egui / eframe | [Upstream README](https://github.com/emilk/egui#readme) documents immediate mode, native Windows support, multiline widgets and AccessKit, and does not target a native-looking interface. | Strong for a custom drawing prototype, weaker as first choice for the product's rich documents and desktop accessibility. No reason to rebuild the editor or make a second UI stack just for graph rendering before measurement. |

**Smallest honest qualification.** Prototype one window with the reused editor and one simulated streamed transcript, exercise a real ConPTY child in an isolated fixture, resize/float/reopen its view, then pivot to a bounded graph and back. Compare bounded rendering on the same representative large fixture (provisional: 1,500 visible nodes with independent data-coverage accounting) and record input delay, p95 frame time and memory on both stacks. Exercise native focus and IME at the same runtime version. Try opening hostile repository content using a synthetic fixture; it must not acquire host commands or cross the workspace boundary. Sign and install on a clean offline Windows VM. Tauri is not selected for production unless these oracles pass. No spike was run in this specification; pin candidate and runtime versions at the gate, not from an installed Rust version.

## Migration sequence and decision gates

1. **Capture before changing.** Tag the public baseline and separately record newly accepted behavior. Capture IPC, SQLite exports, index coverage, short/long terminal fixtures, native route refusals, first-open and walkthrough paths. Mark differences explicitly. Block the affected slice when no characterization path exists.
2. **Prove Windows UI fit before investing in a new store.** Qualify Tauri on the thin vertical slice above using synthetic data and the existing daemon read interface. If unsuccessful, examine the first observed hard failure and qualify the smallest credible alternate; remain on WPF in production.
3. **Replace vertical slices.** Start with read-only workspace/graph queries, then terminal/stream transport with a scripted agent, then exact dispatch and durable write authority, then watcher and tools. Prefer versioned compatible boundaries; never dual-write authorization decisions. Roll each slice back to the pinned WPF/.NET behavior if its oracle goes red.
4. **Replace extraction last where semantics require it.** Keep a versioned read-only Roslyn bridge while Rust implementations are compared on the same inputs. A full-port cutover cannot remove the bridge until semantic parity is proven or the operator accepts a specific, disclosed capability change.
5. **Cut over and retire.** Demonstrate signed clean install, rollout cohort, data recovery and rollback. Remove first-party .NET runtime only when release, data, security and native-harness gates pass. Disclose the deferred accessibility work. If an owner retains Roslyn, label that release a hybrid, not a full Rust port.

**Confidence and review.** Verified: public source revision and component structure, CodeMirror files, upstream framework documentation, and the same-account fork refusal. Inferred: a web-rendered Rust shell has lower editor rewrite cost than a custom widget rewrite. Flagged: real end-to-end latency, signing, Linux/macOS behavior, physical accessibility and C# semantic equivalence. This is a proposed specification, not a cleared design gate. Independent Test Architect, Rust/Windows, security and data reviewers are needed before implementation. Final dependency, compatibility period, and intentional parity deviations remain owner decisions. The offline HTML view is supplied separately because the baseline Docs Explorer already has 100 HTML surfaces.
