---
id: kb-rust-factory-comparables
title: "Experience precedents for the AI-DE workbench"
type: knowledge
status: in-review
owner: "@timianmalloo"
phase: discovery
tags: [ux, notebooks, cad, ide, ai-agents]
links:
  - { to: kb-rust-ai-software-factory, rel: relates-to }
  - { to: spec-workbench-loops-ux, rel: relates-to }
review-by: "2027-03-10"
summary: >-
  Compares interaction patterns from AI tools, notebooks, engineering math and CAD, separating
  documented behavior from the patterns AI-DE could reuse.
---

# Experience precedents

[Overview](../../../previews/knowledge/rust-ai-software-factory/index.html) · [Sources](../../../previews/knowledge/rust-ai-software-factory/sources.html) · [Counterexamples and questions](../../../previews/knowledge/rust-ai-software-factory/open-questions.html)

**Canonical framing.** The field offers three overlapping problems: an IDE coordinates views and commands around a workspace; an agent workbench coordinates independently progressing tasks; a computational notebook ties human reasoning to inputs and outputs. A CAD workbench adds a useful fourth: inspect the same object by geometry, structure, properties and history. AI-DE's framing is different: preserve the *evidence of a software decision* while moving between all four. That combined framing is **Inferred** from the comparison, not a market uniqueness claim. All vendor capabilities here are **Verified in documentation**, not hands-on trials; the “transfer” column is interpretation.

## AI tools: from message to investigation surface

| Comparable | Documented interaction | Transfer and limit (Inferred) |
|---|---|---|
| **Claude Code Desktop** [A1] | Focused Code sessions, parallel work with Git isolation, panes for chat, file editing, terminal, diff and browser, plus side questions. Browser tools and auto-verification differ for SSH. Code, Chat and Cowork are distinct. | Keep an uninterrupted primary thread with a temporary side investigation and a genuine terminal. Keep focus mode, but do not build UI around a promise that every environment has the same tools. |
| **Claude artifacts** [A2] | A reusable, editable output can open next to its conversation and be shared; the product distinguishes artifact capabilities from basic text chat. | Promote durable, separately addressable deliverables. An editable generated dashboard is still an artifact; its numbers do not acquire authority from polished rendering or a share action. |
| **Google Antigravity** [A3, A4] | Launch-era Editor/Manager split showed hands-on work versus cross-workspace asynchronous orchestration. Current artifact guidance describes App and CLI review, including plans, diffs, diagrams, images and browser recordings; the App can preview interactive HTML and accept inline steering. | A milestone inbox and annotation anchored to a plan revision or evidence item are more valuable than keeping every stream visible. Separate version-specific product surfaces from the stable metaphor. A walkthrough or screenshot helps inspect behavior; it does not prove all requirements. |
| **GitHub Copilot** [A5–A7] | Terminal interaction and programmatic use differ from VS Code inline assistance, workspace Chat and cross-task Agents window. GitHub's cloud experience documents continuation across eligible clients and environments. VS Code documents multiple harnesses and model choices. | Match surface to scale: a prompt for the immediate job, a workspace for one task, an inbox for many. Preserve continuity by identity and permissions. Do not equate vendor-supported continuity with transferring a live session, entitlements or context across arbitrary providers. |

### “Multimodal” and “multi-model” do different work

**Inferred synthesis from [A1–A7] and [B1].** Separate input modalities (text, files, selections or a supported image), output representations (stream, diff, diagram, screenshot, chart, structured report), and execution capabilities (terminal, tools, browser, local or remote). Separately represent the **model** used for inference, the **harness** in control of tools and credentials, and the **environment** that actually runs. A model picker is not a harness selector; a media thumbnail is not approval to transmit the file. The same artifact can have a summary card, inspectable structured view and inert fallback. Unaccepted capability or egress is a visible refusal, not a silent fallback from a subscription route or a switch to an API key.

**Inferred testable pattern:** compare independently routed attempts using immutable input and evidence, not by stitching together unrelated transcripts or assuming identical tool capabilities. For actual concurrent writers, use disjoint scopes and isolated worktrees; a shared task view is not a shared write lease.

## Notebooks: a document that owns its reasoning, not the side effects

| Comparable | Documented interaction | Transfer and limit (Inferred) |
|---|---|---|
| **Jupyter Notebook and JupyterLab** [N1–N3] | A notebook interleaves code, prose and typed rich results. Lab arranges notebooks, terminals, editors and inspectors in a workspace; it also has a single-activity mode with layout restoration. Notebook code cells distinguish source, saved outputs and nullable execution count. | A work document can keep assumptions, reference selections, previous runs and outputs together. Show saved historical output and whether it is stale rather than rendering it as today's run. Workspace layout is personal state, not the content record. |
| **marimo** [N4] | Static cell dependencies drive execution; lazy mode marks dependents stale instead. The docs call out untracked mutations as a limit. | Staleness can follow known typed dependencies without assuming arbitrary side effects are inferable. Changing a notebook paragraph or seeing a new git revision must not silently rerun an agent, command or paid eval. |
| **Wolfram Mathematica notebooks** [N5] | Cell brackets show structural extent. Explicit input evaluation yields adjacent output, but evaluation labels rather than display order indicate sequence; dynamic output can re-evaluate later. The notebook combines explanations, editable expressions, controls and rich output. | Show which input revision and attempt produced the result; distinguish “explore these parameters” from “re-run this external operation.” Copy the affordance of manipulable evidence, not a universal live runtime. |
| **PTC Mathcad Prime** [N6] | Engineering worksheets combine typeset calculations, unit-aware quantities, plots, images and explanatory text. PTC presents traceability and communicating design intent as worksheet jobs. | Present evaluation assumptions, measured units, formulas and source together, especially when comparing latency, cost and coverage. A readable worksheet is not independently verified evidence, and AI-DE need not build a numerical engine or emulate a proprietary format. |

**Practical distinction.** A prompt/notebook cell could hold a draft or a declared input; an execution card holds a receipt and result; a proof card holds a claim and its verification. They can look related without having the same write semantics. Keep the **append-only observations** even if the notebook is edited. Recompute safe summaries from existing records; require explicit admission for operations with side effects, new egress or spend. Offer a plain-text/tabular result when a plugin or canvas is unavailable. Render untrusted output inertly by default; Jupyter Server documents that server access can run arbitrary code [N7], so its kernel is not an incidental UI enhancement.

## IDE and CAD: several useful projections of one thing

| Comparable | Documented interaction | Transfer and limit (Inferred) |
|---|---|---|
| **VS Code and Zed** [X1, X2] | VS Code declares contributions such as commands, keybindings and editors and distinguishes local/remote/browser extension hosts. Zed's manifest offers a specific set such as language and theme support; procedural Rust is compiled to Wasm. | A predictable palette, typed panes and scope-aware context are a smaller, clearer target than a VS Code extension clone. Remote placement and UI trust are different questions. |
| **Onshape Part Studio** [G1] | A feature list coexists with the graphics view; a rollback bar shows the model up to a feature. | Show queryable structure next to an inspectable result. A timeline preview in AI-DE should read previous state, not pass for revoking an execution or rolling back another user's source. |
| **Autodesk Fusion** [G2] | Parametric modeling records feature relationships and recomputes when a parameter changes. Direct modeling does not record that history. | Adopt a timeline only for operations with reliable lineage. A source change made outside the host is not fabricated as a native workbench operation. Allow direct file navigation when neither dependency history nor a graph is available. |
| **Zoo Design Studio** [G3] | Vendor describes agent-assisted CAD alongside a geometry engine and offers browser/desktop exploration. | Conversational intent can coexist with precise inspection and direct manipulation. It does not show that an agent result is correct, or that CAD rendering or physical geometry is needed for code analysis. |

**Scale implication (Inferred).** “Immersive” should mean fluid transitions and enough detail to answer a question, not maximum screen occupancy. Open at package/system scale, choose an entry point or constraint, show a bounded dependency path, then inspector and exact source. Pin one selection and link another. Offer a focused view at any stage, and persist the workbench state independently from what the data says. Disclose why an edge exists and which files, scopes or languages were missed. Benchmark question completion against search and editor navigation before paying for a more elaborate canvas.
