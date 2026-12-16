---
id: proof-cli-retention-w5
title: W5 local export retention receipts
type: proof
status: in-review
owner: "@timianmalloo"
tags: [rust, retention, privacy, w5]
links:
  - { to: spec-workbench-loops-ux, rel: implements }
review-by: 2027-01-15
summary: Temporary-dispatcher process evidence for entry export, detached historical inspection and session-authorized copy deletion. Integration and independent acceptance remain open.
---

# Contract and scope

Goal: W5 AC-L01 local retention controls. Done when the new module and disposable
process tests demonstrate explicit export/inspect/clear and immutable-history
preservation, with receipts and an authorized-path commit. No live data, spawns,
release, push, journal deletion or arbitrary-file deletion. Tier T2 (corrected from
initial T1 because privacy/deletion applies). Fan-out zero. Assigned worktree:
`C:/Projects/ai-de-waves-retention`; session `waves-retention`.

API: `Retention::new() -> Self`; `handle(&mut self,
entries: Option<&EntryStore>, args: &str, out: &mut dyn Write) -> io::Result<()>`.
Pass text after `retention`. Errors return to the existing tool renderer without
ending the session. The current dispatcher is intentionally restored before commit.

Integrator wiring used for the actual tests:

```rust
mod retention;
// alongside Notebook initialization:
let mut retention = retention::Retention::new();
// in the existing verb match:
"retention" => render_tool("Retention", |out| retention.handle(entries.as_ref(), rest, out)),
```

Add `retention help` to main help at integration. No claims or edits in primary.
Primary handles audit, graph, registers, integration and independent review.

# Domain and surface contract

The bounded context is local knowledge portability. One snapshot is exactly one
immutable entry, referenced by entry ID and recorded workspace. Purpose, text,
obligation and origin retain their original meaning. Exports are historical copies,
never a second current store. No measures or aggregation introduced. Existing
EntryStore owns durable history. Clear authority is an in-memory capability held
by the exact open file handle, not a field an imported document can mint.

Surfaces: EntryStore/all/get/workspace (read only) → Snapshot v1 → Retention
command → JSON copy or terminal policy/inspection → detached reader and copy clear.
No wire/client/store schema changes. The JSON reader rejects unknown fields,
unsupported formats, malformed purposes and decoded sensitive text. It discloses
that copy provenance is not authenticated and currentness is not validated.

Exports include selected entry text, obligation, origin and workspace identity;
notebook revisions, inquiry facts and attempts are expressly excluded. Existing
save/restart remains with EntryStore and notebook; this module does not claim a
complete recovery archive. The policy retains history without automatic expiry,
distinguishes provider retention as unknown, and names the affected export path.
Preview is inert; `confirm` explicitly authorizes an effect. No overwrite.

Windows holds ancestor directory handles during path operations and an exclusive
write/delete-sharing export handle through the session. Clear compares bytes and
uses `SetFileInformationByHandle(FileDispositionInfo)` on that same object. It
never removes a user-selected path. After restart only detached inspection is
available: clear authority is intentionally lost. Non-Windows clear fails closed.
Limits: 1 MiB snapshot, 16 KiB arguments and 32 held copies. Missing original
workspace remains historical, not an empty current repository. Surviving private
ancestors and store.lock/.private/.aide-private/.stale/.aide-stale markers block.

# Execution graph and measured receipts

Serial graph: inspect contracts/claim → red process tests → implementation →
boundary tests/mutation → real temporary composition proof → restore main →
authorized commit/release. Cap: 60 calls/45 minutes, zero spawns. No cyclic
refinement planned; failed checks require correction or explicit handoff. All
verification nodes are deterministic Cargo/fixture mechanics. No speed estimate.

Observed commands used real local Cargo and the existing lockfile, without
network access or live stores:

| Receipt | Actual result | Confidence / oracle |
|---|---|---|
| Background `coord-core.py doctor` | Exit 1: registry 12 patterns, effective merge drivers, no lease overlap; two derived artifacts OWED; 861 old untyped requests | Verified output; primary regeneration remains owed |
| Initial `cargo test --manifest-path rust/Cargo.toml --locked --offline -p aide-desktop --test retention` | 0 passed / 3 failed, Unknown command | Verified red, actual missing dispatcher |
| Same command after temporary wiring/implementation | 3 passed | Verified green, export preview creates no file, detached inspect recovers question after workspace rename, explicit clear removes copy and entry reopens |
| Empty-command test alone | 0 passed / 1 failed with RETENTION_ARGUMENTS; fixed to help/policy | Verified red → green |
| Boundary test | Overwrite leaves user bytes unchanged; traversal, oversized file, escaped secret and private ancestor refused | Verified assertions |
| Mutation: remove only decoded text policy call | Test survived because shared privacy checker already decodes JSON secrets | Verified overlapping control, not a mutation-score claim |
| Mutation: remove raw and decoded content validation | Boundary test failed: missing RETENTION_SENSITIVE | Verified red; mutation restored |
| Combined regression mistakenly requested `--test entries` | Exit 1, nonexistent target; no tests ran | Recorded invocation defect, not a green gate |
| Corrected `cargo test --manifest-path rust/Cargo.toml --locked --offline -p aide-desktop --test retention --test notebook --test cli_journey` | 16 passed: 5 retention, 2 notebook, 9 journey | Verified actual output, all disposable stores |
| Final retention run after disclosure copy update | 5 passed / 0 failed | Verified final module, temporary dispatcher still present for this run |

Telemetry observed in real red output: `event=retention.command elapsed_us=16
outcome=refused_or_failed`, plus existing renderer `event=tool name="Retention"
elapsed_us=2548 bytes=0 handler_returned_ok=false`. Default timing/outcome emission
contains no input text/path. Renderer measures emitted bytes. Trace correlation,
spend and tokens are not recorded by this local feature; no provider call exists.

# Disconfirmation, defects and gaps

Security lens: imported bytes never confer deletion authority; session handles
prevent swapped-path deletion on Windows. Test lens: asserts physical files,
reopened history and terminal output through the real binary, not mock dispatch.
Simplifier: reused stdlib, existing parser/privacy/scope helpers and installed
serde; no dependency changes. These are author checks, not independent veto clearance.

Class → sweep → derive → prevent: parser empty-input contract was incorrectly
treated as accepting empty argv. Checked parser end behavior; added a red-first
empty retention process test; empty input now displays help/policy. An unfamiliar
Win32 binding used integer DeleteFile; Cargo rejected it, corrected to observed
boolean type. The regression command guessed a test target; Cargo rejected it,
then the observed target list supplied cli_journey. Primary should capture these
contract-checking/invocation classes in the register; this worker must not edit it.

Remaining: primary composition/help integration and rerun, independent security
and Test Architect review, full W5 acceptance (including draft/attempt recovery),
crash/power-loss and disk-failure injection, adversarial filesystem race tests,
native UIA/accessibility qualification and full telemetry standard. A failed
write/sync returns failure without a success acknowledgment; partial copy cleanup
is not automated and not fault-injection qualified. Cross-platform deletion is
unsupported, disclosed and fails closed. No release/readiness claim.

No AIDE_SESSION or AIDE_CONTRACT_LOG environment variables were present when
checked, so no episode-close contract line could be emitted. Evidence is named
here and in the handoff; primary must supply its available capture/audit seam.
No register or derived files changed by this worker. Markdown's sibling HTML
is rendered by the pack renderer; graph updates remain primary-owned.
