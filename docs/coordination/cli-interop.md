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
