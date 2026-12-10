---
id: kb-rust-factory-glossary
title: "Glossary for the AI-DE Rust workbench"
type: knowledge
status: in-review
owner: "@timianmalloo"
phase: discovery
tags: [glossary, rust, workbench, evidence]
links:
  - { to: kb-rust-ai-software-factory, rel: relates-to }
  - { to: spec-workbench-loops-ux, rel: relates-to }
review-by: "2027-03-10"
summary: >-
  Defines the vocabulary used for work intent, execution, code understanding and assurance,
  including distinctions that matter for comparing models, tools and results.
---

# Glossary

[Overview](../../../previews/knowledge/rust-ai-software-factory/index.html) · [Sources](../../../previews/knowledge/rust-ai-software-factory/sources.html)

Repository terms follow the [Workbench Loops spec](../../../docs/specs/workbench-loops-ux.html) and [native-harness binding ADR](../../../docs/adr/0042-native-harness-profile-binding.md) [B1, B2]. Definitions marked *working* apply to this research and do not amend those contracts.

| Term | Meaning here |
|---|---|
| **Workbench** (*working*) | The desktop workspace that brings several views and commands around a task or investigation. It is not a universal widget toolkit. |
| **Work / investigation** | Two distinct starting points: acting on work and understanding a system. Promoting a finding into work does not erase the investigation or combine their identities. |
| **Factory / Understand / Review** | Workbench views serving drafting and execution, repository understanding, and evidence and dispositions. Views can share a scope without owning the underlying records. |
| **Preparation / receipt** | Preparation fixes the input and route to be reviewed. A receipt records what is known about dispatch; it is not necessarily a final result. |
| **Attempt** (*working*) | One admitted execution of a prepared input, with its exact route, observations and outcome. A retry or alternate run has its own identity. |
| **Route / harness / model** | The route records how the work is sent; the harness hosts and controls interaction and tools; the model performs inference. Workspace, identity and execution capability do not follow from the model name. |
| **Multimodal / multi-model** (*working*) | Multimodal means multiple input and output representations (e.g. text, structured diffs or images). Multi-model means intentionally routing and attributing work across models. Neither implies the other. |
| **Workspace / checkout snapshot** (*working*) | A workspace is the operating scope. A snapshot identifies the examined code, including relevant uncommitted content; a Git commit by itself may not identify it. |
| **Index coverage / code provenance** (*working*) | What was actually examined and how an edge or symbol was established. Compiler-bound facts, syntax observations, inferred relationships and runtime observations must be distinguishable [P5–P8]. |
| **Contribution / adapter** (*working*) | A contribution declares a view, renderer or command; an adapter translates a particular producer or protocol at a defined trust boundary [X1–X4]. |
| **Artifact / claim / proof** (*working*) | An artifact is an inspectable output. A claim is an assertion about the work. Proof needs a scoped, checkable path from the claim to an observation and an oracle that can fail. The same screenshot is useful evidence for a claim about rendering and not sufficient for a claim about every input. |
| **Oracle / disposition** (*working*) | An oracle distinguishes outcomes against a stated expectation. A disposition records an authorized human or policy decision after seeing the evidence. Neither is the producer's self-report. |
| **Test result / coverage / eval** (*working*) | A test result records what a runner observed for a case; coverage records which eligible structural opportunities ran; an eval measures behavior on a versioned set of cases under an evaluator and rubric [Q3, Q4]. |
| **Cohort / denominator** (*working*) | A cohort is a set of meaningfully comparable observations. The denominator is the declared set the rate covers, not every record that could in theory exist. |
| **Stale / partial / not recorded** (*working*) | Stale means the record applies to earlier inputs; partial means some declared scope was not covered; not recorded means no trusted observation is available. These can coexist and none means a clean or passing result. |
