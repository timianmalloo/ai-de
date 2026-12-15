---
id: coordination-rust-cli-validation
title: "Coordination plan - Rust CLI++ local validation and release gates"
type: plan
status: proposed
owner: "@timianmalloo"
tags: [coordination, worktrees, parallelism]
links:
  - { to: spec-rust-workbench-execution-goal, rel: implements }
  - { to: coordination-rust-port-resume, rel: relates-to }
review-by: "2027-01-11"
summary: >-
  Integrate a developer workbench on Windows and distinguish repeatable local evidence from G0 through G3 qualification.
---

## Layer state

| check | result | meaning |
|---|---|---|
| Fetch and cleanup | 57643726, 55 linked trees removed after preservation | Local archive/dec15 tags protect retained tips and edits. The W0 census blob 90a7ea29 matches eb057f84. |
| coord doctor | registry ok, 12 patterns, merge driver effective, no live leases, 845 historical untyped requests | Installed once in the primary checkout. Each linked tree inherits configuration and runs doctor. |
| pack-doctor | zero failures, doorbells not recorded | Use explicit receipts. Codex file boundaries are observed only. No reliance on automatic notification. |
| Leadership | rust-coord epoch 8, Sol 6.2 high, rust-owner Astra 6.3 xhigh | Sol 6.3 unavailable. Send decisions to rust-owner, record rulings in docs/notes/rulings.md. |
| Sources | [Execution goal](../specs/rust-workbench-execution-goal.md) refines spec-ai-de-rust-port and spec-workbench-loops-ux in the graph | [Previous receipts](rust-port-resume.md) and [laptop constraints](rust-port-laptop-handoff.md) govern qualification. |

## Artifact classes

| path / pattern | class | mechanism | coordination needed |
|---|---|---|---|
| docs/docs-index.js, docs/audit/audit-data.js | derived | rebuild from graph and audit | none |
| docs/audit/*.jsonl, .agents/log/*.jsonl, .agents/decisions/*.jsonl | register | append through pack tooling | none |
| Rust sources, fixtures and test cases | authored | one writer per row | only at the interfaces below |
| Plan and companion HTML, manifests, lock, packaging, qualification receipts | authored | integration lead renders HTML and checks the payload | serial |

## Tracks

| track | owns (authored) | depends on | tier | fan-out cap | budget | exit evidence | harness |
|---|---|---|---|---|---|---|---|
| shell / W1 + W4 | main.rs and shell-specific modules | frozen signatures | T2 | 0 | 65 calls / 60k tokens / 90 min | interactive child, Files, draft, Factory, Understand, Review, restore, return and explicit errors | Codex Luna 6 high |
| store / W2 | store.rs | frozen signatures | T2 | 0 | 45 calls / 45k tokens / 60 min | writer exclusion, transactional recovery, idempotence, ordered reopen, corruption refusal | Codex Sol 6.1 high |
| runtime / W3 | runtime.rs | frozen signatures | T2 | 0 | 45 calls / 45k tokens / 60 min | child termination, duplicate Stop, unrelated process survival, dirty edits, rename, deletion and failure disclosure | Codex Sol 6.2 high |

All code under rust/crates/aide-desktop/src/bin/aide-cli/ with main.rs declaring mod store; mod runtime;. Use std only. store.rs exposes pub struct Store; Store::open(dir: &std::path::Path) -> std::io::Result<Self>, append(&mut self, id: &str, text: &str) -> std::io::Result<()> and records(&self) -> &[(String,String)] (ordered id,text). Store is held while workbench is open. runtime.rs exposes pub struct Job; Job::spawn(command: &mut std::process::Command) -> std::io::Result<Self>, poll(&mut self) -> std::io::Result<Option<std::process::ExitStatus>>, stop(&mut self) -> std::io::Result<std::process::ExitStatus>. Only acknowledge actual exit. pub struct Watcher; Watcher::new(root: &std::path::Path) -> std::io::Result<Self>, changes(&mut self) -> std::io::Result<Vec<std::path::PathBuf>> (sorted relative changed paths since last snapshot). UI tests may use temporary stub modules only outside git until combined, others use rustc --edition=2024 --test.

## Serial spine

| item | why it cannot be parallel | who owns it |
|---|---|---|
| W0 | Existing census and reference tests establish the comparison point. Production claims depend on a complete real-input recount. | integration lead |
| Freeze the local interface | One writer owns module declarations, manifests and lock. Preserve aide-desktop refusal and existing assertions. | integration lead |
| W4 | Fixture checks cannot establish the integrated journey. Rerun with the actual W2 and W3 producers. | shell then integration lead |
| W5 | Sign, install, benchmark and test recovery on the same admitted bytes. No local certificate found. | release authority after G2 |

## Seams

| from -> to | the request | resolved by |
|---|---|---|
| store -> shell | One immutable record per accepted local operation, scoped by identity. Reopening must retain order and payload. No legacy writes. | pinned interface, replay and corruption tests |
| process -> shell | Distinguish a Stop request from observed termination. Watch only the selected scope. | pinned interface, real process and file observations |
| shell -> integration | No production launcher or guest substitution. Preserve the existing test suite. | workspace tests and interactive review |

The store owns record identity. The supervisor owns child lifetime. The shell projects receipts into the active workspace, never deriving authorization from displayed text. No shared scan guards are added. Contract tests and existing binary refusal tests can pass together because development has a separate entry point.

## Struck tracks

| track | why it was not worth its multiplier |
|---|---|
| Separate W4 UI | Shares state, input and focus with W1. Keep one writer. |
| Separate legacy and release teams | Neither can issue missing authority. Keep comparisons and packaging at integration. |

The planning prior is roughly 15× tokens for orchestration versus a single conversation. Isolation pays here for independent process tests, crash tests and shell input. Each worker has a 400k context ceiling. Compact or hand back at that limit. Report stalled work to rust-coord after two unchanged checks. Retry transient failures once. At a budget deadline return evidence and request a ruling. Stop only on exit evidence or an explicit blocked receipt.

## Order of operations

| # | action | cost | why now |
|---|---|---|---|
| 1 | Reclaim expired leadership for rust-coord, epoch 8. Verify W0 census and locked Cargo suite. | local | Reference before edits |
| 2 | Run isolated tracks with a combined width of three. | see budgets | Fixed seams |
| 3 | Review changed paths, rerun on combined sources, check rulings and invoke conductor join. | integrated recount and gates | Detect incompatible results |
| 4 | Exercise developer build and prepare unsigned validation package. | local | Check real invocation and recovery |
| 5 | Complete remaining qualification in the order below. | external dependencies | Release decisions require independent receipts |

### Qualification backlog

| Wave | Remaining acceptance and unblock route |
|---|---|
| W0 | Reconcile every [census](../proof/rust-baseline-g0-census.md) row to actual integrated checks and versioned reference fixtures. |
| W1 | Obtain a disposable guest and independent observer for native first key, resize, IME, focus, restore and isolation. Hyper-V enumeration was denied. Review the production issuer before enabling it. |
| W2 | Qualify store copies and writer fencing through recovery. Prove work and investigation separation, revision replay, dirty snapshot indexing, C# binding, scope omissions, latency and four assurance cohorts. |
| W3 | Admit bounded intake before external requests. Verify two model routes, independent grants, revocation, replay, Stop correlation, MCP parity and watcher liveness. |
| W4 | Run F1–F7 on accepted producers including unavailable contributions, evidence provenance, restart and return to active work. |
| W5 | Obtain publisher authority. Verify G2, signed install, runtime independence, performance and bidirectional recovery with new records before G3 and retirement. |

| Completed | Remaining | Best next action |
|---|---|---|
| Fetch, cleanup, 79 baseline Rust tests, independent Owner review of development scope | Implementation and qualification | Dispatch isolated workers |

