---
id: kb-rust-factory-sources
title: "Source ledger for the AI-DE Rust workbench"
type: knowledge
status: in-review
owner: "@timianmalloo"
phase: discovery
tags: [sources, rust, workbench, comparables]
links:
  - { to: kb-rust-ai-software-factory, rel: relates-to }
  - { to: spec-ai-de-rust-port, rel: relates-to }
review-by: "2027-03-10"
summary: >-
  Lists primary sources and repository authorities by stable citation key. Records what
  was inspected and the limits on using documentation as evidence for deployment or behavior.
---

# Source ledger

[Overview](../../../previews/knowledge/rust-ai-software-factory/index.html)

**Public sources accessed 10 December 2026.** The source's claim is verified at the scope stated. Unversioned docs and README links are rolling sources; confirm their revision, exact feature and license before qualification. The comparison does not imply vendor endorsement, parity or hands-on testing. The repository baseline was inspected at `4cad5b72b4ab7d0e70f459c803b0ad90266eab2c`.

## Repository authorities and evidence

| Key | Source | Used for |
|---|---|---|
| B1 | [Workbench Loops UX spec](../../../docs/specs/workbench-loops-ux.html) | Intended journeys, preparation and review; not a claim of full implementation |
| B2 | [Native harness profile binding ADR](../../../docs/adr/0042-native-harness-profile-binding.md) | Exact route and permission boundary |
| B3 | [Rust parity spec](../../../docs/specs/rust-port.md) | Windows scope, parity gates and candidate qualification, not host selection |
| B4 | [Architecture](../../../docs/architecture.md) and [baseline trace](../../../previews/knowledge/rust-ai-software-factory/state-of-the-art.html) | Shipped seams and links to the composition, producer and watcher code |
| B5 | [Notebook source ADR](../../../docs/adr/0043-notebook-editor-codemirror-canonical-source.md) | Editor reuse and canonical content |
| B6 | [Spec-first factory](../../../docs/knowledge/spec-first-software-factory/index.md), [code knowledge graphs](../../../docs/knowledge/code-knowledge-graphs/index.md), [operational and test dashboards](../../../docs/knowledge/operational-and-test-dashboards/index.md) and [agentic session observability](../../../docs/knowledge/agentic-session-observability/index.md) | Prior AI-DE research that the new corpus connects, not re-derives |

## Porting, protocols and code intelligence

| Key | Primary source | Evidence scope |
|---|---|---|
| P1 | [The Rust Book: Ownership](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html) | Compiler-checked ownership |
| P2 | [Microsoft .NET P/Invoke](https://learn.microsoft.com/en-us/dotnet/standard/native-interop/pinvoke) | Managed-to-unmanaged calls and marshalling |
| P3 | [Rust Reference: ABI](https://doc.rust-lang.org/reference/abi.html) | Explicit ABI rules, not cross-compiler compatibility of Rust representations |
| P4 | [Tokio: Graceful shutdown](https://tokio.rs/tokio/topics/shutdown) | Determine shutdown, signal, and wait |
| P5 | [Tree-sitter](https://tree-sitter.github.io/tree-sitter/) | Incremental syntax parsing |
| P6 | [Microsoft Roslyn compiler API model](https://learn.microsoft.com/en-us/dotnet/csharp/roslyn-sdk/compiler-api-model) | Syntax, symbols, and semantic binding |
| P7 | [Language Server Protocol 3.18](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.18/specification/) | Negotiated editor/language service contract |
| P8 | [SCIP](https://scip-code.org/) and [scip-dotnet](https://github.com/sourcegraph/scip-dotnet) | Portable index shape and concrete .NET implementation |
| P9 | [Agent Client Protocol v1](https://agentclientprotocol.com/protocol/v1/overview) | Negotiated interactive agent/client lifecycle |
| P10 | [Model Context Protocol 2025-11-25](https://modelcontextprotocol.io/specification/2025-11-25) | Inspected dated tool/context protocol, not a latest-version claim |
| P11 | [Microsoft: Creating a pseudoconsole session](https://learn.microsoft.com/en-us/windows/console/creating-a-pseudoconsole-session) | Platform session, I/O and lifetime |
| P12 | [SQLite: Write-ahead logging](https://sqlite.org/wal.html) | Read/write and deployment limitations |

## UI, extensions and graphics

| Key | Primary source | Evidence scope |
|---|---|---|
| U1 | [Tauri 2: Capabilities](https://v2.tauri.app/security/capabilities/) and [process model](https://v2.tauri.app/concept/process-model/) | Webview/core boundary and permission exposure |
| U2 | [Tauri 2: Webview API](https://v2.tauri.app/reference/javascript/api/namespacewebview/) | Child webview instability; not a blanket claim about multi-window support |
| U3 | [Tauri 2: Windows installer](https://v2.tauri.app/distribute/windows-installer/) | Installer and WebView2 distribution choices |
| U4 | [GPUI](https://gpui.rs/) | GPU-accelerated Rust framework and platform coverage |
| U5 | [Slint docs](https://docs.slint.dev/latest/docs/slint/) and [licenses](https://github.com/slint-ui/slint/blob/master/LICENSE.md) | Declarative toolkit and distribution choices |
| U6 | [Iced project README](https://raw.githubusercontent.com/iced-rs/iced/master/README.md) | Typed UI model, runtime and experimental status |
| U7 | [egui project README](https://raw.githubusercontent.com/emilk/egui/main/README.md) | Immediate-mode rendering and integration choices |
| U8 | [CodeMirror guide](https://codemirror.net/docs/guide/) | Editor state, transactions, extensions and rendering |
| U9 | [xterm.js](https://github.com/xtermjs/xterm.js) | Terminal frontend, not the process host |
| U10 | [Dockview](https://dockview.dev/) | Dockable layout precedent |
| U11 | [Cytoscape.js](https://js.cytoscape.org/) | Graph models, queries, layout and visualization |
| X1 | [VS Code extension host](https://code.visualstudio.com/api/advanced-topics/extension-host) and [contribution points](https://code.visualstudio.com/api/references/contribution-points) | Separate declaration and runtime placement |
| X2 | [Zed: Developing extensions](https://zed.dev/docs/extensions/developing-extensions) | Constrained manifest and Wasm role |
| X3 | [Bytecode Alliance: Wasm Component Model](https://component-model.bytecodealliance.org/design/why-component-model.html) | Cross-language typed composition |
| X4 | [JupyterLab: Extensions](https://jupyterlab.readthedocs.io/en/stable/user/extensions.html) | Workbench customization and extension trust |
| G1 | [Onshape: Features and Parts](https://cad.onshape.com/help/Content/PartStudio/features_and_parts_lists.htm) | Feature structure and rollback preview |
| G2 | [Autodesk Fusion: Modeling modes](https://help.autodesk.com/cloudhelp/ENU/Fusion-Designs/files/ASM-DESIGN-MODELING-MODES.htm) | Parametric history contrasted with direct mode |
| G3 | [Zoo Design Studio](https://zoo.dev/design-studio) | Vendor description of agent-assisted CAD; not independent measurement |
| G4 | [wgpu](https://wgpu.rs/) | Rust graphics and compute API |
| G5 | [Bevy](https://bevy.org/) | 2D/3D engine, not a geometry kernel |
| G6 | [Truck project README](https://raw.githubusercontent.com/ricosjp/truck/master/README.md) | Modular Rust geometry kernel |
| G7 | [Open CASCADE Technology](https://occt3d.com/open-cascade-technology/index.html) | C++ geometry and modeling toolkit |
| G8 | [opencascade-rs project README](https://raw.githubusercontent.com/bschwind/opencascade-rs/main/README.md) | Rust bindings; project labels them work in progress |
| G9 | [Fornjot](https://www.fornjot.app/) | Project's own end-of-project notice |

## AI, notebook and engineering math experience

| Key | Primary source | Evidence scope |
|---|---|---|
| A1 | [Claude Code Desktop](https://code.claude.com/docs/en/desktop) | Code workspace, parallel sessions, focused panes and runtime differences |
| A2 | [Claude artifacts](https://support.claude.com/en/articles/17153992-what-are-artifacts-and-how-do-i-use-them) | Editable and shareable artifact surface |
| A3 | [Google Antigravity launch](https://developers.googleblog.com/build-with-google-antigravity-our-new-agentic-development-platform/) | Historical Editor/Manager framing, not current product packaging |
| A4 | [Google Antigravity: Artifacts](https://antigravity.google/docs/artifacts/) | Documented artifact types, review and steering |
| A5 | [VS Code: AI agents](https://code.visualstudio.com/docs/agents/overview) | Inline, workspace and agent session affordances |
| A6 | [GitHub Copilot CLI](https://docs.github.com/en/copilot/concepts/copilot-surfaces/copilot-cli) | Terminal surface and programmatic use |
| A7 | [GitHub Copilot on GitHub.com and Mobile](https://docs.github.com/en/copilot/concepts/copilot-surfaces/copilot-on-github) | Continuation on supported surfaces |
| N1 | [JupyterLab: The interface](https://jupyterlab.readthedocs.io/en/stable/user/interface.html) | Activities, tabs, workspaces and focus mode |
| N2 | [Jupyter notebook format](https://nbformat.readthedocs.io/en/latest/format_description.html) | Cell source, execution count and rich outputs |
| N3 | [JupyterLab: Extensions](https://jupyterlab.readthedocs.io/en/stable/user/extensions.html) [X4] | User-facing extension management and trust |
| N4 | [marimo: Reactivity](https://docs.marimo.io/guides/reactivity/) | Static dependencies, lazy mode and limits |
| N5 | [Wolfram: Doing computations in notebooks](https://reference.wolfram.com/language/tutorial/DoingComputationsInNotebooks.html) | Notebook structure, evaluation order and dynamic output |
| N6 | [PTC Mathcad Prime](https://www.ptc.com/en/products/mathcad) | Engineering worksheet and unit-aware communication; not calculation ordering |
| N7 | [Jupyter Server: Security](https://jupyter-server.readthedocs.io/en/latest/operators/security.html) | Execution authority associated with server access |

## Evidence and accessibility

| Key | Primary source | Evidence scope |
|---|---|---|
| Q1 | [GitHub Actions workflow artifacts](https://docs.github.com/en/actions/concepts/workflows-and-actions/workflow-artifacts) | Run output storage and availability |
| Q2 | [SLSA v1.2 build provenance](https://slsa.dev/spec/v1.2/build-provenance) | Artifact-production provenance, not correctness |
| Q3 | [Coverage.py: Branch coverage](https://coverage.readthedocs.io/en/latest/branch.html) | Example of distinct line and branch opportunities; not a universal tool schema |
| Q4 | [OpenAI: Evaluation best practices](https://developers.openai.com/api/docs/guides/evaluation-best-practices) | Provider guidance on task-specific evaluation, nondeterminism and human calibration |
| Q5 | [W3C: WCAG 2.2](https://www.w3.org/TR/WCAG22/) | Web-accessibility criteria; native assistive behavior still needs execution |
