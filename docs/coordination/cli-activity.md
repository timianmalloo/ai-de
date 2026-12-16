---
id: coordination-cli-activity
title: "Rust authoring, review and execution history"
type: plan
status: in-review
owner: "@timianmalloo"
tags: [coordination, rust, workbench]
links:
  - { to: coordination-cli-completion, rel: relates-to }
  - { to: spec-rust-workbench-execution-goal, rel: implements }
review-by: "2027-01-11"
summary: >-
  Compose immutable authoring, human dispositions and execution observations through the existing workspace-bound writer.
---

## Layer state

| check | result | meaning |
|---|---|---|
| Inherited doctor | effective, 12 patterns, no live overlap | Install once in primary. Check every child. |
| Codex | observed-only, doorbells not recorded | Direct receipts and source review |
| Authority | waves-lead epoch 11 and waves-owner | Decisions go to the Owner. Formal rulings recorded in docs/notes/rulings.md. |

## Artifact classes

| path / pattern | class | mechanism | coordination needed |
|---|---|---|---|
| audit and agent JSONL | register | append only | none |
| docs/docs-index.js and audit-data.js | derived | rebuild | none |
| Rust, tests and plan views | authored | explicit owners | one writer each |

## Tracks

| track | owns (authored) | depends on | tier | fan-out cap | budget | exit evidence | harness |
|---|---|---|---|---|---|---|---|
| attempts W3 | comparison.rs and tests/comparison.rs | shared writer | T2 | 0 | 55 calls / 45k output / 35 min | Intent precedes delivery, unknown on lost result, sibling preserved, no raw commands or restored grants | GPT-6.2 Sol high |
| notebook W2 W4 | notebook.rs and tests/notebook.rs | shared writer | T2 | 0 | 45 calls / 40k output / 30 min | Exact multiline save, stale parent refusal, immutable reopen, explicit branch and no implicit sends | GPT-6.2 Sol high |
| disposition W4 | disposition.rs, review_artifacts.rs and tests/dispositions.rs | shared writer | T2 | 0 | 45 calls / 40k output / 30 min | Actor, current work, basis and obligation match. Hold or Defer survives restart. No false acceptance | GPT-6.1 Sol high |

### Shared seam

The one session-owned entry writer exposes EntryStore::history() -> Rc<dyn aide_desktop::history::History>. The trait supplies append(&self, stream: Stream, event: &serde_json::Value) -> io::Result<u64> and read(&self, stream: Stream) -> io::Result<Vec<(u64,serde_json::Value)>>. Each typed stream stores one versioned JSON object per immutable fact. Parse only your stream. Use strict versions and bounded fields. Append before claiming success, fail closed on I/O errors, preserve unknown outcomes. Do not log bodies, drafts, paths, credentials or content. Stream variants Revision, Disposition, Attempt. No new dependencies. CLI main owns wiring. References to EntryStore and EntryKind are crate::entries::EntryStore and crate::entries::EntryKind. In new integration tests prefer subprocess through temporary assembled copy or isolated test modules. Do not change main.rs or shared files.

Comparison keeps new and handle API. Add Comparison::attach_history(&mut self, log: Rc<dyn History>) -> io::Result<()> and Comparison::sync_history(&mut self) -> io::Result<()> plus compare history [ID] in handle. Readback must not grant or replay. Refuse sends on history failure when opted in.
Notebook::new() -> Self and Notebook::handle(&mut self, entries: &EntryStore, args: &str, out: &mut dyn Write) -> io::Result<()> receive text after notebook. Use notebook new ENTRY, line TEXT (only consume one separator), save, open ENTRY REV, branch ENTRY REV, show, list ENTRY. Add Notebook::prepared(&self) -> io::Result<String> for explicit separate preparation of saved content. No dispatch.
Disposition::new() -> Self and Disposition::handle(&mut self, entries: &EntryStore, review: Option<&mut crate::review_artifacts::Review>, args: &str, out: &mut dyn Write) -> io::Result<()> receive text after disposition. Commands include help, preview WORK BASELINE HOLD|DEFER REASON | FOLLOWUP, confirm, cancel and list WORK. Human interactive confirmation only, no auth from supplied actor strings.

## Serial spine

| item | why it cannot be parallel | who owns it |
|---|---|---|
| Writer and versioned event envelope | Shared by all projections | Integration |
| Main dispatcher and merged evidence | One input owner | Integration |

## Seams

| from -> to | the request | resolved by |
|---|---|---|
| writer -> domain | Existing per-workspace lock and one-based global sequence | Typed events with separate version checks |
| Review -> operator | Exact obligation and baseline, no elevation from evidence | Interactive decision only |
| copy daemon -> migration | Exclusive copy authority and revision receipts | Separate daemonic path, no writes to a live legacy store |

## Struck tracks

| track | why it was not worth its multiplier |
|---|---|
| New standalone ledger | Conflicts with the single-writer rule and makes replay ambiguous |

## Order of operations

| # | action | cost | why now |
|---|---|---|---|
| 1 | Retain leadership at epoch 11, verify writer and compatibility | one locked store suite | Prove the seam |
| 2 | Start independent tracks as earlier slots close | total width three | Avoid competing writers or shared mutable paths |
| 3 | Test the combined program on copies, recheck permissions and integrate through conductor | one recount | Only an integrated result can close an exit |

The previous 15× orchestration estimate favors three domain-sized workers. Retry transient faults once. Return a receipt to the Owner on a blocked dependency, unmet exit or budget. At 400k context hand off. Audit roots remain append-only. No full acceptance follows from storing a decision. Older clients may refuse stores once they contain new events. Keep a closed copy for rollback.

## Verified outcome

Notebook text, immutable ancestry and preparation crossed the shared writer. A comparison interrupted after intent reopens as unknown. Context-backed history remains withheld after restart if access cannot be re-established. Hold and Defer are confirmed in a real terminal, bound to an explicit work item and current evidence. Their reason and follow-up are stored as fingerprints. The [current proof](../../docs/proof/cli-delivery.md) and [track costs](../../docs/coordination/cli-completion.md) cover the joined checkout.
