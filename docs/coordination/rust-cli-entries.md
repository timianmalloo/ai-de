---
id: coordination-rust-cli-entries
title: "Rust CLI++ work, investigations and direct execution"
type: plan
status: in-review
owner: "@timianmalloo"
tags: [coordination, rust, terminal]
links:
  - { to: spec-rust-workbench-execution-goal, rel: implements }
  - { to: coordination-rust-cli-validation, rel: relates-to }
review-by: "2027-01-11"
summary: >-
  Continue the Windows development handoff with explicit work and investigation histories, direct argument handling and the shell fixture gate.
---

## Layer state

| check | result | meaning |
|---|---|---|
| doctor | 12 patterns, effective drivers, no live leases at baseline | Installed once in primary. Inherited doctor check in each tree. |
| pack-doctor | 0 failures, doorbells not recorded | Codex assignments and receipts observed only. No assumption of edit enforcement. |
| ownership | rust-coord epoch 9, Astra 6.3 xhigh Owner, Sol 6.2 high coordinator | Route decisions to rust-next-owner and record formal rulings in docs/notes/rulings.md. Primary operates dispatch and joins. |
| base | a3c22b38, 126 Rust tests passed, 45/50 repository gates | Prior plan links to the execution goal through the docs graph. F6 requires an explicit bridge. |

## Artifact classes

| path / pattern | class | mechanism | coordination needed |
|---|---|---|---|
| docs/docs-index.js, docs/audit/audit-data.js | derived | regenerate | none |
| docs/audit/*.jsonl, .agents/log/*.jsonl, .agents/decisions/*.jsonl | register | append and union | none |
| Rust, gate, workflow, plan and HTML | authored | one writer per file | see assignments, primary owns plan and walkthrough |

## Tracks

| track | owns (authored) | depends on | tier | fan-out cap | budget | exit evidence | harness |
|---|---|---|---|---|---|---|---|
| W0 gate | tools/verify-prompt-shell.py and .github/workflows/build.yml | none | T1 | 0 | 35 calls / 30k output tokens / 25 min | Offline Edge positive, focus mutation negative, self-test registration and workflow coverage green | GPT-6 Luna high |
| W2 entries | entries.rs, store.rs and inline tests | pinned API | T2 | 0 | 50 calls / 45k output tokens / 35 min | Ordered reopen, workspace mismatch, corruption and writer exclusion, idempotent linked promotion and recovery | GPT-6.2 Sol high |
| W1 W3 W4 shell | main.rs, command_line.rs, tests/cli_journey.rs | pinned API then W2 for integration | T2 | 0 | 60 calls / 55k output tokens / 40 min | Exact argv, zero malformed dispatch, cancellation, confirmed promotion, back navigation, reopen and no secret persistence | GPT-6.1 Sol high |

### Contract

Under rust/crates/aide-desktop/src/bin/aide-cli, main.rs declares mod entries; entries.rs exposes pub enum EntryKind { Work, Investigation } (Clone, Copy, Debug, PartialEq, Eq), pub struct Entry { pub id:u64, pub kind:EntryKind, pub text:String, pub obligation:Option<String>, pub origin:Option<u64> } (Clone,Debug), pub struct EntryStore. Exact public signatures using std::io::Result: EntryStore::open(dir:&Path, workspace:&Path)->io::Result<Self>, save(&mut self,id:u64,kind:EntryKind,text:&str,obligation:Option<&str>)->io::Result<Entry>, all(&self)->&[Entry], get(&self,id:u64)->Option<&Entry>, promote(&mut self,source:u64,id:u64,goal:&str,obligation:&str)->io::Result<Entry>. IDs globally unique positive integers. Work requires a deliverable and obligation; Investigation text is a finding or question with no obligation. Same payload retry idempotent, changed payload rejected. Promote one confirmed linked proposal per investigation using aide_core::journeys::promotion domain, no write on preview/cancel. Persist only explicit entry fields. CLI calls existing redact_secrets on each entered text field before save/promotion. Notes and entries must refuse one another's directory. Canonical workspace path binding before replay/recovery. No migration or provider sends.

CLI opts into durable entries with `--entries DIR`. Use `work new ID GOAL | OBLIGATION`, `investigate new ID TEXT`, `work list`, `investigate list`, `work open ID`, `investigate open ID`, `back`, `promote SOURCE ID GOAL | OBLIGATION`, `confirm` and `cancel`. Source and proposed work remain separate. No new global scan guards. The existing gate inventories and immutable fixtures remain in force.

## Serial spine

| item | why it cannot be parallel | who owns it |
|---|---|---|
| Contract | Workspace identity and event grain determine all readers | Owner before dispatch |
| Combined testing, release archive and gates | Use the same code and test host | Primary after W2 and shell stack |

## Seams

| from -> to | the request | resolved by |
|---|---|---|
| entries -> shell | One record per explicit entry. Reopen reads ordered immutable records. No draft or raw process bytes. | Pinned API and process tests |
| shell -> runtime | Same parsed argv at preview and explicit run. Preserve child-only semantics. | Real recipient with malformed-input negative test |

## Struck tracks

| track | why it was not worth its multiplier |
|---|---|
| Separate promotion or preview writer | Same aggregate or dispatch decision. Keep together. |
| W5 signing | No verified publisher. Test unsigned packaging at integration. |

## Order of operations

| # | action | cost | why now |
|---|---|---|---|
| 1 | Pin epoch 9 and freeze contract | one review | No decision edge after pin |
| 2 | Isolate Edge, writer-crash and CLI process tests | three concurrent workers | Independent files and fixtures |
| 3 | Stack gate, storage and CLI commits, conductor join and verify | one recount | Test the merged checkout |

The prior orchestration cost estimate is 15×. Isolation of actual browser, file lock and child processes justifies three workers. Retry transient errors once. At a deadline return evidence and escalate to Owner. At 400k context compact or hand off. Stop when every exit is measured or explicitly blocked. Production authority, independently observed guest, external intake, two-model dispatch and signed migration retain the [previous qualification requirements](rust-cli-validation.md).
