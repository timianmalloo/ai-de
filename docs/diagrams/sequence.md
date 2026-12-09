---
id: diagram-sequence
title: "Sequence diagrams — extraction and agent registration"
type: doc
status: current
owner: "@timianmalloo"
phase: "0"
tags: [diagram, sequence, extraction, watcher, coordination]
links:
  - { to: forensic-review-rev110, rel: relates-to }
  - { to: architecture, rel: documents }
  - { to: diagram-component, rel: relates-to }
  - { to: spec-agentic-watcher-substrate, rel: relates-to }
review-by: 2027-09-02
summary: >-
  The two flows the product turns on: repository change to rendered surface, and terminal launch to
  a scored, attributed episode — with the failure and refusal paths drawn, not only the happy one.
review-suggested:
  - { by: architecture, on: 2026-10-18, reason: "2026-10-18 workbench-loops architecture: §WL added, ADR-0039..0045 proposed, Perspective set re-rowed (ADR-0045 supersedes ADR-0017/0030 rows)" }
---

# Recovered sequence paths and failure boundaries

Source-recovered scenarios at `beae78d1`. These diagrams describe production control flow,
not a captured runtime trace. **Verified** arrows cite the composition below; defects are drawn
as actual missing protections, not idealized checks.

```mermaid
sequenceDiagram
 participant User as Operator
 participant UI as Desktop shell
 participant Boot as ShellBootstrap
 participant D as Workspace daemon
 participant Q as Core projections
 User->>UI: Open local workspace
 UI->>Boot: ConnectOrLaunchAsync
 Boot->>D: Owner-scoped pipe handshake
 D-->>UI: Workspace query/command client
 UI->>D: Bounded graph or source query
 D->>Q: Query current stored evidence
 Q-->>D: Rows, provenance and disclosures
 Note over Q,D: Entry points enforce a serialized budget as well as a row cap
 D-->>UI: Framed response, or explicit transport failure
```

```mermaid
sequenceDiagram
 participant Repo as Repository content
 participant Index as IndexCSharpAsync
 participant Refresh as RefreshScopeAsync
 participant Store as Snapshot store
 Repo->>Index: Content changed, same supplied revision
 Index->>Index: Fingerprint changed or force=true
 Index->>Refresh: Refresh scope with fingerprint-stamped revision
 Refresh->>Store: Read latest committed revision
 Store-->>Refresh: Prior snapshot has a different stamped revision
 Refresh-->>Index: Append replacement scope facts
 Index-->>Repo: New snapshot becomes current
 Note over Repo,Store: WL-0 covers changed source at a fixed supplied revision
```

```mermaid
sequenceDiagram
 participant Operator as Human operator
 participant Composer as Conversation and composer
 participant Compiler as Compile / typed validation
 participant Journal as Envelope events
 participant Agent as ACP or terminal lane
 Operator->>Composer: Draft goal and context
 Composer->>Compiler: Deterministic or explicitly gated model compilation
 Compiler->>Journal: Append compilation provenance
 Compiler-->>Operator: Reviewable typed result
 Operator->>Agent: Deliberate send through chosen lane
 Agent-->>Composer: Streamed result / receipt / failure
 Note over Agent: External provider/tool capabilities need separate qualification
```

```mermaid
sequenceDiagram
 participant Operator
 participant Workbench as Workbench notebook
 participant Host as AttemptHost
 participant Ledger as Workspace attempt ledger
 participant Lane as Configured harness lane
 Operator->>Workbench: Deliberate run of a saved revision
 Workbench->>Host: Dispatch with captured revision and route
 Host->>Ledger: BeginAttemptAsync before launch
 alt Existing dispatch key
  Ledger-->>Host: Existing receipt
 else New attempt committed
  Ledger-->>Host: Created receipt
  Host->>Lane: Open/run configured route
  Host->>Ledger: Append observed outcome
 end
 Host-->>Workbench: Receipt/outcome, not operator acceptance
```

Sources: `MainWindowViewModel.cs:253`, `WorkspaceCore.cs:408–498`,
`ProjectionService.cs:704–750`, `EnvelopeStore`, `AttemptHost.cs:432` onward, and `BoundaryDispatcher`.
Two-phase terminal dispatch and ACP streaming have different receipt semantics; no diagram claims
one common exactly-once guarantee. Periodic independent freshness requeue is not composed today.
The product's static sequence viewer draws type-level call-site scenarios; runtime/method-level
causality is still to build. Registration/episode flows are described in the watcher spec and API
bundle; they are not evidence that a session without environment registration is scored.
