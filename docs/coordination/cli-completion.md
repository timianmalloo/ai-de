---
id: coordination-cli-completion
title: "Rust CLI++ completion and acceptance ledger"
type: plan
status: in-review
owner: "@timianmalloo"
tags: [rust, coordination, workbench]
links:
  - { to: spec-rust-workbench-execution-goal, rel: implements }
  - { to: coordination-rust-cli-entries, rel: relates-to }
review-by: "2027-01-11"
summary: >-
  Complete the product workflows on Windows and isolate qualification claims that need an external authority.
---

## Layer state

| check | result | meaning |
|---|---|---|
| coord doctor | 12 patterns and effective drivers, no lease overlap, 855 historical untyped requests | Installed once in primary. Each linked tree inherits drivers and runs doctor. Regenerated two outstanding views. |
| pack-doctor | zero failures, doorbells not recorded | Codex worktree, edits and receipts observed only. No automatic isolation claim. |
| Leadership | waves-lead epoch 11, waves-owner Astra 6.3 xhigh, coordinator Sol 6.2 high | Owner rules on changes through docs/notes/rulings.md. Production transfer and signing require real authority. |
| Starting point | 212072b9, one checkout, previous CLI and hosted receipts | [Execution goal](../../docs/specs/rust-workbench-execution-goal.md) refines both Rust parity and workbench loops. |

## Artifact classes

| path / pattern | class | mechanism | coordination needed |
|---|---|---|---|
| docs/docs-index.js, docs/audit/audit-data.js | derived | rebuild | none |
| docs/audit/*.jsonl, .agents/log/*.jsonl, .agents/decisions/*.jsonl | register | append only | none |
| Rust modules, manifest, lockfile, tests, packaging and plan | authored | explicit ownership | one writer per file |

## Tracks

| track | owns (authored) | depends on | tier | fan-out cap | budget | exit evidence | harness |
|---|---|---|---|---|---|---|---|
| source W2/F4 | source_inspector.rs, tests/source_inspector.rs | contracts | T2 | 0 | 55 calls / 45k output / 35 min | C# and Rust scoped relationships, same-ID graph and exact source drill, changed content and omissions | GPT-6 Luna medium |
| review W2/W4 F5 | review_artifacts.rs, tests/review_artifacts.rs | contracts | T2 | 0 | 55 calls / 50k output / 35 min | Actual TRX and coverage, eval and proof evidence, refusal on wrong scope, incompatible cohorts and stale updates | GPT-6.1 Sol medium |
| compare W3/F2-F3 | comparison.rs, tests/comparison.rs | contracts | T2 | 0 | 60 calls / 55k output / 40 min | Per-route grants and denial, immutable byte snapshot, receiver evidence and isolated Stop | GPT-6.2 Sol high |
| desktop W1/W4 F1 F7 | src/main.rs, src/product_startup.rs, src/native_host/, tests/product_startup.rs and tests/native_host.rs | CLI integration | T2 | 0 | 70 calls / 65k output / 50 min | Real trusted native launch, offline tools, focus, bounded failure and restore | GPT-6.2 Sol high |
| mcp W3/F8 | src/bin/aide-mcp/, tests/mcp_stdio.rs | legacy discovery contract | T2 | 0 | 60 calls / 55k output / 45 min | Standalone discovery and supported calls with identity, stale and denied cases | GPT-6.1 Sol medium |
| recovery W5/F8-F9 | src/bin/aide-recover/, tests/recovery.rs | copied legacy contract | T2 | 0 | 65 calls / 60k output / 45 min | Copy-based recovery, import/export, interruption and writer fencing, old and new records retained | GPT-6.2 Sol high |

### Contracts

All paths below are relative to rust/crates/aide-desktop. The first three files are modules under src/bin/aide-cli/. The integrator owns the CLI main.rs, help, cross-feature tests, Cargo files, packaging, docs and common dispatch. Each worker may put helper modules under its own module name. No dependency changes by workers.

- source_inspector::Inspector::new(root: &Path) -> Self, handle(&mut self, args: &str, out: &mut dyn Write) -> io::Result<()>. Receives the text after understand for inspect [PATH], edges SNAPSHOT [PATH], graph SNAPSHOT [PATH], source SNAPSHOT EDGE, and help. Keep prior text search. Stable snapshot text or numeric IDs, latest alias.
- review_artifacts::Review::open(workspace: &Path, evidence_root: &Path) -> io::Result<Self>, handle(&mut self, args: &str, out: &mut dyn Write) -> io::Result<()>. Opt in with --evidence DIR. Receives text following review evidence. Include help and BASELINE tests/coverage/evals/proofs [ID]. Preserve plain review.
- comparison::Comparison::new(root: &Path) -> Self, handle(&mut self, args: &str, out: &mut dyn Write) -> io::Result<()>. Receives text after compare. Route bindings explicitly supplied in-session. Provide help, draft, context, preview, grant, run, revoke, status and stop. Native executable and model claims need separate observations.

All three subcommands report errors without ending the session, and support help. No dispatch from preview. No credential capture or inferred billing identity. Workers write module tests and optional dedicated process tests, with temporary copies outside the repo for compilation until wiring. Do not import a second version of the dispatcher into the tree.

## Serial spine

| item | why it cannot be parallel | who owns it |
|---|---|---|
| W0 gate ledger, dependency pinning and module interfaces | Consumers depend on common semantics | Integration |
| CLI routing and real terminal input | One input owner for shell commands and drafts | Integration |
| Windows build, deployment checks, legacy readback and signing | Same artifact and writer identities required | Integration and qualified publisher |

## Seams

| from -> to | the request | resolved by |
|---|---|---|
| Snapshot to inspector | One retained scope per capture. One typed link per source range and relationship. | Immutable source ID and scope census |
| Evidence to Review | One attempt, coverage scope, eval sample or proof observation per producer fact. Rates never add. | Existing assurance projections |
| Draft to route | One grant per exact preview and route. Each effect belongs to one recipient. | Local process evidence |
| Host to CLI | Native input stays with its child. Tool focus and selection are independent of permissions. | Integration journey |
| Legacy to candidate | Read copies only. No implicit transfer or retry. | Explicit recovery proof |

## Struck tracks

| track | why it was not worth its multiplier |
|---|---|
| Per-language or per-metric writers | Shared projection and scope invariants require one owner |
| Separate CI repair campaign | Does not deliver a missing user journey |

## Order of operations

| # | action | cost | why now |
|---|---|---|---|
| 1 | Pin epoch 11 and API contracts | one review | Remove decision edges |
| 2 | Implement source, evidence and comparison in isolated trees | up to three workers | Disjoint modules and real process fixtures |
| 3 | Integrate the console and then stage desktop, MCP and recovery | up to three workers | Establish the real consumer first |
| 4 | Challenge each F1–F9 path and reassign outstanding implementation | measured per gap | Only evidence closes a criterion |
| 5 | Join via conductor, retest integrated binaries and publish development code | one complete recount per join | Separate local results from G0–G3 acceptance |

A 15× planning estimate for orchestration favors large coherent tracks. Each named track has a deadline relative to dispatch, context ceiling 400k and zero nested fan-out. Retry a transient failure once. At budget, return current evidence to the Owner for a revised estimate. Reassign unresolved implementation until accepted or a precise external condition prevents progress. Keep unverified effects unknown. No new global scan guards are part of this plan.

## Execution results

See the [developer guide and receipts](../../docs/proof/cli-delivery.md) for the actual tested build. The original source worker returned incomplete tests and was replaced by Sol 6.2. The publisher task also required reassignment. Their costs are retained. Scope correction addressed build artifacts crowding out real code. Privacy checks now cover stored results and ancestors. No unverified approval was treated as authority.

The table uses measured session deltas from 01:07 UTC through 03:06:38 UTC on 2026-12-16. Counts include cached input on every call. The primary session spans the full program, including shell and protocol validation. Later reporting and final checks are excluded. These counters do not estimate dollars. The Owner was Astra 6.3 xhigh. The available coordinator was Sol 6.2 high.

| Task | Model | Tool calls | Tokens | Cached input | Output |
|---|---|---:|---:|---:|---:|
| Integration, tests and packaging | gpt-6.3-astra | 540 | 279930331 | 279394614 | 160858 |
| Owner review | gpt-6.3-astra | 77 | 19056799 | 18642607 | 29207 |
| Coordination | gpt-6.2-sol | 21 | 2230891 | 2008441 | 15171 |
| Source first pass | gpt-6-luna | 34 | 2096378 | 2007968 | 11454 |
| Source binding replacement | gpt-6.2-sol | 27 | 2037337 | 1935834 | 29622 |
| Four evidence readers | gpt-6.1-sol | 36 | 3307172 | 3157573 | 33961 |
| Governed route comparison | gpt-6.2-sol | 40 | 3469911 | 3328045 | 49998 |
| Local inference adapter | gpt-6.2-sol | 43 | 4314586 | 4178915 | 23499 |
| MCP service | gpt-6.1-sol | 22 | 1621683 | 1528397 | 16965 |
| Recovery | gpt-6.2-sol | 54 | 5380623 | 5223369 | 43638 |
| Disclosure and allocation controls | gpt-6.3-astra | 43 | 2514371 | 2424140 | 14387 |
| Desktop | gpt-6.2-sol | 52 | 5289478 | 5125961 | 38409 |
| MCP read-only correction | gpt-6.1-sol | 15 | 978180 | 888465 | 11501 |
| Copy daemon | gpt-6.2-sol | 43 | 4821906 | 4610074 | 46082 |
| Durable comparison | gpt-6.2-sol | 47 | 4067891 | 3938011 | 33392 |
| Notebook | gpt-6.2-sol | 30 | 1786122 | 1709751 | 18489 |
| Disposition | gpt-6.1-sol | 21 | 1562791 | 1457684 | 20940 |
| Source scale | gpt-6.2-sol | 22 | 1706398 | 1604769 | 13701 |
| Trusted tools | gpt-6.1-sol | 18 | 1243745 | 1172193 | 9989 |
| Additional languages | gpt-6.1-sol | 24 | 1648940 | 1569513 | 14292 |
| Rust opt-in | gpt-6.1-sol | 15 | 991702 | 903469 | 8822 |
| Live observation | gpt-6.2-sol | 38 | 3509907 | 3377009 | 32689 |
| Service clients | gpt-6.2-sol | 42 | 4098507 | 3960358 | 32445 |
| Publisher first pass | gpt-6-luna | 7 | 239978 | 201282 | 1459 |
| Package verifier | gpt-6.2-sol | 24 | 1575722 | 1491176 | 19860 |
| Rust helper and side console | gpt-6.2-sol | 38 | 3416418 | 3285004 | 34734 |
| Total | All sessions | — | 362897767 | 359124622 | 765564 |

The local adapter used 43 calls against an initial 40 to check the installed server and reject remote aliases. The first source and publisher assignments returned without committed delivery. The replacement sessions owned the original paths exclusively. All code was brought to the named checkout.

| Completed | Remaining | Best next action |
|---|---|---|
| Local release, real terminal, live workspace tools, authority checks and portable rollback | External release and authority decisions and unresolved parity obligations | Keep testing against the exact signed candidate when it exists |
