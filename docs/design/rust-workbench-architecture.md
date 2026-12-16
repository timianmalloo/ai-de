---
id: arch-rust-workbench
title: "AI-DE Rust workbench: target architecture"
type: architecture
status: proposed
owner: "@timianmalloo"
tags: [rust, workbench, windows, architecture]
links:
  - { to: spec-rust-workbench-execution-goal, rel: implements }
  - { to: adr-0046-rust-workspace-authority, rel: depends-on }
  - { to: adr-0043-notebook-editor-codemirror-canonical-source, rel: depends-on }
  - { to: adr-0044-coordination-read-model-over-pack-authorities, rel: depends-on }
  - { to: adr-0045-perspective-set-factory-review-understand, rel: depends-on }
review-by: "2027-01-11"
summary: "Replace first-party .NET authority with a Rust core and native Windows shell, preserving a native CLI first and qualifying each seam before adoption."
---

# AI-DE Rust workbench: target architecture

The native shell is the first useful thing. The rest of the workbench helps the developer move from a question to exact source and from a result to a reviewable decision. It does not sit between the developer and the shell. Rust replaces the operating boundaries of the current application, not just its widget toolkit.

**Status: proposed, not implementation clearance.** This design answers [the execution goal](../../previews/workbench/rust-workbench-execution-goal.html), not the older draft-first arrival. [The existing architecture](../../docs/architecture.md) remains authoritative at legacy seams. Source and tests used for the initial characterization must be attributed to the pinned seed, separately from any demonstrated installed baseline. Host, Rust C# semantic parity, real model routes, and release remain gates, not assumptions. The [coordination plan](../../previews/workbench/rust-workbench-coordination.html) owns wave order and admission.

## What stays together

One Cargo workspace, one deterministic core library, and thin Rust entry points for the Windows desktop, workspace daemon and MCP server. Keep modules in the core until an independently launched process, dependency or test boundary earns a separate crate. No public extension ABI, extra service, or new server is needed to prove first-party composition.

```mermaid
flowchart LR
  User[Developer] --> Factory[Factory: terminal at rest]
  User --> Other[Understand / Review]
  Factory -->|terminal keys only| PTY[Native terminal adapter]
  PTY --> Native[Native shell / harness]
  Factory -->|explicit Tools / Notebook| Views[Bundled first-party views]
  Other --> Views
  Views -->|typed intents and query results| App[Windows desktop adapter]
  App -->|scoped command / query| Daemon[Workspace daemon]
  MCP[Rust MCP stdio adapter] -->|qualified tools only| Daemon
  Daemon --> Core[Rust core: validation, folds, query, authority]
  Core --> Store[Workspace SQLite + existing append-only records]
  Core -->|one verified grant per route| Route[Native route adapters]
  Route --> Harness[Separate native harness processes]
  Core -->|scoped read adapters| Evidence[Checkout / bounded extractors / pack / evidence producers]
```

The daemon is the candidate workspace write authority. It is not on the critical path to native terminal input, offline Files or a transient tool draft. An unavailable daemon leaves those local paths usable; durable saves and governed effects report unavailable and retain the draft in memory. Desktop and MCP are clients of the same workspace policy, not alternative paths around it. Preserve qualified legacy transport behavior at the boundary, not the internal class graph. If the measured legacy composition has authority outside this target, characterize it and plan the handoff before replacing it.

## Domain, storage and readers

Use the execution goal's roots: Checkout, Native Session, Work Intent, Investigation, Draft/Notebook, Attempt, Permission Decision, Assessment, Checklist, and Saved Layout. Identity across roots is by reference; one combined view never creates a combined write boundary. A comparison groups two independently authorized attempts. It has no authorization or synthetic terminal outcome of its own.

The [storage decision](../../previews/workbench/rust-workspace-authority.html) carries forward the existing ADR-0039/0041 data rules. The surface list is **artifact or input → scoped validation → canonical fact/reference → deterministic core projection → versioned result → named client view → operator decision**. Query projections and workbench widgets do not write facts they display.

| Surface | Authoritative writer | Reader and failure boundary |
|---|---|---|
| Workspace snapshot, currentness and source | Checkout observation and qualified extractor, with content identity independent of HEAD | A bounded query result supplies both graph and semantic list; opening source verifies the same snapshot and range. Unsupported scope and omitted results stay disclosed. Dirty edits invalidate only dependent results and prepares. |
| Native terminal | Terminal adapter and its own child; native harness retains its credential and permission stores | Factory renders terminal I/O and observes focus and receipt. No text capture into a notebook, request or telemetry unless a separate supported and explicit operation permits it. Hide and resize do not stop the child. |
| Prepared input and comparison | The trusted execution boundary atomically consumes a single-use grant bound to the actor, exact input, snapshot, model, route, destination and effect | Tools shows effective input without dispatch. Each route revalidates live policy, expiry and bounds before consuming its own grant and sending. A binding change or reuse blocks that route; already-attributed results survive. Missing receipt stays unknown and does not restore the grant. |
| Notebook and journeys | Explicit authoring and bridge actions; append-only revisions and source references | Factory restores durable work separately from transient Tools and native input. Understand can conclude an investigation without accepting Work. Confirmation alone may create a linked Work Intent. |
| Assurance | Named test runner, coverage collector, eval runner/judge or proof verifier; human decisions have a separate writer and grain | Review reads four distinct projections. It compares compatible denominators, excludes unknown and incompatible samples honestly, and lets the reviewer open exact permitted evidence. Acknowledgment and acceptance are not evidence observations. |
| Coordination / fleet | Pack authorities and watcher, not AI-DE UI | Read-only projection of provenance and liveness; execute supported mutations only through their authoritative tools. No duplicate leadership, release or consent issuer. |
| Layout / contributions | Host owns preference records | Persist stable identities, not pane processes, approvals or pointers that bypass policy. Unknown contributions give a recoverable placeholder; input owner and other models survive movement, hiding and restore. |

Use **deterministic core plus model-backed tools at the edge** (LOA P1/P2/P7/P8). The native shell path has no model or AI-DE prepare dependency. A model-backed explanation, if retained from the qualified baseline, is a separate attributed bounded attempt; it cannot change the indexed facts or the acceptance decision. Requested route, observed provider model and outcome are three different fields.

## Windows host decision rule

| Candidate | Why exercise or prefer it | What can disqualify it |
|---|---|---|
| Rust Windows host with WebView2 for bundled notebook, source and assurance views; Tauri 2 is the first host candidate | The installed WebView2 runtime is observable. RP identifies reusable CodeMirror content and the product already separates its web asset host. Reuse reduces the rewrite surface, but this benefit is **Inferred** until a native slice works. | First key, IME, focus across docking/restore, isolated renderer authority, a clean offline installer, or timing relative to the legacy host. A browser demo or detection of WebView2 does not qualify this option. |
| Native widgets or a thin Win32 host with isolated web documents | Can keep input and focus ownership outside general web navigation. Prefer the smaller fallback if the first candidate fails only at its terminal/focus seam. | Same native oracles. Rehosting notebook editing is real work. Do not select a toolkit without measuring the required paths. |
| Retain WPF or Roslyn behind a read-only compatibility boundary | Preserves a reference oracle and a supportable fallback while the Rust path earns admission. | A bridge is not the final architecture and may neither write alongside Rust nor remain required at G3. |

The first G1 walking skeleton is one window on a copied checkout: native input before indexing; useful Files and a local draft offline; Tools opens and returns without changing the native line; a typed source selection crosses into a bundled inspector; restore succeeds with one contribution absent. Test the actual host, child and assistive technology. Reuse first-party view assets and Win32 primitives where their real behavior holds. Never ask a model to emulate PTY semantics or claim a syntax-only graph is equivalent to Roslyn.

Start the contribution contract with **identity, activation, selection, queries, focus and restore**. The first two independent contributions are the source inspector and a proof view. Keep their implementation statically registered and separate from authority. The host command boundary derives caller trust from the registered view, not a renderer-supplied claim, and checks workspace scope on each open and restore. Repository content remains inert: it cannot obtain privileged reads or initiate effects. Reject UI-originated raw shell commands, unrestricted file access, and direct permission actions. Exercise these refusals through the actual renderer, including a stale restored reference; a process boundary or a framework capability file alone proves none of them.

## Contracts to prove before replacing an authority

| Seam | Candidate contract | Minimum evidence and failure behavior |
|---|---|---|
| Desktop to core/daemon | Scoped local commands and versioned projections; normal session and workspace identity are checked before serving. Use legacy pipe/wire compatibility only where G0 requires it. | Existing `src/AiDe.Core/Ipc` source is the characterization start. Exercise version mismatch, unavailable daemon, malformed input, wrong workspace and competing writers. Keep offline local operations independent. |
| Terminal, profile and routes | Preserve qualified ConPTY input/output; use native harness launch/permission interfaces from ADR-0042. A route cannot control the active terminal or its sibling route. | Real receipts for first key, Unicode/dead-key/IME, resize, child exit and isolated Stop. Distinguish Stop requested from acknowledged. Observe the receiver for duplicate consumption, revocation between routes and a lost receipt. Hold the same harness in three processes and observe none but the authorized recipient acts. Native credential store stays native. |
| Indexers | Snapshot-scoped adapter gives typed paths, source ranges, evidence class and census; all counters explain admitted and omitted inputs. | Compare C# semantic relationships against the pinned extractor on build variants and missing input. After a dirty edit at unchanged HEAD, current source and both views move together. If semantics differ, expose a named limit and hold G3. |
| Evidence ingestion | Versioned producers validate exact scope, grain, compatibility and source; model evaluation is not synonymous with verification. | Test retry, skipped and not-run cases, absent coverage denominator, unadjudicated eval, proof present but not verified, stale baseline and access denial. Compare wire, rendered views and evidence targets and exercise acceptance refusal. |
| Installer and rollback | Signed Windows installer owns installation identity; controlled workspace handoff owns writer identity. Neither is an inference from the other. | Verify signature offline; prove desktop, daemon, core and MCP on installed bits without first-party .NET/Roslyn; test interrupted handoff and recovery of candidate-era data. Never replay effects to recover history. |

## Default evidence and rollout

| Operator question | Emitting source and oracle |
|---|---|
| What blocked first use? | Startup/focus/first-child-byte spans and UTC qualification results, including time independently spent on indexing. Measure the candidate under the spec's sample and latency rules; use a matched legacy run only for a comparative claim. |
| Did this route send, stop or complete, and what did it cost? | Redacted attempt log, native receipt and attributable provider usage where emitted. Record failure class and duration on normal paths. Missing route, usage or receipt reads **Not recorded** or **Unknown**, not zero or retryable. |
| What did the workbench measure? | Per-snapshot index/disclosure census, producer version and compatible observation counts. Test the missing producer and the stale baseline; neither renders green. |
| Who could write and what did recovery preserve? | Local authority-transition records, normalized export comparison and interruption diagnostics. Snapshot IDs and currency of data are established by state readback, not script exit status. |

Emit structured local diagnostics with trace correlation, stable refusal codes and no prompt bytes, native terminal streams, credentials or sensitive paths in telemetry. Measure queue depths, durations, attempt counts and failure categories on the normal path. An unavailable collector or missing provider value is not a successful measurement. Redaction, retention and scope are part of the production gates.

**Release profile:** G1 walking skeleton → G2 independently qualified slices joined through one composition → G3 signed candidate, history/authority rehearsal and human admission. Retain G0 as reference, not an entry gate. The first G1 probe builds from reviewed synthetic source on one isolated Windows job, with a fixed echo child, pending index readiness and a launch-failure refusal. A pass proves first-key routing on that host, not toolkit selection, IME, release or legacy parity. Each wave keeps legacy authority unchanged until G3. Use platform control defaults; per the [execution goal](../../docs/specs/rust-workbench-execution-goal.md), dedicated accessibility features and qualification are post-port work. Native input, focus, IME and the other Windows oracles above remain required. The initial Rust link/run probe verified `rustc 1.99.1` on `x86_64-pc-windows-msvc`; the observed WebView2 version was `159.0.4402.55`. Neither measurement establishes a chosen host, package readiness, or improved latency.
