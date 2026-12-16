---
id: proof-waves-mcp-local
title: Standalone isolated Rust MCP evidence
type: proof
status: in-review
owner: waves-mcp
tags: [rust, mcp, windows]
links:
  - { to: spec-rust-workbench-execution-goal, rel: implements }
review-by: 2027-01-15
summary: Windows subprocess evidence for read-only SQLite sessions without receipts or sidecars, isolated writer replay and refusals. No legacy store or release qualification.
---

# Contract and evidence

## Read-only follow-up (waves-mcp-read)

Goal: without `--allow-write`, open SQLite read-only, leave database bytes and
directory inventory unchanged, and never consume or replay writer request IDs.
Done when those invariants and the existing writer replay semantics pass through
the real subprocess entry point and the assigned paths are committed. Tier T2,
zero spawns; budget 30 calls / 24k output / 20 minutes. No legacy live data,
release, push, dependency, register or derived-index changes. Primary owns shared
audit, graph, defect-register and integration work.

Surface list: SQLite open flags and transaction → authority check → tool dispatch
and response bounds → NDJSON stdout → subprocess assertions and direct SQLite
counts. No persisted schema, client type or graphical UI changes. The store
aggregate and append-only event grain below are unchanged. Reader responses are
transient projections; writer receipts remain durable facts.

Decision: reuse rusqlite read-only flags and deferred transactions, bypass the
receipt ledger entirely for readers, and preserve the existing immediate writer
transaction/savepoint path. A query-only pragma on a writable connection does not
establish the required connection mode. `immutable=1` is unsuitable because it
could ignore a concurrent writer's WAL. Read-only sessions reject non-rollback
journal headers before SQLite open, avoiding WAL sidecar creation for that case.
Initialized local stores use rollback journals. A trusted operator must not switch
journal mode or replace the file during a reader's open; adversarial local file
replacement and journal-mode races remain unqualified.

Execution graph: inspect → red subprocess oracle → implement → offline gates →
commit/handoff. All edges consume prior results. Five serial nodes before and
after optimization, width one, no fan-out. Modeled work equals span (Inferred);
no speedup or token estimate is asserted. Tests terminate over finite case lists.
Testing triggers: persistence (D4), exposed tool contract (D5-provider), existing
event payload preservation (D6), MCP deterministic checks (A2), plus D0. Real
SQLite and actual subprocesses are used, with no substitutes or model calls.

Commands actually executed from `C:/Projects/ai-de-waves-mcp`:

```powershell
python docs/ai-forward-pack/scripts/coord-core.py doctor
cargo test --manifest-path rust/Cargo.toml --locked --offline -p aide-desktop --test mcp_stdio readonly_reads_failures_and_denials_leave_no_receipts_across_restart -- --exact
cargo test --manifest-path rust/Cargo.toml --locked --offline -p aide-desktop --bin aide-mcp reader_connection_enforces_sqlite_readonly
cargo test --manifest-path rust/Cargo.toml --locked --offline -p aide-desktop --test mcp_stdio readonly_store_failures_preserve_bytes_and_writer_refusals_replay -- --exact
cargo test --manifest-path rust/Cargo.toml --locked --offline -p aide-desktop --bin aide-mcp --test mcp_stdio
```

Doctor ran in a background tool session without an async flag and completed with
exit 0: 12 registry patterns, effective inherited drivers, no lease overlaps,
855 historical untyped request warnings. This is not live harness qualification.
Both authored path claims were granted before editing. No AIDE capture environment
variables were present; no episode capture receipt can be claimed.

| Current oracle | Observed red | Observed green / limits |
|---|---|---|
| Original DB bytes and complete directory filename/byte inventory after each read, validation failure, malformed frame, stale identity and denied mutation; each repeated in a fresh process | Original implementation changed bytes on whoami (exit 1) | Pass; no persistent receipts, events or sidecars added by those reader calls |
| Reads under a reserved writer lock; reader IDs later accepted by writers; reader calls never replay accepted mutations | Covered by the regression that failed above; branches not separately mutated | Pass; writer events and receipts each exactly 9; fresh reader board total agrees |
| SQLite connection read-only and direct INSERT returns ReadOnly | Replacing reader flags with READ_WRITE failed is_readonly assertion (exit 1) | Pass with READ_ONLY restored |
| Failed stored-event projection, unsupported version and WAL refusal unchanged across restart | Bypassing WAL guard failed process-refusal assertion (exit 1) | Pass; other failure branches not individually mutated |
| Writer orphan refusal survives missing-parent repair, changed-ID refusal, no duplicate event | Added against existing writer behavior, no red claimed | Pass; 2 receipts and 1 event before deliberate corrupt fixture insertion |

Final offline suite: **1 connection test + 7 subprocess tests passed, 0 failed**.
The subprocess suite includes the existing legacy discovery checker. Exact test
execution duration varies and is not a product latency benchmark. No masked gate
failure: the initial compile failure and each intentional red returned exit 1.

Class → sweep → derive → prevent: read paths with hidden persistence → inspect
connection flags, transactions, receipt lookup/insertion and all five tools →
separate read-only storage and transient responses → byte/inventory subprocess
regression plus direct read-only connection test. Writer-ID poisoning → sweep
accepted and denied reader paths and old writer responses → readers bypass the
ledger → reuse each reader ID for a writer mutation and deny reader replay of it.
WAL sidecar creation → inspect journal lifecycle → refuse WAL before SQLite open →
restarted WAL refusal/inventory test. Test type ambiguity was caught at compile
time and fixed with an explicit inventory type. An ambiguous mutation-restoration
hunk was caught by immediate source inspection before execution and corrected with
branch context; the final connection and writer gates exercise both branches.

Remaining: independent owner review, primary integration/audit/graph/register
updates and evidence placement under `docs/proof/` for capture scoring. The source
proof remains here under the authorized scope and its HTML companion is refreshed.
No live-store, release, disk-full, power-loss or non-Windows result is claimed.

## Original implementation evidence and updated operating contract

Assigned contract: mcp W3/F8, T2, fan-out zero. No nested agents, dependency changes,
legacy data access, network calls, credentials, or authority transfer. Authored surfaces:
`src/bin/aide-mcp/{main,store,strict_json,tools}.rs` and `tests/mcp_stdio.rs`, under
`rust/crates/aide-desktop`. No common dispatcher or manifest changes are needed to build
the standalone Cargo auto-discovered binary. Owner integration remains separate.

The inspected F8 requires visible refusal without corruption, widened access or repeated
effects. The inspected legacy sources are `src/AiDe.Mcp/*.cs`; the discovery oracle is
`tests/fixtures/rust-port/legacy/mcp-discovery/check_stdout.py`.

## Model and trust boundary

One isolated directory contains exactly one session authority, generation 1. The launcher
opts in by creating a new directory with `--init-local`, then explicitly supplies matching
session, generation and optional write permission. It must protect that directory through
OS permissions. This does not authenticate an adversary who already controls that local
directory or launcher. Environment variables and JSON client identity confer no authority.
Requests cannot select directories, repositories, identities, generations or permissions.
An evidence path is retained as text and is never opened.

The writer aggregate invariant is that an effect and its exact JSON-RPC response commit together.
One requests row is one writer-mode tool request ID, normalized request digest and response.
One events row is one immutable board or episode event; seq establishes order. Measures
are derived counts, not stored totals. The authority row is an immutable local binding.
`BEGIN IMMEDIATE`, savepoints, SQLite FULL synchronization and the request primary key
serialize concurrent writer processes. A failed writer-mode tool rolls its effects back before its refusal
is cached. Readers use deferred transactions on a read-only connection, without receipts.
Unsupported store versions refuse; no migrations or legacy imports are provided.
Repeated open records an explicit Superseded close and a new open in the same transaction.
Whoami projects the latest episode event; board reads project bounded ascending pages.

Bounds: input 65,536 bytes including delimiter; text 4,096 bytes; board limit clamped
1..200, default 50; evidence 32 relative pointers of 512 bytes each; response 2 MiB;
10,000 request records and at most 10,000 event records. Capacity refuses instead of
evicting replay history. In writer mode, use new request IDs for fresh reads. Restarting
in writer mode with the same tool request ID returns its prior exact response.
Reusing it for changed input refuses. Read-only mode always projects current data;
it neither consults nor reserves writer IDs and denies every mutation.
Discovery is stateless. Malformed framing returns a JSON-RPC error; valid notifications
are silent. Tool refusals use MCP text results, matching the legacy refusal channel.
All local board text is conservatively injection-flagged and retained as untrusted data.

## Execution graph and measured result

Five serial nodes: inspect contracts → observe red subprocess tests → implement → run
offline locked Windows tests and legacy checker → commit assigned files. All edges are
data dependencies. Width is one; no fan-out or retry loop. Same five gates before and
after planning; no gate removed. For this serial graph T1 equals T-infinity; elapsed
critical-path duration was not recorded. The requested budget is 60 tool calls / 55k
output / 45 minutes. No time or cost improvement is claimed. Existing dependencies
and standard I/O were sufficient; no dependency or dispatcher boundary was added.

Observed on Windows with rustc 1.98.1 and cargo 1.98.1. The existing committed
`rust/Cargo.lock` was used, unchanged. Final command:

```powershell
cargo test --offline --locked --manifest-path rust/Cargo.toml -p aide-desktop --test mcp_stdio
```

Original implementation result: five passed, zero failed. Original observed test execution: 0.18 seconds (not an
end-to-end latency benchmark). Each process test uses new disposable temporary
directories. The Python checker ran from a test against captured real stdout.

| Claim | Test/oracle | Red observed | Confidence and limits |
|---|---|---|---|
| Ordered five-tool discovery, MCP 2024-11-05; no notification response | discovery_and_denied; supplied checker subprocess | Empty executable returned zero lines instead of two | Observed Windows test; release packaging untested |
| Five supported tools and schema-shaped arguments; isolation and durable same-ID replay | isolated_persistence_replay_and_refusals | Empty executable did not accept post | Observed Windows subprocess assertions |
| Stale, wrong-session, write-denied, orphan and identity-injection refusal | isolated_persistence_replay_and_refusals; concurrent_replay_isolation_bounds_and_crash_after_reply | Initial empty executable failed suite; each negative branch was not individually mutated | Observed assertions, not independent security certification |
| Concurrent identical writes produce one event, exact replies; acknowledged reply survives process kill | concurrent_replay_isolation_bounds_and_crash_after_reply | Added after implementation; not individually red | Four actual processes; kill occurs after reply, not power-loss qualification |
| Duplicate fields are refused recursively | duplicate_fields_refuse_and_supersession_is_durable | Observed failure: duplicate method accepted | Observed red then green |
| Supersession is an explicit retained fact | duplicate_fields_refuse_and_supersession_is_durable; direct SQLite count | Observed failure: zero superseded records instead of one | Observed red then green |
| Latest episode is readable through whoami | duplicate_fields_refuse_and_supersession_is_durable | Observed failure: episode null instead of open | Observed red then green |
| Oversized frame refuses and next request works; evidence escape refuses | concurrent_replay_isolation_bounds_and_crash_after_reply | Added after implementation, not individually red | Observed assertions; capacity and disk-full injection untested |
| Legacy discovery checker accepts and explicit help is reachable | legacy_checker_accepts_real_capture_and_help_is_explicit | Added after implementation | Observed Python checker and help subprocess |

Default stderr telemetry emits request duration, actual consumed input bytes, output
bytes, oversized flag and zero network calls, without content or identity. Distributed
trace correlation and per-refusal structured codes are not implemented. Generic store
failure returns a retry-same-ID refusal; disk-full, power loss, malicious local DB files,
hardlinks and directory replacement races have not been qualified.

## Defects and prevention

Class → sweep → derive → prevent: ambiguous duplicate keys → inspect request and nested
argument parsing → deserialize recursively with duplicate-member rejection → subprocess
regression. Missing durable lifecycle facts → inspect open/close/read paths → record
Superseded before the replacement open → direct-store count plus subprocess projection
regression. Declared-but-unread episode data → inspect all five tools → project latest
episode from whoami → subprocess goal/kind assertion. Register updates belong to the
integrator per the assignment; no shared register was edited.

## Integration commands and remaining gates

Run all commands from the repository root. Select a new disposable directory outside the
workspace; the example directory must not already exist.

```powershell
cargo build --offline --locked --manifest-path rust/Cargo.toml -p aide-desktop --bin aide-mcp
rust/target/debug/aide-mcp.exe --help
rust/target/debug/aide-mcp.exe --init-local C:/Temp/aide-mcp-demo-new --session demo
rust/target/debug/aide-mcp.exe --local C:/Temp/aide-mcp-demo-new --session demo --generation 1 --allow-write
```

The final command takes NDJSON on stdin and returns NDJSON on stdout. Omitting
`--allow-write` opens SQLite read-only, denies domain writes, and stores no receipts.
Read-only mode refuses WAL stores. With no arguments, discovery still works and tool
calls report missing local authority. No AIDE environment values are consumed.

Remaining: owner review (no independent agent permitted), shared audit/defect/derived
updates, common help and packaging integration, installed/release evidence, full legacy
schema/response equivalence, live-store behavior, authority handoff and non-Windows
qualification. This evidence supports only the isolated local F8 subset. No G2/G3 or
full-product acceptance claim is made.
