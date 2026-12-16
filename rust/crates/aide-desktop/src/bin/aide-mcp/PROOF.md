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
summary: Windows subprocess evidence for discovery, five tools, isolated local authority, durable replay and refusals. This is not legacy store or release qualification.
---

# Contract and evidence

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

The aggregate invariant is that an effect and its exact JSON-RPC response commit together.
One requests row is one accepted session request ID, normalized request digest and response.
One events row is one immutable board or episode event; seq establishes order. Measures
are derived counts, not stored totals. The authority row is an immutable local binding.
`BEGIN IMMEDIATE`, savepoints, SQLite FULL synchronization and the request primary key
serialize concurrent processes. A failed tool rolls its effects back before its refusal
is cached. Unsupported store versions refuse; no migrations or legacy imports are provided.
Repeated open records an explicit Superseded close and a new open in the same transaction.
Whoami projects the latest episode event; board reads project bounded ascending pages.

Bounds: input 65,536 bytes including delimiter; text 4,096 bytes; board limit clamped
1..200, default 50; evidence 32 relative pointers of 512 bytes each; response 2 MiB;
10,000 request records and at most 10,000 event records. Capacity refuses instead of
evicting replay history. Use new request IDs for fresh reads. Restarting with the same
tool request ID returns its prior exact response. Reusing it for changed input refuses.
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

Result: five passed, zero failed. Final observed test execution: 0.18 seconds (not an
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
`--allow-write` denies domain writes. With no arguments, discovery still works and tool
calls report missing local authority. No AIDE environment values are consumed.

Remaining: owner review (no independent agent permitted), shared audit/defect/derived
updates, common help and packaging integration, installed/release evidence, full legacy
schema/response equivalence, live-store behavior, authority handoff and non-Windows
qualification. This evidence supports only the isolated local F8 subset. No G2/G3 or
full-product acceptance claim is made.
