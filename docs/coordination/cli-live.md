---
id: coordination-cli-live
title: "Native tools and live workspace observation"
type: plan
status: in-review
owner: "@timianmalloo"
tags: [rust, coordination, workbench]
links:
  - { to: coordination-cli-activity, rel: relates-to }
  - { to: spec-rust-workbench-execution-goal, rel: implements }
review-by: "2027-01-11"
summary: >-
  Retain a working native shell while making workspace changes, real board queries and copy-backed notebook reads available.
---

## Layer state

| check | result | meaning |
|---|---|---|
| Inherited tools | Effective drivers installed in primary, 12 patterns | Read back in each linked tree. Codex file access and receipts observed only. Doorbells not recorded. |
| Leadership | epoch 11, waves-lead | Refer decisions to waves-owner in docs/notes/rulings.md |
| Base | 2398f341 | Prior integrated trial passed 280 tests. Rust toolchain discovery preceded opt-in. |

## Artifact classes

| path / pattern | class | mechanism | coordination needed |
|---|---|---|---|
| audit and agent JSONL | register | append only | none |
| audit viewer and graph index | derived | rebuild | none |
| modules, tests, plan, dependency files | authored | disjoint assignments and primary integration | one writer |

## Tracks

| track | owns (authored) | depends on | tier | fan-out cap | budget | exit evidence | harness |
|---|---|---|---|---|---|---|---|
| reachability W1 | native_host and tests/native_host.rs | six-binary tree | T2 | 0 | 42 calls / 36k output / 30 min | Git and dotnet from a clean native shell, no Rust discovery before opt-in, explicit Cargo success and isolated Tools | GPT-6.1 Sol medium |
| refresh W2 W3 | monitor.rs, source_inspector.rs, tests/workspace_monitor.rs and tests/source_inspector.rs | pinned scope and notify | T2 | 0 | 60 calls / 55k output / 40 min | Real edit, rename and delete without manual polling of files, invalidation, coalescing, overflow and retained authorized source | GPT-6.2 Sol high |
| clients W3 W4 | clients.rs, tests/tool_clients.rs | actual MCP and daemon | T2 | 0 | 55 calls / 45k output / 35 min | Read-only discovery, identity, board, notebook and receipt queries, denied mutations and stale identity checks | GPT-6.2 Sol high |

## Serial spine

| item | why it cannot be parallel | who owns it |
|---|---|---|
| Pin contracts | All input flows converge at the same dispatcher | Primary |
| Evidence and recheck | Only a shared build proves shell and application isolation | Primary after review |

## Seams

| from -> to | the request | resolved by |
|---|---|---|
| Monitor -> workbench | Stale is explicit and cannot dispatch anything | Admitted event metadata |
| Client -> service | Read-only, one connection per scoped request | Launcher and authenticated pipe controls |

All new CLI modules live in rust/crates/aide-desktop/src/bin/aide-cli. Tests under rust/crates/aide-desktop/tests. Primary owns the dispatcher, Cargo inputs, packaging, documentation and integration tests. No additional dependencies.
- monitor::Monitor::start(root: &Path) -> io::Result<Self>. poll(&mut self) -> Option<Notice>. Notice has affected(&self, scope: &Path) -> bool for workspace-relative paths, summary(&self) -> String with no sensitive payload, stale(&self) -> bool. Use notify 8.2.2 with bounded nonblocking handoff. No background printing, focus changes, writes or sends. Primary drains notices at command boundaries. Inspector::invalidate(&mut self, notice: &crate::monitor::Notice) marks affected captures and labels them stale. Reinspect latest on next live view where appropriate or expose explicit understand refresh; retain previous IDs for historical readback and guard all reads. Maintain existing tests that import the inspector by path.
- clients::Clients::new(root: &Path) -> Self. handle(&mut self, verb: &str, args: &str, out: &mut dyn Write) -> io::Result<()> receives mcp or daemon and the remaining command. Use mcp tools, mcp attach DIR SESSION GENERATION, mcp whoami, mcp board, daemon attach ENDPOINT SERVER_PID WORKSPACE, daemon status, daemon notebook NOTEBOOK latest|REVISION, daemon receipt COMMAND_ID, and help or detach per service. Use real sibling binaries via safe paths. No capability escalation through pasted commands.
- Reachability modifies only existing native host files and tests. Preserve native-first startup, user opt-in and explicit tooling. No profile writes.

## Struck tracks

| track | why it was not worth its multiplier |
|---|---|
| One launcher per tool | Both clients have the same containment responsibilities. Keep them together. |

## Order of operations

| # | action | cost | why now |
|---|---|---|---|
| 1 | Retain leadership and freeze scope | One review | Prevent interface drift |
| 2 | Independent profile, change and service fixtures | Three workers | Separate real processes |
| 3 | Join and verify end to end | One recount | Consumer consistency |

Each worker has the row deadline from assignment. Allow one transient retry and a 400k context ceiling. Hand back an unresolved issue to the Owner. The 15× orchestration prior favors one worker per independent process family. Keep production transfer and publisher approval separate.

## Verified outcome

Leadership was reclaimed under epoch 13 for the combined join. The live reader, service clients, native Rust helper and offline package checks were integrated. The Windows shell supports an explicitly opened independent side console and retains the default inline route. Unavailable subscriptions report their true status. A marker added after startup suppresses content and client disclosure. The [current proof](../../docs/proof/cli-delivery.md) and [track costs](../../docs/coordination/cli-completion.md) retain the observations.
