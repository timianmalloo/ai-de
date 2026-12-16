---
id: coordination-cli-interop
title: "Interoperability and active-work return"
type: plan
status: in-review
owner: "@timianmalloo"
tags: [rust, coordination, ipc]
links:
  - { to: coordination-cli-completion, rel: relates-to }
  - { to: spec-rust-workbench-execution-goal, rel: implements }
review-by: "2027-01-11"
summary: >-
  Exercise actual mixed-process peers and protect the single-writer boundary with separate storage and protocol evidence.
---

## Layer state

| check | result | meaning |
|---|---|---|
| coord doctor | effective drivers, inherited 12 patterns. Prior untyped requests remain visible. | Installed once in primary. Run doctor on each linked tree. |
| Authority | waves-lead epoch 13, waves-owner | Refer decisions to Owner, formal rulings in docs/notes/rulings.md |
| Codex | observed-only. Doorbells not recorded. | Check receipts and source hashes. |

## Artifact classes

| path / pattern | class | mechanism | coordination needed |
|---|---|---|---|
| audit and agent JSONL | register | append | none |
| docs index and audit views | derived | rebuild | none |
| Rust sources, fixtures, proof and HTML | authored | one owner each | shared dispatcher and integration belong to primary |

## Tracks

| track | owns (authored) | depends on | tier | fan-out cap | budget | exit evidence | harness |
|---|---|---|---|---|---|---|---|
| peers W0 | rust/packaging/qualification/legacy-peers/ | pins below | T2 | 0 | 60 calls / 48k output / 40 min | Run real same-major C# clients and servers in disposable data roots, then both mixed directions with real Rust | GPT-6.1 Sol medium |
| wire W2 F8 | rust/crates/aide-desktop/src/bin/aide-daemon/ and tests/legacy_ipc.rs | frozen wire | T2 | 0 | 80 calls / 70k output / 55 min | Bounded v2/v3 transport, authenticated connection, retained v1, exact read operations and refusals | GPT-6.2 Sol high |
| copies W5 | rust/packaging/qualification/legacy-stores/ | versioned store | T2 | 0 | 65 calls / 55k output / 45 min | Actual old store and updated copy read via C# and Rust. Compare revisions, IDs, unknowns and ordering | GPT-6.2 Sol high |
| context W4 | rust/crates/aide-desktop/src/bin/aide-cli/active_context.rs and tests/active_context.rs | frozen writer | T2 | 0 | 45 calls / 38k output / 30 min | Return to Work with the same saved revision, baseline and attempt and no restored grants | GPT-6.1 Sol medium |

## Serial spine

| item | why it cannot be parallel | who owns it |
|---|---|---|
| Baseline pins and authority | Mutable stores cannot share writers | Primary |
| Mixed process matrix | Requires real endpoints and independent original readers | Primary after peer handoff |

## Seams

| from -> to | the request | resolved by |
|---|---|---|
| peers -> wire | Match both actual encoding styles and IPC permissions | Same-major then mixed process tests |
| copies -> wire | Versioned synthetic fixture | Read only closed copies |
| context -> integration | Work references verified at reopen | No grant restoration |

Use disposable fixtures and trusted absolute local paths, no registration for a live workspace. Original peers are f137c20e8b0840ead702005b0ebbf6f258f7f779 for wire 2 / schema 1 and beae78d18daa6632374106b8905bb4ec1575963e for wire 3 / schema 2. All fixture projects must build outside the checkout from exported sources. No extra tracked .csproj, no first-party .NET product dependency. Pin and hash original assemblies and record the command arguments without private paths, raw capabilities or credentials.

The peer runner and adapter agree on:
- aide-daemon legacy-serve ROOT WORKSPACE_PATH ENDPOINT. ROOT is an admitted temporary aide-recovery-* copy. ENDPOINT is a test suffix. The full private pipe name is aide-legacy-qa-ENDPOINT, not the production name. Emit a flushed ready line with PID, without secrets. Accept actual IpcClient.ConnectAsync(name, ...) and sequential requests on one connection.
- aide-daemon legacy-client MAJOR PIPE_NAME SERVER_PID WORKSPACE_PATH OPERATION [JSON_PAYLOAD] connects to the pinned owner PID. Accept a genuine workspace-derived pipe or isolated test name only. Open then invoke the selected read operation. Optional JSON payload is v3-shaped on the command line and encoded correctly on wire. Emit one JSON response without tokens. Start with ping, epoch, describe, notebook.revision.latest and attempt.read. No silent fallback. Keep mutations closed until evidenced.
- Coordinate any needed exact grammar changes through the primary. A v2 operation absent from v2 must not be invented. Wire and schema major numbers are independent. The v1 command path is an independent interface. Never claim full support from a successful open.
- Cross-store test shares a synthetic v2 fixture via a documented script. Put it under a disposable ROOT as legacy.db, close all connections, and return its original absolute ASCII workspace identity, notebook ID, revision and authorized expected observations. Use the existing Rust recovery command to import and upgrade a copy, record a new revision, rollback, and compare using the original C# reader on a separate closed copy.

## Struck tracks

| track | why it was not worth its multiplier |
|---|---|
| One worker per operation | Shared framing, authorization and transaction semantics |
| Live cutover | Requires a separate authorized release act |

## Order of operations

| # | action | cost | why now |
|---|---|---|---|
| 1 | Retain or reclaim the same leadership seat; pin exact contracts | one review | Prevent accidental production admission |
| 2 | Run peers, Rust IPC and copy characterization | three workers | Independent disposable roots. Start context as a slot closes. |
| 3 | Reconcile refusals and actual effects, then join through conductor | one recount | Observe common build |

The 15× orchestration prior favors independent processes with distinct evidence. No nested workers. Retry transient issues once. At the row deadline or 400k context give the Owner the measured blocker and remaining variant. Keep unsupported operations closed. This plan does not delegate signing authority or transfer a production store.

## Integration evidence on Windows

The development candidate at `2b26af26` passed **361 tests** across 41 Rust targets on 16 December 2026 UTC. Four explicitly ignored helpers or capture checks were excluded. This is local evidence. The signed release and production transfer gates remain separate.

| Track | Observed outcome | Remaining boundary |
|---|---|---|
| W0 original processes | Sixteen mixed replies checked across the two directions and two major versions. Both original clients rejected a wrong server PID. | Scope is the exercised operations only. |
| W1 protected input | The privacy tests exercise decoded content, argument pairs, model discovery, output and failed confirmation. A concealed baseline cannot create a pin. A broken preview writer cannot grant a send. | Repeat for each new disclosure surface. |
| W2 copy admission and IPC | The pinned v3 client opened a notebook and saved revision 2 on a candidate copy. Reopening and replay returned the original result. The independent prior reader saw the same revision. V2 remains read only. | No live write grant. A second Windows account was not exercised. |
| W3 notebook | Source, rich terminal projection, outline, search, folding, scratch recall, preview, exact undo, diff and caret insertion share one selection. Completion rechecks bytes at unchanged HEAD. A comparison can identify its saved revision after restart. | A prepared comparison alone is not evidence of a dispatch. Linked retries and execution controls remain open. |
| W4 return and assessment | The real process reopens work with pinned references. Historical operator associations remain explicitly unverified. A separate review view joins producer evidence with a named test consideration. | No inference of executed assertions from a green test. Local decisions and investigation closure have separate checks. |
| W5 rollback | A second original-reader fixture observed revision 2 at ingress 18 and the ordered outcomes Dispatched and DeliveryUnknown after reversal. A separate stores fixture exercises revision 3. | Rollback is on owned copies. Approval and installation evidence for a real transfer are still required. |

Use `notebook help`, `context help` and `suggest help` with an entries directory. Run `understand inspect PATH` before `suggest find QUERY`. Inspect numbered matches, then insert one at the caret or dismiss them. Save before `notebook prepare`. Each comparison route still needs an independent preview grant. To reproduce the mixed checks from the repository root, build the workspace with locked offline Cargo and run the following scripts.

```powershell
$daemon = (Resolve-Path rust/target/debug/aide-daemon.exe).Path
$recover = (Resolve-Path rust/target/debug/aide-recover.exe).Path
python rust/packaging/qualification/legacy-peers/runner.py --rust-daemon $daemon --rust-recover $recover
./rust/crates/aide-desktop/src/bin/aide-daemon/legacy-fixture.ps1 -Daemon $daemon -Recover $recover
./rust/crates/aide-desktop/tests/legacy_writes_peer/run.ps1 -Daemon $daemon -Recover $recover
python rust/packaging/qualification/legacy-stores/qualify.py qualify
```

## Execution ledger

The dated snapshot below covers this continuation since 01:07 UTC through 03:53 UTC. It supersedes earlier partial totals for that interval. Each row measures one session from recorded counter deltas. Total includes cached input. The primary row spans the whole integration. No per-command estimate or monetary conversion was used. Work that remained active at the snapshot is included only through its last recorded event.

| Session or task | Model | Calls | Total | Cached input | Output |
|---|---|---:|---:|---:|---:|
| primary | gpt-6.3-astra | 783 | 381,232,013 | 380,402,292 | 228,020 |
| owner | gpt-6.3-astra | 124 | 43,502,401 | 42,899,703 | 52,196 |
| coord | gpt-6.2-sol | 34 | 5,204,880 | 4,737,434 | 27,689 |
| oldsource | gpt-6-luna | 34 | 2,096,378 | 2,007,968 | 11,454 |
| source | gpt-6.2-sol | 27 | 2,037,337 | 1,935,834 | 29,622 |
| review | gpt-6.1-sol | 36 | 3,307,172 | 3,157,573 | 33,961 |
| compare | gpt-6.2-sol | 40 | 3,469,911 | 3,328,045 | 49,998 |
| local | gpt-6.2-sol | 43 | 4,314,586 | 4,178,915 | 23,499 |
| mcp | gpt-6.1-sol | 22 | 1,621,683 | 1,528,397 | 16,965 |
| recovery | gpt-6.2-sol | 54 | 5,380,623 | 5,223,369 | 43,638 |
| policy | gpt-6.3-astra | 43 | 2,514,371 | 2,424,140 | 14,387 |
| desktop | gpt-6.2-sol | 52 | 5,289,478 | 5,125,961 | 38,409 |
| readonly | gpt-6.1-sol | 15 | 978,180 | 888,465 | 11,501 |
| daemon | gpt-6.2-sol | 43 | 4,821,906 | 4,610,074 | 46,082 |
| attempts | gpt-6.2-sol | 47 | 4,067,891 | 3,938,011 | 33,392 |
| notebook | gpt-6.2-sol | 30 | 1,786,122 | 1,709,751 | 18,489 |
| disposition | gpt-6.1-sol | 21 | 1,562,791 | 1,457,684 | 20,940 |
| scale | gpt-6.2-sol | 22 | 1,706,398 | 1,604,769 | 13,701 |
| devtools | gpt-6.1-sol | 18 | 1,243,745 | 1,172,193 | 9,989 |
| languages | gpt-6.1-sol | 24 | 1,648,940 | 1,569,513 | 14,292 |
| reach | gpt-6.1-sol | 15 | 991,702 | 903,469 | 8,822 |
| refresh | gpt-6.2-sol | 38 | 3,509,907 | 3,377,009 | 32,689 |
| client | gpt-6.2-sol | 42 | 4,098,507 | 3,960,358 | 32,445 |
| publisher1 | gpt-6-luna | 7 | 239,978 | 201,282 | 1,459 |
| publisher | gpt-6.2-sol | 24 | 1,575,722 | 1,491,176 | 19,860 |
| native | gpt-6.2-sol | 38 | 3,416,418 | 3,285,004 | 34,734 |
| peers | gpt-6.1-sol | 34 | 2,639,537 | 2,543,718 | 18,994 |
| wire | gpt-6.2-sol | 68 | 8,485,409 | 8,272,882 | 47,984 |
| copies | gpt-6.2-sol | 52 | 4,770,051 | 4,636,281 | 26,365 |
| context | gpt-6.1-sol | 24 | 1,754,767 | 1,648,846 | 14,404 |
| safety | gpt-6.2-sol | 37 | 3,457,098 | 3,324,036 | 25,056 |
| writes | gpt-6.2-sol | 43 | 4,709,265 | 4,539,433 | 32,701 |
| edit | gpt-6.2-sol | 27 | 2,236,731 | 2,126,401 | 28,771 |
| worth | gpt-6.1-sol | 16 | 1,062,614 | 995,253 | 10,060 |
| inquire | gpt-6.1-sol | 6 | 261,283 | 218,405 | 2,825 |
| pr | gpt-6.1-sol | 5 | 192,375 | 157,769 | 2,767 |
| decision | gpt-6.2-sol | 4 | 99,294 | 82,901 | 721 |
