---
id: adr-0046-rust-workspace-authority
title: "ADR-0046: Preserve workspace authority and history across the Rust port"
type: adr
status: proposed
owner: "@timianmalloo"
tags: [rust, workspace, storage, rollback]
links:
  - { to: spec-rust-workbench-execution-goal, rel: implements }
  - { to: adr-0039-workbench-records-durable-representation, rel: depends-on }
  - { to: adr-0041-execution-attempt-lifecycle, rel: depends-on }
review-by: "2027-01-11"
summary: "Retain the workspace record model and transfer writer authority once per named workspace, without a second ledger or replayed effects."
---

# ADR-0046: Preserve workspace authority and history across the Rust port

**Proposed.** Acceptance requires independent data, test, security and release review. This ADR does not approve any schema change, workspace admission or retirement.

## Context and decision

Changing the implementation language does not change what an attempt, revision, or observation meant. Retain the integrated operational workspace store with the dimensional shape in [ADR-0039](../../docs/adr/0039-workbench-records-durable-representation.md), the existing envelope/event authorities, and the attempt cutpoints in [ADR-0041](../../docs/adr/0041-execution-attempt-lifecycle.md). Retain identities, ordering, format versions, provenance and unknown outcomes. Do not introduce a Rust shadow ledger, dual-write permission facts, or make a model result authorize a command.

Keep the existing history rules. Interval-version purpose/owner/profile facts only as the canonical ADRs permit; mutable layout is a preference, not history. Preserve one revision per saved authoring revision, one attempt per effect eligibility, one ordered outcome record per observation, and one concrete decision per granted action. Add a producer-specific observation only after qualifying its reader and attribution. In particular:

| Record grain | Aggregation and history |
|---|---|
| One test case attempt in a named runner invocation | Counts over disjoint populations only. Replays preserve earlier failures and retries; a final result does not replace them. |
| One coverage opportunity or one report with declared scope and metric | Keep eligible and covered components; percentages are derived, never summed across incompatible reports. |
| One eval sample at exact dataset, input, route, rubric and budget cohort | Keep the sample and adjudication. Recompute the rate from compatible adjudicated samples and disclose ungraded or omitted samples. |
| One proof verification observation at a claim revision and artifact identity | A pointer is not a verdict. Preserve historic verification and derive applicability to the current claim. |

Continue the existing dimensional decision because as-of evidence and interpretability are core product behavior; accept read-time folds and measured indexes. An exact durable shape for new producers is a later slice decision, not a speculative migration. Derived projections must replay without redelivery of commands.

## Transition and recovery

Prove compatibility against copied stores first. Use expand → migrate → switch reads → contract, with distinct exit evidence for each. Never infer missing history, provenance or scope during backfill. Do not copy a live SQLite main file as a backup while it can have uncheckpointed WAL state. Prove a consistent snapshot method on the actual legacy options and exercise restart before bringing a new writer near it.

> **Writer admission trigger:** when workspace ownership is absent, competing, stale or uncertain, neither runtime may write until the named operator restores one proven authority.

The handoff disables and verifies the old writer before admitting a new one. Inventory mutations originating in the desktop, daemon, standalone MCP and discovered legacy or maintenance writers. Every path must use the same mutation fence or be proven excluded. A stale writer or wrong workspace must leave durable state unchanged. Exact locking/fencing mechanics depend on G0 legacy behavior. If the old version cannot participate, require a demonstrated hard external exclusion and verify it after interruption. Without such a mechanism, keep the old authority and refuse cutover.

Verify the named operator and workspace at the authority boundary in both directions. Rehearse refused transitions and interruption without changing the source checkout or vendor credentials. Rollback must reopen the committed legacy history **and** required records created after Rust's admission, without recreating or retrying any external activity. Prefer tested backward reads; otherwise qualify an explicitly approved local recovery reader and its limits. A backup from before admission is not sufficient. Unsupported version combinations are refused visibly and leave the workspace intact.

## Alternatives and proof

A new append-only event store could model the domain but would add conversion, ordering, recovery and replay surfaces before proving the current ones. A read-only adapter is useful for characterization; it cannot by itself complete the port. The cost accepted by retaining the model is reproducing existing durability and historical-read semantics in Rust, then measuring the resulting folds instead of copying computed flags into the new code.

Hold this decision on any difference in normalized IDs, bytes, order, scope, authority or uncertainty. Required evidence includes golden cross-runtime exports, append/interval invariant tests, a rebuilt projection, abrupt kill at the send and handoff seams, dual-writer refusals, candidate-era recovery, and a signed installed run. See F8/F9 and G2/G3 in the execution goal.
