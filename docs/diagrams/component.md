---
id: diagram-component
title: "Component diagram — AI-DE"
type: doc
status: current
owner: "@timianmalloo"
phase: "0"
tags: [diagram, component, c4, architecture]
links:
  - { to: forensic-review-rev110, rel: relates-to }
  - { to: architecture, rel: documents }
  - { to: diagram-layers, rel: relates-to }
review-by: 2027-09-02
summary: >-
  The real assembly and namespace dependency edges of AI-DE, read from the composition roots rather
  than from the architecture prose, with the external systems at the boundary.
review-suggested:
  - { by: architecture, on: 2026-10-18, reason: "2026-10-18 workbench-loops architecture: §WL added, ADR-0039..0045 proposed, Perspective set re-rowed (ADR-0045 supersedes ADR-0017/0030 rows)" }
---

# Recovered context, container and component map — 2026-12-09

Current composition at `beae78d1`. The operator, repository, and external model/provider are
system-context actors. App, Daemon and stdio MCP are process containers; the remaining boxes are
components or stores, not independent deployables. Solid edges are **Verified in source**;
provider execution/egress is a boundary, not a live observation.

```mermaid
flowchart TB
 Operator[Local operator] --> App[AiDe.App — WPF / AvalonDock]
 App --> Client[Local pipe client and shell view models]
 Client --> Daemon[AiDe.Daemon — workspace lock and owner-scoped pipe]
 Daemon --> Core[AiDe.Core — workspace authority]
 Repo[Repository files — untrusted input] --> Extract[Static extractors]
 Extract --> Core
 Core --> Store[(workspace.db: assertions and snapshots)]
 Core --> Query[Bounded projections]
 Query --> Client
 App --> Session[Conversation / composer / compile / run]
 Session --> Envelope[Append-only compilation envelopes]
 App --> Workbench[Notebook / checklist / readiness]
 Workbench --> Client
 Workbench --> Attempt[Attempt host / launch and receipt]
 Attempt --> Client
 Attempt --> Harness
 Daemon --> Records[(Workspace-side Workbench records)]
 Session --> Harness[ACP / ConPTY harness process]
 Harness --> Provider[Optional inference / remote services]
 App --> Watcher[Watcher / board / episode scoring]
 Watcher --> WatchDb[(watcher.db and contract records)]
 Harness --> Stdio[AiDe.Mcp — stdio coordination tools]
 Stdio --> Contracts[(Local contract records)]
 Contracts --> Watcher
 Client --> Views[Graph / tree / evidence / static UML / source]
```

| Claim | Confidence and observed source |
|---|---|
| Shell's normal daemon path | Verified — `MainWindowViewModel.cs:252`, `ShellBootstrap.ConnectOrLaunchAsync` |
| One workspace authority/store | Verified — `AiDe.Daemon/Program.cs`, `WorkspaceCore.Open`, `WorkspaceStore` |
| Extractor set | Verified — `WorkspaceExtractors.Default`: C#, Python, TypeScript, Bicep, EF, SQL, knowledge plus fixture fallback |
| Native/hosted surface composition | Verified — `SurfaceContentFactory.Kinds` and `WorkbenchShell` selection/query wiring |
| ACP/compile/ConPTY and watcher are distinct paths | Verified — App conductor/session roots and `WatcherHost` |
| Authoring and attempt routing | Verified — `WorkbenchShell.cs:3680,3731–3735`, `AttemptHost` and `NotebookService`; actual acceptance is a separate gate |
| Stdio graph gateway availability | Verified distinction — `AiDe.Mcp/Tools.Schema` exposes identity/board/episode, not Core graph tools |
| Provider runtime safety and fidelity | Flagged for version-bound live qualification; local desktop does not mean local inference |

WL-0 addresses the recorded FR-001/002 failure cases. This does not make freshness monitoring
unnecessary. See the current review for what is implemented, held, or unqualified.
