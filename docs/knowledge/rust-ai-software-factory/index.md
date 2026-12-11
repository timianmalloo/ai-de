---
id: kb-rust-ai-software-factory
title: "Beyond the terminal: a Rust workbench for AI-DE"
type: knowledge
status: in-review
owner: "@timianmalloo"
phase: discovery
tags: [rust, desktop, software-factory, notebooks, evidence]
links:
  - { to: spec-ai-de-rust-port, rel: relates-to }
  - { to: spec-workbench-loops-ux, rel: relates-to }
  - { to: kb-spec-first-software-factory, rel: depends-on }
  - { to: kb-code-knowledge-graphs, rel: depends-on }
  - { to: kb-operational-and-test-dashboards, rel: depends-on }
  - { to: mockup-prompt-shell, rel: relates-to }
  - { to: spec-rust-workbench-execution-goal, rel: relates-to }
review-by: "2027-03-10"
summary: >-
  Researches how AI-DE could become a Rust-hosted workbench where CLI sessions, repository
  navigation, artifacts and verifiable results stay connected. Separates parity from product
  evolution, with competing host paths and the evidence needed to choose among them.
review-suggested:
  - { by: spec-rust-workbench-execution-goal, on: 2026-12-10, reason: "The execution goal qualifies the shell-first direction, parity and staged Windows release; keep the research overview distinct from delivery requirements." }
---

# Beyond the terminal: a Rust workbench for AI-DE

**Research overview · 10 December 2026 · Options, not an architecture decision**

**Prompt experience follow-up:** [Try the shell-first mockup](../../../previews/workbench/prompt-shell/index.html).
The terminal gets the first keystroke. Compiled preview and model comparison open from **Tools**
without taking over the shell.

**Delivery specification:** [From the native shell to a Rust workbench](../../../previews/workbench/rust-workbench-execution-goal.html)
turns the shell-first direction and the research into Windows parity, UX and release gates.

The CLI is already a good place to tell an agent what to do. It is a poor place to keep the whole job in view once two agents are working, the repository is unfamiliar, and the decision depends on a test report, a change to an architectural boundary, and a screenshot. The step beyond the CLI is not a more elaborate chat window. It is being able to move from intent to execution to source to evidence, and back, without reconstructing the context each time.

A Rust port gives AI-DE a chance to separate the machinery that runs and records work from the surfaces people use to understand it. That is an **inferred opportunity**, not a performance result. The value comes from which things share an identity and which things stay independent, not from making every widget Rust or replacing the native CLI.

## What that could feel like

**Illustrative scenario, not a feature claim.** Open a large repository and type immediately. Ask, “What would it take to change how retries work?” From the same draft, open a scoped map of the scheduler, workers and tests. The map shows which links were compiler-bound, which came from static syntax or configuration, and where the index did not look. Pin a specific worker and its tests as references, then return to the draft with the selection intact.

If the question turns into work, promote the findings into a proposed change without losing the investigation. Compare two qualified harness/model routes against the same input and revision. One can propose the patch; the other can inspect it or take a disjoint task in an isolated worktree. Watch the live stream when you need it. Otherwise, a queue of approval requests, diffs, previews and failures tells you where attention is needed. A route change or new attachment changes the prepared input and calls for a fresh review; opening a screenshot does not grant tool access.

When a candidate comes back, the Review surface shows the changed scope and its obligations. In a hypothetical run, 24 tests pass, two are skipped, one changed branch is unexercised, and the degraded-network eval did not run. These are four different facts, not one green status. Select the uncovered branch to land on its exact source revision; select the missing eval to see the case and why no result exists; select a proof claim to see its input, command, output and verifier. From there, return to the exact attempt and raw CLI stream. That round trip is the product hypothesis.

## The workbench at a glance

| Surface | Primary job | What stays linked |
|---|---|---|
| **Factory** | Draft freely; prepare and approve a run; follow parallel attempts or focus on one. The terminal remains first-class. | Work intent, notebook revision, exact route and permissions, receipt, raw stream, and typed artifacts |
| **Understand** | Start with packages, boundaries and entry points; narrow to a dependency path, code, tests or a diagram. Keep a tree/list path for the same query. | Checkout and content snapshot, pinned selection, source ranges, provenance and omissions; separate investigation purpose |
| **Review** | Decide what the patch demonstrated, what remains open, and who needs to act. A dashboard tile is an entry point, not the verdict. | PR base/head or dirty snapshot, obligations, tests, coverage, eval cohorts, proof verification and human disposition |

**Verified baseline.** The [Rust parity spec](../../../docs/specs/rust-port.md) already names Windows-first replacement, durable record and IPC parity, the native harness boundary and C# extraction as qualification risks. The [Workbench Loops spec](../../../docs/specs/workbench-loops-ux.html) already distinguishes “start with work” from “start with the system”; [Architecture](../../../docs/architecture.md) links the Factory, Review and Understand decisions. The new proposal is the *depth of the links between them*, not new journey names or a claim that the spec's entire target has shipped. See the [baseline trace and migration routes](../../../previews/knowledge/rust-ai-software-factory/state-of-the-art.html).

## What the precedents actually buy us

| Learn from | Carry forward | Do not copy by default |
|---|---|---|
| **Claude Code Desktop, Google Antigravity, GitHub Copilot** | Session continuity, focused and fleet views, reviewable artifacts, and the ability to get to the raw session; display the effective model, harness and environment separately. | Treating a generated walkthrough, a completed chat, or a proposed auto-verification as independent evidence. These products already offer rich surfaces: panes and chat are not a differentiator. |
| **Jupyter, JupyterLab, marimo** | Notes next to inputs and outputs, a navigable work document, and stale output markers where dependencies are known. | A general kernel or automatic replay of agent calls, file writes and CI just because a cell changed. |
| **Mathematica, Mathcad Prime** | Keep assumptions, inputs, derivations and plots together; put explanation beside the technical result, not in a separate chat. | Hiding provenance with the input, equating screen order with execution order, or treating live editable content as a frozen proof. |
| **Zed, VS Code, Onshape, Fusion, Zoo** | Deliberate extension points, synchronized source/structure/inspector views and a timeline that can show how a result came to be. | Importing an IDE wholesale, requiring 3D for repository navigation, or mistaking time travel through records for undo of real-world side effects. |

[Named comparables, primary sources and counterexamples](../../../previews/knowledge/rust-ai-software-factory/comparables.html)

## What makes the host reusable

**Inferred candidate.** Generalize the *workbench*, not a new widget toolkit. A Rust host could own workspace scope, typed commands, attempt events and governed access. A small contribution surface for commands, panes, artifact views and read-only projections would let features fit without a shell rewrite. Link views by stable selection and revision, not by sharing an in-memory widget. Keep the existing authority for notebook source, native credentials and repository evidence; a UI pane is a client of those authorities, not its own store. Start with first-party contributions and compare two independently implemented contributions before freezing an API.

Three routes remain credible. A **Rust host with bundled web views** offers the shortest reuse path from the existing CodeMirror surface, but terminal focus, multi-window behavior, preview isolation and offline packaging could disqualify it. A **native Rust shell** offers more control over custom interaction and rendering, but must earn editor, accessibility and rich-content parity rather than inherit it. A **Rust core behind the existing WPF shell** buys an orderly migration and rollback point, but is a transition with two stacks, not a full-port outcome. [Candidate matrix, plugin boundaries and cutover sequence](../../../previews/knowledge/rust-ai-software-factory/state-of-the-art.html).

## What would make it worth doing

**Inferred evaluation.** Compare against an experienced operator with a current CLI, editor and CI UI, not against a bare prompt. Measure the time and errors involved in identifying the right source and actual route, handling a concurrent review request, and reaching a correct decision about what a change proved. Include cache-cold and partial indexes, a lost receipt, skipped checks and an unavailable renderer. Require keyboard access to the same evidence, including without a graph canvas. Record action count, time to evidence, erroneous approval or attribution, and p50/p95 input and render delay; do not score unrecorded samples as zero. Keep the lighter shell if the richer workbench does not save meaningful time without harming attribution or decision accuracy. Treat Windows parity, evidence honesty and undo/rollback as separate gates.

**Verified:** the source documents and checkout support the precedent and baseline descriptions. **Inferred:** the combined workflow and host options could improve these jobs. **Flagged:** improvement magnitude, real Windows host behavior, C# semantic parity, native harness capabilities by version, and whether a shared contribution contract earns its maintenance cost. No framework or new product behavior was qualified.

## Read the corpus

| Read | For |
|---|---|
| [State of the art and migration choices](../../../previews/knowledge/rust-ai-software-factory/state-of-the-art.html) | Shipped seams, porting patterns, host/component comparisons, contribution and renderer boundaries |
| [Experience comparables](../../../previews/knowledge/rust-ai-software-factory/comparables.html) | AI, notebooks, math tools, CAD and IDE patterns, with transfer limits |
| [Reference contracts](../../../previews/knowledge/rust-ai-software-factory/references.html) | ACP, MCP, LSP, SCIP, Windows, SQLite, evidence and accessibility |
| [Data, measurements and example report](../../../previews/knowledge/rust-ai-software-factory/data-and-constants.html) | What each result means, its grain, comparisons, instrumentation and qualification fixtures |
| [Glossary](../../../previews/knowledge/rust-ai-software-factory/glossary.html) | The terms used to keep journeys, permissions, sessions, modalities and evidence distinct |
| [Open questions and disconfirmation](../../../previews/knowledge/rust-ai-software-factory/open-questions.html) | The strongest reasons not to build it this way, and what would change the conclusion |
| [Source ledger](../../../previews/knowledge/rust-ai-software-factory/sources.html) | Primary documents with access date, repository authorities and provenance limits |
| [Docs Explorer](../../../docs/index.html) | Existing knowledge graph and related work |

[HTML overview](../../../previews/knowledge/rust-ai-software-factory/index.html) · [Canonical overview in Markdown](../../../docs/knowledge/rust-ai-software-factory/index.md)

The Markdown artifacts are indexed in Docs Explorer. Render their offline companions with `render-markdown.py --output` under `previews/knowledge/rust-ai-software-factory/`; the Explorer's separate HTML surface catalog is at capacity.
