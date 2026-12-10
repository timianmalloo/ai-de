---
id: kb-rust-factory-technology
title: "Rust workbench technology and migration options"
type: knowledge
status: in-review
owner: "@timianmalloo"
phase: discovery
tags: [rust, desktop, migration, extensions]
links:
  - { to: kb-rust-ai-software-factory, rel: relates-to }
  - { to: spec-ai-de-rust-port, rel: relates-to }
  - { to: adr-0043-notebook-editor-codemirror-canonical-source, rel: relates-to }
review-by: "2027-03-10"
summary: >-
  Traces the existing .NET boundaries, compares Rust shell and renderer options, and describes
  migration paths that retain observable behavior and clear rollback points.
---

# Technology and migration options

[Overview](../../../previews/knowledge/rust-ai-software-factory/index.html) · [Sources](../../../previews/knowledge/rust-ai-software-factory/sources.html) · [Qualification questions](../../../previews/knowledge/rust-ai-software-factory/open-questions.html)

## The current AI-DE seams

**Verified from repository sources, not a Windows runtime observation.** Grounding started at `spec-ai-de-rust-port`, followed `refines` to `spec-workbench-loops-ux` and `depends-on` to `architecture` and the native-harness ADR, then from Workbench Loops to its evidence base. The graph context returned pre-existing review suggestions, including for the derived-evidence ADR; historical recovery and current source were used for the specific claims below, rather than treating graph reachability as verification. No existing Rust knowledge directory covered this combined question. This work extends, rather than replaces, the [shell](../../../docs/knowledge/ai-native-ide-shell/index.md), [graph](../../../docs/knowledge/code-knowledge-graphs/index.md), and [assurance](../../../docs/knowledge/operational-and-test-dashboards/index.md) research.

| Current seam and evidence | What to keep if its implementation moves |
|---|---|
| **Verified:** WPF shell and daemon boundary are traced in [architecture recovery](../../../docs/architecture.md) and [daemon composition](../../../src/AiDe.Daemon/Program.cs). | Separate rapid first paint, local workspace attach, and an asynchronously bounded index. Mixed-version clients must say what is unsupported. |
| **Verified:** [composer module](../../../src/AiDe.App/Web/composer.mjs) and [ADR-0043](../../../docs/adr/0043-notebook-editor-codemirror-canonical-source.md) give the editor a reusable seam and one canonical source. | Characterize selection, undo, IME, syntax, reconnect and exact submitted bytes. Rich rendering must not become another authoring authority. |
| **Verified:** [ConPTY interop](../../../src/AiDe.Core/Terminal/ConPtyInterop.cs), [boundary dispatcher](../../../src/AiDe.Core/Dispatch/BoundaryDispatcher.cs) and [native route ADR](../../../docs/adr/0042-native-harness-profile-binding.md) are separate concerns. | Terminal process lifecycle and input ownership; exact route, permissions and durable receipts for governed execution. Continue to show an unknown outcome after loss rather than emitting a second send. |
| **Verified:** [C# extractor](../../../src/AiDe.Core/Extraction/CSharpExtractor.cs) uses compiler semantics; [project reader](../../../src/AiDe.Core/Extraction/CSharpProjectReader.cs) reads project files as data and discloses omissions. | Preserve no-build observation behavior and disclose missing metadata, bindings, limits and unsupported features. Never imply static type-level sequences are runtime traces. |
| **Verified:** the [proof verifier](../../../src/AiDe.Core/Watcher/ProofPackVerifier.cs) and [closed-episode scorer](../../../src/AiDe.Core/Watcher/ClosedEpisodeScoring.cs) are separate code paths; [workbench spec](../../../docs/specs/workbench-loops-ux.html) names wider assurance capabilities. | Keep evidence pointers, inspection and scoring distinct. Importing test, eval and coverage results at scale is a hypothesis, not implied by the verifier. |

## Port contracts, not classes

**Verified mechanics, inferred migration path.** Rust ownership is checked by the compiler [P1]. Do not translate shared mutable view-model graphs, WPF bindings, or every C# task literally. First identify what owns the resource. Use event and command values crossing from UI to worker; make the terminal session own its process and I/O; give each long operation a cancellation signal, bounded buffering and a completion/recovery rule. Tokio's shutdown guidance separates signalling from waiting [P4]; which workloads use async vs bounded blocking workers needs a spike. Keep unsafe platform calls at a narrow seam with Windows fixture tests. No source establishes an AI-DE speed or memory win.

| Migration option | What it buys | What weakens the case |
|---|---|---|
| **Versioned process seam / vertical replacement** | Exercise old and new implementations against the same fixture; retain failure isolation and swap one authority at a time. The existing named-pipe seam makes a read-only comparison possible in principle. | Framing, byte caps, negotiation, process lifecycle, retry ambiguity and diagnostics become explicit compatibility work. An OS process on its own is not a sandbox. |
| **Short-lived C ABI bridge for a small hot or awkward seam** | .NET can call unmanaged functions via P/Invoke [P2, P3]. A small stable ABI can be suitable for an owned library with measured round-trip constraints. | Layout, allocation/free ownership, callbacks, panic/exception containment and deployment become shared obligations. In-process faults can take the shell down; do not expose Rust traits, types or allocator assumptions as a plugin contract. |
| **Parallel clean rewrite then cutover** | Allows broad redesign without moving legacy implementation details forward. | Defects can hide across storage, IPC, focus and provider seams until the last day. Useful for a disposable experience prototype; weak as the only migration and rollback story. |

**Possible sequence, conditional on evidence:** (1) pin the baseline fixtures and permission/refusal behavior; (2) compare read-only index and projection output, keeping one writer; (3) qualify real Windows first-open, terminal and editor in the thinnest candidate shell in parallel with fixture work; (4) move exact preparation, dispatch and durable authority behind negotiated seams; (5) qualify watcher, MCP, signed upgrade and rollback; (6) retire .NET only when the required semantic outcomes agree or their intentional differences are accepted. A read-only Roslyn or `scip-dotnet` process can be an interim adapter, not an all-Rust exit. Test open-after-upgrade and rollback on copied workspaces, replay duplicate/out-of-order observations, and compare meaning, not row ordering or byte-for-byte logs alone.

## Desktop host and renderer candidates

Product properties below are **Verified in upstream documentation**; proposed fit and constraints on AI-DE behavior are **Inferred or Flagged**. No candidate was built, installed, profiled or licensed for this work.

| Path | What exists upstream | What would decide for AI-DE |
|---|---|---|
| **Tauri 2 + bundled web UI** | Rust core, OS webview, capabilities, Windows installers [U1–U3]. CodeMirror, xterm.js, Dockview and Cytoscape.js are examples of composable editor, terminal display, docking and graph components [U8–U11]. | Strong candidate for retaining rich editor/artifact capability. Prove one webview per normal window can cover docked panes; child webviews are explicitly unstable [U2]. Prove float/restore, cross-window identity and IME. Drawing an xterm view does not own ConPTY. Limit untrusted previews; app-registered commands need explicit exposure controls [U1]. |
| **GPUI / Zed approach** | A GPU-rendered Rust toolkit with a Windows target; Zed is the concrete editor and extension precedent [U4, X2]. | Useful alternate if interaction and rendering control dominate. GPUI is not the Zed editor, a general plugin surface or an accessible terminal. Qualify text input, UI Automation, editable rich content and platform support before estimating. The project's frame goal is not a benchmark. |
| **Slint** | Declarative language, desktop widgets and Rust integration; multiple upstream licensing options [U5]. | Good candidate for a native-style shell or controlled inspector. Validate editor embedding, menus/docking, assistive technology and licensing for the intended distribution; no parity claim from widget availability. |
| **Iced / egui** | Iced offers typed Elm-style state/messages and a modular native runtime; upstream labels it experimental. egui/eframe provides immediate-mode widgets and custom painting [U6, U7]. | Compare Iced for stateful desktop UI, egui for a dense focused inspector or canvas. Neither README settles polished rich-editor, screen-reader, multi-window or long-scroll behavior. Avoid a second shell just to draw a graph. |
| **WPF + Rust core bridge** | AI-DE already has a shell, a local daemon and a web editor. | Useful fallback/transition when Rust data and query parity are easier to land first. Carries two packaging paths and keeps WPF's composition constraints. It does not satisfy full retirement. |

**Separate IDE and CAD tool roles.** The IDE toolbox is editing (CodeMirror or qualified native widget), terminal rendering plus PTY, a docking/layout host, search, LSP for live editing intelligence, and offline navigation indexes such as SCIP [U8–U11, P5–P8]. A diagram workbench can start with Cytoscape.js and a semantic outline; `wgpu` is a rendering/compute option and Bevy a 2D/3D engine if a measured viewport workload needs one [G4, G5]. Neither computes CAD solids, resolves compiler symbols or provides assistive semantics by itself. Only if physical geometry becomes a product job should Truck (Rust shape kernel) or a bounded Open CASCADE integration (C++ kernel, Rust bindings report work in progress) enter qualification. Fornjot ended without reaching its goals; Rust implementation language is not a maturity signal [G6–G9]. No geometry kernel is needed for code graphs, timelines or linked inspectors.

## Extensibility is three decisions

| Contribution surface | Smallest useful route | Boundary to hold |
|---|---|---|
| **Built-in workbench UX:** panes, renderers, commands and navigation | Compile-time first-party registrations with stable pane/document/command identity. Have a notebook output, code inspector and evidence view prove that activation, focus, selection, restore and fallback actually compose. | Do not freeze a plugin ABI here. Restore must report a removed contribution and preserve other state; navigation does not imply authorization. |
| **Data integrations:** indexers, test/coverage importers, harnesses and tools | Named, versioned process adapters where isolation/restart matters. Use established protocols for the jobs they actually cover. Compare capability, ordering, cancellation, failure, output caps and version negotiation. | Treat outputs as observations with origin and scope. No adapter implicitly owns approval, the store, native credentials or a second canonical record. Isolate with a real policy boundary, not just another PID. |
| **Later external extensions:** third-party logic or viewers | Consider a declarative manifest and limited typed contributions, then a constrained Wasm component for portable computation, or a separately governed external process where native dependencies are necessary [X1–X4]. | Wasm imports and host functions determine access; type safety is not product policy. Do not mount arbitrary HTML in a privileged view. Require explicit permission, quotas, incompatibility/deactivation behavior and a supported version contract before external distribution. |

**Precedent, not equivalence.** VS Code separates contribution declarations from runtime location; Zed publishes a narrower Git/manifest-based extension surface and compiles procedural Rust to Wasm; JupyterLab shows how far a uniform plugin architecture can extend and how much trust that implies. The closest reusable part for AI-DE is identity, lifecycle, policy and projection, not the entirety of another app's extension API.
