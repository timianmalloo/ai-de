---
id: kb-rust-factory-open-questions
title: "Disconfirmation and open questions for the AI-DE Rust workbench"
type: knowledge
status: in-review
owner: "@timianmalloo"
phase: discovery
tags: [qualification, evidence, rust, risk]
links:
  - { to: kb-rust-ai-software-factory, rel: relates-to }
  - { to: spec-ai-de-rust-port, rel: relates-to }
review-by: "2027-03-10"
summary: >-
  Tests the research against simpler alternatives and lists the observations that would qualify,
  narrow or overturn the proposed direction.
---

# Open questions and disconfirmation

[Overview](../../../previews/knowledge/rust-ai-software-factory/index.html) · [Technology options](../../../previews/knowledge/rust-ai-software-factory/state-of-the-art.html) · [Measures and fixtures](../../../previews/knowledge/rust-ai-software-factory/data-and-constants.html) · [Sources](../../../previews/knowledge/rust-ai-software-factory/sources.html)

The strongest alternative is not “stay in C# forever.” It is **keep the CLI and editor, add evidence links and scoped search to the shell we have, and move only the core seams the port can improve**. This research cannot show that a new host beats that option. All candidate outcomes below are **Flagged** until observed.

| Question | Strongest counterexample or failure | Observation that changes the recommendation |
|---|---|---|
| **Does the rich workbench help more than a linked CLI/editor/CI flow?** | Claude Code, Antigravity and Copilot already provide focused sessions, richer outputs and orchestration [A1–A7]. A pane collection may add switching cost without improving judgment. | Pair tasks with the same evidence: trace a dependency, resume an interrupted task, then decide whether a change is ready. Keep the existing shell unless the richer workbench shows a worthwhile time saving without worsening attribution or decision accuracy. Set the worthwhile difference before the trial. |
| **Can a Rust shell keep Windows parity?** | A webview sample says nothing about multi-window focus, dead-key/IME input, Narrator and ConPTY recovery; native widget claims do not prove these either [U1–U7, P11, Q5]. | One reachable vertical slice: clean offline install, open and type during indexing, prepare and dispatch through a supported native route, inspect failure and restore after restart. Run on a representative Windows machine with keyboard and assistive technology. Keep the WPF bridge if a candidate fails an indispensable path. |
| **Can code understanding remain useful and honest at scale?** | Same-commit edits, conditional compilation, linked/generated files and missing assemblies can leave a plausible but false map; syntax-only cannot replace binding [P5–P8]. | Replay labeled questions on representative .NET solutions and a dirty worktree; show exact revision, supported scope and omissions. Measure time to useful evidence against editor navigation. Scope or disclose weaker semantics rather than silently drawing missing edges. |
| **Which extensions merit an externally stable contract?** | Two built-in panes might share only a selection and command, not a plugin architecture. A Wasm API or process protocol adds maintenance without sandboxing by itself [X1–X4]. | Two independently implemented first-party contributions that survive removal and preserve navigation/restore. Only start external API qualification if an integration needs third-party lifecycle or isolation; test quotas, permissions, fallback and incompatibility first. |
| **Which replay is safe?** | Reactive execution can rerun costly or side-effectful operations; chronological display can masquerade as actual evaluation order [N2, N4, N5, G2]. | Editing a draft, rebuilding a projection, reopening a workbench and previewing an older state must never resend an attempt. Validation starts with a lost receipt and an externally edited file. Recover or show the unknown state rather than retrying. |
| **Can model comparisons and assurance survive missing or biased evidence?** | A differing harness, tool allowance, prompt budget, judge or environment confounds a “better model” claim; green tests can omit relevant obligations [Q1–Q4]. | Pair input, fixture and permissions where that is feasible; otherwise compare named routes, not model effects. Retain samples and explain exclusions. Plant stale coverage, a missing artifact and judge disagreement. If those can render as ready, stop the readiness projection. |
| **Is a more elaborate canvas worth it?** | Useful CAD structure/viewport/history metaphors do not require a geometry engine; a graph can still overwhelm users [G1, G2, G4–G9]. | Prove task improvement with a tree and bounded 2D linked view first. Add specialized rendering only once a representative workload exceeds measured interaction budgets or requires geometry. |

**Design implication (Inferred).** The most informative experiment is one shared, end-to-end job, not independent demos of a graph, terminal and dashboard. Even if the host changes, an attempt's source, result and decision should remain navigable. If that path does not outperform an experienced user's existing tools, the architectural portability of the host does not rescue the product case.
