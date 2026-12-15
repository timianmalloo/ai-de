---
id: coordination-rust-cli-validation
title: "Coordination plan - Rust CLI++ local validation and release gates"
type: plan
status: in-review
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
| Sources | [Execution goal](../../docs/specs/rust-workbench-execution-goal.md) refines spec-ai-de-rust-port and spec-workbench-loops-ux in the graph | [Previous receipts](../../docs/coordination/rust-port-resume.md) and [laptop constraints](../../docs/coordination/rust-port-laptop-handoff.md) govern qualification. |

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
| W0 | Reconcile every [census](../../docs/proof/rust-baseline-g0-census.md) row to actual integrated checks and versioned reference fixtures. |
| W1 | Obtain a disposable guest and independent observer for native first key, resize, IME, focus, restore and isolation. Hyper-V enumeration was denied. Review the production issuer before enabling it. |
| W2 | Qualify store copies and writer fencing through recovery. Prove work and investigation separation, revision replay, dirty snapshot indexing, C# binding, scope omissions, latency and four assurance cohorts. |
| W3 | Admit bounded intake before external requests. Verify two model routes, independent grants, revocation, replay, Stop correlation, MCP parity and watcher liveness. |
| W4 | Run F1–F7 on accepted producers including unavailable contributions, evidence provenance, restart and return to active work. |
| W5 | Obtain publisher authority. Verify G2, signed install, runtime independence, performance and bidirectional recovery with new records before G3 and retirement. |

| Completed | Remaining | Best next action |
|---|---|---|
| Local development integration, 126 passing Rust tests and unsigned ZIP check | G0–G3, native desktop and migration evidence | Follow the validation guide and retain the production hold |


## Try the development build

This is the original validation record. For the current executable, use the [entries and quoted commands walkthrough](../../docs/coordination/rust-cli-entries.md#validate-on-windows).

On Windows with PowerShell 7 and Rust installed, run from the repository root.

```powershell
cargo build --release --locked --manifest-path rust/Cargo.toml --bin aide-cli
$notes = Join-Path ([IO.Path]::GetTempPath()) ("aide-notes-" + [guid]::NewGuid())
.\rust\target\release\aide-cli.exe --data $notes
```

The first prompt belongs to PowerShell. Use `exit` to open the workbench. Use `shell` to go back to PowerShell and `exit` again to resume. To go directly to the workbench on a later visit, use `.\rust\target\release\aide-cli.exe --workbench --data $notes` from the same project. Save the printed data path if you will reopen from a different PowerShell session.

| At the workbench prompt | What to observe |
|---|---|
| `files rust/crates/aide-desktop/src` | Bounded source list relative to the selected directory |
| `understand Watcher rust/crates/aide-desktop/src/bin/aide-cli` | Text matches and lines. No semantic binding claim. |
| `draft git status --short`, then `preview` | Nothing runs before the explicit `run` command. |
| `run`, then `status` and `review` | A local executable and separate observation of its exit. Arguments are split on spaces. Use the native shell for quoting, pipes and redirection. |
| `draft ping.exe -n 30 127.0.0.1`, `run`, `stop`, `review` | Request termination of one owned child. An observed exit does not prove termination of its descendants. |
| `note check the watcher`, then `quit` | Reopen with the same data path and run `restore` to check the note. |
| `changes` | A comparison against the last successful snapshot. Short-lived changes between polls may be missed. |

Use a trusted disposable directory for notes. Do not point it at an existing AI-DE store or share it between workspaces. Only explicit notes are durable. Keep credentials out of notes, drafts and command lines. Redaction covers selected forms only. Omitting `--data` creates a fresh temporary store on each launch, which can remain on disk.

Run `pwsh -File rust/packaging/validate-cli.ps1` for the unsigned ZIP rehearsal. It compares extracted bytes with the local build, rejects a modified copy and exercises help on a fresh extraction. It does not authenticate a publisher or exercise an installed upgrade.

## Planned versus actual

| Seat or track | Model | Calls / budget | Total tokens | Cached input | Output | Result |
|---|---|---|---|---|---|---|
| Owner and independent review | GPT-6.3 Astra xhigh | 17 / 24 | 754421 | 693974 | 4017 | Required immutable job identity, honest Stop status and credential regression controls |
| Coordinator selection | GPT-6.2 Sol high | 4 / 10 | 261920 | 200888 | 5366 | Chose workers. The primary session operated dispatch and integration. |
| W1 + W4 | GPT-6 Luna high | 62 / 65 | 7245277 | 7073385 | 44452 | Shell, direct workbench and review fixes |
| W2 | GPT-6.1 Sol high | 30 / 45 | 3098729 | 2943684 | 28159 | Store, contention, Unicode and recovery tests |
| W3 | GPT-6.2 Sol high | 21 / 45 | 1355321 | 1281135 | 19887 | Child ownership and snapshot polling |
| W3 + W4 checkout correction | GPT-6.2 Sol high | 22 / 30 | 1395536 | 1301709 | 13998 | Shared exclusions and clearer terminal help |
| W0, integration and W5, measured through 17:40 UTC | GPT-6.3 Astra | 251 / shared | 26957094 | 26747211 | 48574 | Shared primary session across planning, tests, packaging and integration. Additional closing work excluded. |

See the [validation evidence](../../docs/proof/rust-cli-validation.md) for exact artifact identities and limitations.

Session receipts include input on every turn. The original token budgets underestimated repeated input, especially cached input. Output is included in total tokens. No dollar cost is inferred. Separate worktrees isolated the file and crash tests. One mistaken shell claim on runtime.rs was released before any overlapping edit. The three track sessions returned clean and were rebased into one conductor input. No cross-track API change was required.

### Boundary correction on the real checkout

The first watcher exhausted the 256 MiB budget in a .NET build directory. The follow-up session owns main.rs and runtime.rs only after their original owners returned. It has the same decision path and observed-only Codex boundary, a 20 minute deadline, zero fan-out and a 35k output-token budget. Exit requires an unchanged cap, a successful snapshot on AI-DE and detection of an edited Rust source file under src/bin while ignoring generated output. If the scope is still too large, surface the refusal instead of returning an empty result.

### Independent observations

- A local interactive PowerShell command returned 77 before workbench startup. Exiting entered the workbench. Source search returned a known line, preview had no side effects, a running local child was stopped, and a note reopened in another process.
- Two failed regression tests exposed mutable draft attribution and note leakage. The corrected build passed both. The additional prefixed-key case failed before its fix and passed afterwards. A separate child exited naturally with code 9. Stop reported the prior exit and Review retained the launched command after a draft change.
- Polling the corrected executable in AI-DE completed within the unchanged limit. In a disposable project a simultaneous edit to src/bin/main.rs and generated bin/Debug/noise.dll reported only the Rust source. The next poll reported no change.
- The original reference run observed Grok 1.0.41 against a 1.0.30 fixture. An isolated temporary home with cached Grok 1.0.30 and codex-acp 1.10.0 produced four passing engine initialization checks. No global tool version changed.
- The executable named aide-desktop still refuses production startup with exit 70. The local development CLI does not establish native desktop acceptance, model route parity or signed migration readiness.
