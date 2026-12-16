---
id: kb-rust-factory-references
title: "Reference contracts for the Rust workbench"
type: knowledge
status: in-review
owner: "@timianmalloo"
phase: discovery
tags: [protocols, provenance, accessibility, rust]
links:
  - { to: kb-rust-ai-software-factory, rel: relates-to }
  - { to: architecture, rel: relates-to }
review-by: "2027-03-10"
summary: >-
  Distinguishes live editing, bulk code indexing, agent sessions, tool access and build
  provenance, and records the qualification boundaries of each reference.
---

# Reference contracts

[Overview](../../../previews/knowledge/rust-ai-software-factory/index.html) · [Sources](../../../previews/knowledge/rust-ai-software-factory/sources.html)

These are role and scope references, not adopted production versions. **Verified** below means the cited source documents the stated behavior. An adapter, install or timing claim requires execution on the intended version and host.

| Contract or reference | What it establishes (Verified) | Non-equivalence / implication (Inferred) |
|---|---|---|
| [Agent Client Protocol v1](https://agentclientprotocol.com/protocol/v1/overview) [P9] | Negotiated initialization, prompt turns, streaming updates, client permission requests, cancellation and advertised optional methods such as session resume. | A normalized stream can preserve capability and provenance, but cannot invent permission, resume or tool support. Preserve raw transcript access and reject incompatible calls. |
| [Model Context Protocol, dated reference](https://modelcontextprotocol.io/specification/2025-11-25) [P10] | Host/client/server protocol for context and tools with capability negotiation. | MCP is not a renderer interface, cross-provider session migration or a blanket trust grant. Check the actual server revision and supported permissions at qualification; this dated reference is not a claim about the latest draft. |
| [LSP 3.18](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.18/specification/) and [SCIP](https://scip-code.org/) [P7, P8] | LSP negotiates live language features and document operations; SCIP describes language-independent bulk indexes for navigation. | Overlay editor intelligence for live edits; use immutable indexes for reproducible graph queries. Neither is a complete architecture or runtime call graph. |
| [Tree-sitter](https://tree-sitter.github.io/tree-sitter/) and [Roslyn](https://learn.microsoft.com/en-us/dotnet/csharp/roslyn-sdk/compiler-api-model) [P5, P6] | Incremental syntax trees versus compiler binding and semantic analysis. The listed [C# SCIP producer](https://github.com/sourcegraph/scip-dotnet) itself uses Roslyn [P8]. | Defining a new shape-compatible index does not prove semantic parity. An external Roslyn indexer can validate a seam but does not remove .NET from the complete runtime. |
| [ConPTY](https://learn.microsoft.com/en-us/windows/console/creating-a-pseudoconsole-session), [SQLite WAL](https://sqlite.org/wal.html) [P11, P12] | Windows terminal hosting requires channels and a hosted process. SQLite WAL permits concurrent readers with a writer on one host, not a network filesystem topology. | Reuse known operating-system contracts. The host still needs input ownership, shutdown/cancellation, failure semantics and single write authority. Test backup/restore with the chosen journal mode and exact SQLite build, not a raw live file copy. |
| [Rust ABI](https://doc.rust-lang.org/reference/abi.html), [.NET P/Invoke](https://learn.microsoft.com/en-us/dotnet/standard/native-interop/pinvoke), [Wasm Component Model](https://component-model.bytecodealliance.org/design/why-component-model.html) [P2, P3, X3] | Explicit compiled-call conventions, managed/native marshalling, and typed interoperability between separately compiled Wasm modules. | A stable ABI is an intentional contract; native safety, permission scopes, process recovery and third-party extension policy are separate decisions. |
| [WCAG 2.2](https://www.w3.org/TR/WCAG22/) [Q5] | Accessibility reference for web content and interaction. | The candidate must prove a keyboard route to every essential operation, accessible text alternatives for canvas/graphs, focus continuity, readable status changes and real Windows Narrator/UI Automation support; web conformance alone is insufficient. |
| [GitHub Actions artifacts](https://docs.github.com/en/actions/concepts/workflows-and-actions/workflow-artifacts), [SLSA v1.2 build provenance](https://slsa.dev/spec/v1.2/build-provenance) [Q1, Q2] | A workflow can retain outputs; build provenance ties an artifact to how it was produced and its builder. | The artifact, attestation, pass verdict and human disposition are different things. Provenance alone does not demonstrate correctness; expired artifacts cannot count as inspectable evidence. |
| [Branch coverage](https://coverage.readthedocs.io/en/latest/branch.html), [evaluation guidance](https://developers.openai.com/api/docs/guides/evaluation-best-practices) [Q3, Q4] | Line execution is different from taking available branch destinations; generative output can vary and evals should be task-specific and calibrated. | Compare like for like, retain missing denominators as unknown, and do not let an agent grade its own output into proof. The provider's logging recommendations do not override AI-DE privacy rules. |

No regulated-data use case was presented. Native permission, privacy and enterprise policy qualification remain relevant before implementation; this research grants no platform permission and sets no policy. [Existing Rust spec](../../../docs/specs/rust-port.md) and [authority architecture](../../../docs/architecture.md) remain the repository references.
