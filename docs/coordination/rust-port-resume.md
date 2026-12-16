---
id: coordination-rust-port-resume
title: "Coordination plan - Rust port resumption"
type: plan
status: proposed
owner: "@timianmalloo"
tags: [coordination, worktrees, parallelism, rust-port]
links:
  - { to: spec-rust-workbench-execution-goal, rel: implements }
  - { to: arch-rust-workbench, rel: implements }
  - { to: coordination-rust-workbench-port, rel: depends-on }
review-by: "2027-01-11"
summary: >-
  Resume W0–W5 from retained source, using separately owned prerequisite tracks
  without promoting partial evidence or changing the release gates.
---

The finish line is the existing W0–W5 programme: all required observations on
one exact signed candidate, a normal join and push, and a clean named checkout
matching its tracking and authoritative remote refs. Live cutover, retirement,
dedicated accessibility qualification, and CLI++ refinement remain out of scope.
The functional Windows input, focus, clipboard, Unicode/IME, and offline checks
are not deferred. This plan narrows the first dispatch, not the finish line.

## Layer state

| check | result | meaning |
|---|---|---|
| Branch and retained source | Verified: named `spec/rust-port` at `a1a2ddb0`; tracking and remote at `cf511322`; retained source at `adcc5ae3`, descended from `fc584690` (W0) and `6ef27f53` (assembly). | No retained product commit has landed. Do not treat the isolated branch as a release candidate. |
| Named checkout recovery | Verified: the preservation ref was missing and was recreated by compare-and-swap at `a1a2ddb0`. The existing seal restored 30 paths, the exact Git index, and Git status in scratch. | No stash, reset, bulk stage, or restore over the named tree. Reconcile changes by content and ownership before integration. |
| `coord doctor` | Ordinary doctor subsequently returned 0 in the named and coordination trees: 12 patterns, effective drivers, no overlapping leases, 845 old untyped requests. The session diagnostic previously checked all 4,114 tracked paths in order and compared each of four merge-attribute values to single-path Git. | Owner admitted E1/D2/I3 while ordinary doctor was pending, for read-only receipts only. The diagnostic is not an ordinary pass. Ordinary doctor remains required in a writer's tree. Separate pack-doctor graph failure is below. |
| W0 graph check | Verified red on the retained source: `docs/proof/rust-baseline-g0-census.md:8` uses nested frontmatter unsupported by `docs-graph.py`. The new plan indexed with zero drift after the companion moved to `previews/workbench/`. | The retained citations do not prove graph validity. Keep the pinned blob; the metadata correction is a separate follow-on, with the evidence body unchanged. |
| Leader | Verified absent. | Same-harness S2. No S3 dispatch or claimed epoch. S3 would first require human designation and a fenced join. |
| Seat selection | Copilot CLI 1.0.125 ACP selected `gpt-6.2-astra` and `gpt-6.2-sol`, both `high` and `long_context` (label `1.1M`). | Owner is Astra; Coordinator is Sol. Selection is not a worker receipt or path enforcement. Native dispatch must use the exact settings. |
| Harness boundary | Git worktree isolation is observed; strict path enforcement is unsupported until exercised. No doorbell is relied on. | Worker receipts and scope readback are observation only. No protected or live operation may rely on that boundary. Use MAI Code 2 first for bounded Rust work; all model routes must be GPT or MAI. |

## Artifact classes

| path / pattern | class | mechanism | coordination needed |
|---|---|---|---|
| `docs/coordination/rust-port-resume.md`, `previews/workbench/rust-port-resume.html` | authored | Coordinator owns the Markdown and generates the unregistered companion; no other writer | yes |
| `docs/notes/rulings.md` | authored | numbered decisions only; Owner authors alone, no JSONL merge driver | yes |
| `rust/Cargo.{toml,lock}`, shared contracts, CI, product composition | authored | one serial spine executor; tracks request a seam rather than altering these files | yes |
| `rust/crates/aide-desktop/**`, qualification, daemon/records, source and assurance, execution, MCP/watcher, packaging and their proof paths | authored | existing programme allocations apply; only one worktree may author each exact path after admission | yes |
| `docs/audit/*.jsonl`, `.agents/log/*.jsonl`, `.agents/decisions/*.jsonl` | register | append and union by content; never claim | no |
| Docs Explorer index and registered audit/viewer outputs | derived | regenerate from source at the serial integration; never hand-merge | no |

## Tracks

| track | owns (authored) | depends on | tier | fan-out cap | budget | exit evidence | harness |
|---|---|---|---|---|---|---|---|
| W1/W5 external evidence route | None in the repo; one read-only receipt to the Coordinator | Verified repository/CI provenance, no assumed cloud or signing grants | T1 | 0 | 8 calls / 15 min / 12k tokens | Identify a verified channel and the accountable guest and signer routes separately, or return exact missing fields and checked sources. No contact, settings edit, provisioning, sign, or launch. | Copilot, GPT/MAI; separate tree observed, receipt observed-only, boundary enforcement unsupported |
| W2 exact replay admission | None in the repo; one read-only receipt to the Coordinator | `adcc5ae3`, R167 cutpoint, ADR-0039 and ADR-0046; do not open the held DB or binaries | T2 | 0 | 10 calls / 20 min / 16k tokens | Identify the concrete single-writer commit/replay and historical-read enforcement points, or show which are absent and isolate the smallest effect-free code/test slice that can proceed without runtime or grant qualification. | Copilot, GPT/MAI; separate tree observed, receipt observed-only, boundary enforcement unsupported |
| W3 existing intake mechanism admission | None in the repo; one read-only receipt to the Coordinator | Hold `al-01M9Q9JG7B33GJ9G47SFA6G1CY` in the original coordination plan and the retained R188 offline transport receipt | T2 | 0 | 8 calls / 15 min / 12k tokens | Identify a concrete existing mechanism and owners that can meet every held boundary. Otherwise cite the sources inspected, state `no eligible route found`, and name the first unsupported criterion for each credible alternative or say none was found. No package download, new wrapper, or process launch. | Copilot, GPT/MAI; separate tree observed, receipt observed-only, boundary enforcement unsupported |
| W1 issuer source review | None in the repo; one read-only receipt to the Coordinator | E1 negative; Owner admitted review only | T2 | 0 | 8 calls / 12 min / 12k new tokens | Locate the actual process-creation caller and the enforcement point for binding the executable, protected working directory, allowed environment and child identity to a revocable single-use grant, or name the first missing point. No process launch or new grant. | Copilot, GPT/MAI; exact tree, repository readback, no claimed path enforcement |
| W0 census metadata repair | `docs/proof/rust-baseline-g0-census.md` only | Writer-tree ordinary doctor returned 0; pre-author oracle cleared; Owner admitted the exact edit at pinned base | T1 | 0 | 7 calls / 5 min / 8k new tokens | Old/new Git blob mapping, unchanged raw body and decoded metadata, negative mutations and unchanged graph/citation gates independently reviewed. No commit by the author. | Copilot, MAI Code 2; timed path lease, separate tree and independent readback |
| G0 writer-exclusion trace | None in the repo; one read-only receipt to the Coordinator | W2 Security/Data/Test withheld design clearance; Owner identified pinned legacy `WorkspaceLock` | T2 | 0 | 9 calls / 10 min / 12k new tokens | Trace workspace identity, lifetime of the fence, and commit from the desktop, daemon, MCP and maintenance writer classes. Stop at the first genuine uncovered/unproved writer or a complete classification. No runtime lock exercise. | Copilot, GPT/MAI; exact tree and no claimed path enforcement |

The numbered-ruling address for each track is the designated Owner session;
record its actual dispatch ID in the receipt, not a historical chat turn. The
Owner rules on next admissions and trade-offs, not consent. Each brief starts
its audit timer and sets an absolute UTC deadline from the wall budget. Fallback:
return the bounded partial, with observed state and the next actor, and do not
merge. At 400k actual context, split or hand off. There are at most three active
leaf tracks, no more than two authoring concurrently, and no automatic replay
on a timeout. Unrelated partials do not block one another. No tree edits or
external effects are permitted by these first three rows.

Admission receipt: record the expected and observed tool/session identities,
seat model, effort and context, exact worktree path and base, clean status, and
the completed `coord doctor` result before writer dispatch. An exception for
the first read-only lanes is recorded above; it grants no write, launch or
external authority. A missing or
mismatched field holds only the affected dispatch. After dispatch, capture the
observed model, reasoning effort and context limit from invocation telemetry;
unrecorded telemetry is not proof of compliance. Native launch, live intake,
and signing additionally require the verified authority receipts below. A
partial, changed, or negative receipt cannot start a follow-on; only an explicit
positive Owner admission with applicable independent clearance can do that.

## Serial spine

| item | why it cannot be parallel | who owns it |
|---|---|---|
| Preservation, cleanup, plan admission | A dirty tree, refused cleanup, stale qualification, or unresolved decision changes the work that can run. | Coordinator; Owner rules on admission unless it requires actual human consent. |
| W0 and retained source integration | Exact ancestry and the named branch share one Git ref; independently verify the reference evidence and run the unchanged join on an eligible host. G0 does not gate independent W1/W2 implementation. | Coordinator joins; independent verifier checks the receipts. |
| Workspace, process, and dependency authority | One trusted owner per effect. New authority seams alter downstream inputs; a receipt cannot grant authority. | Owner selects concrete seam; Security, Data Integrity, Native, and Test Architect clear applicable holds. |
| W4 native composition, then W5 qualification and normal join | W4 consumes W1 interaction and W2/W3 receipts; W5 consumes G2, exact signed bytes and admitted recovery. The configured recount is shared and mandatory. | Native/release executors and independent test/release reviewers; Coordinator joins. |

## Seams

| from -> to | the request | resolved by |
|---|---|---|
| External route -> W1, W2 fixture, W5 | Identify exact isolated guest, approved private console, observer, teardown authority, expiry and cost cap; independently identify validated publisher, signing account/profile/trust class and ref-scoped release identity. One host does not imply one grant. | Owner reviews verified returns, or records missing administrators/channel at the 2026-12-14 07:33 UTC routing deadline. |
| W2 authority -> W3 and W4 | Preserve the exact revision/result at commit and check exact historical authority through disclosure. ADR-0046, Transition and recovery: “when workspace ownership is absent, competing, stale or uncertain, neither runtime may write until the named operator restores one proven authority.” | Named writer and independent Security/Data Integrity; no bytes or existence on deny and no substitute latest revision. |
| W1/W2/W3 -> W4 | Deliver real recipient and teardown receipts, exact reopened revision with the checkout unavailable, producer/renderer agreement, and acknowledged Stop distinct from requested. | Composition executor and independent native verification against one seeded scenario. |
| W4 -> W5 | Freeze G2 evidence and build/signing identity; prove install, timing, and workspace recovery in both directions with the same signed bytes. | Release and independent verifier, on approved copies and infrastructure. |

Read-only receipt tracks have no shared write surface, guards, or path claims.
For later writer dispatch, reserve shared manifests, the integration ref and the
authority vocabulary to the spine. Verify exact path sets and specify each
scan-shaped guard's root, recursion, token set and allowlist before dispatch.
Store -> model -> service -> wire -> client/projection -> native render and
compute reader remain the W2/W4 surface list. Neither an offline fixture nor a
passing component gate closes the cross-surface oracle in F1–F9.

## Struck tracks

| track | why it was not worth its multiplier |
|---|---|
| Repeat the held ConPTY, SQLite loader or transport attempts | No prerequisite changed. R206/R214, R177/R213/R215 and R190/R192 remain unrun or retired, not donor executables. |
| Separate W4 Offline Review polishing | R197 already gives offline regression evidence, not native F7. W4 is a consumer of the real seams, not an independent release proof. |
| Separate unsigned W5 rehearsal | The unsigned payload recovery was already observed. Another run cannot prove signed installation, candidate-era records or eligible foreground input. |
| Parallel writers on Cargo, shared authority or the join | Each changes the other track's inputs, or shares one ref. Keep those boundaries serial. |

## Order of operations

| # | action | cost | why now |
|---|---|---|---|
| 1 | Verify prior session, seal, refs, worktree holds and runner capability; record each expected and observed admission field. | Deterministic mechanics; readback is the oracle. | A missing or mismatched receipt stops the affected dispatch, not the whole programme. |
| 2 | Run Owner decisions and independent admission receipts; start bounded W1/W2 work only after its own positive admission and applicable independent clearance. | Up to three independent leaf lanes; orchestrator-worker research reports roughly 15× token use in a different production setting, not a forecast here. | Routing, daemon/source and acquisition inspect disjoint seams. Only the next admissions can depend on their findings. |
| 3 | Run qualifying checks as grants arrive, then W4, W5, and the normal serial join. | Not recorded until places and candidates are qualified. | Qualification floors and the post-push build remain unchanged. Never join or push a merely synthetic/unsigned candidate. |

## First receipt wave

All three worktrees started clean at `adcc5ae3`, returned clean, and made no
product changes. Their receipts do not grant authority. The Owner was configured
as GPT-6.2 Astra, high, long context; the Coordinator as GPT-6.2 Sol, high,
long context. Both report a 922,000-token input limit in their invocations.
The supervisory thread is reported separately; it is not the long-context seat.

| task | actual model | calls / cap | reported input / output tokens | disposition |
|---|---|---:|---:|---|
| W1/W5 E1 routing | GPT-6.2 Sol | 8 / 8 | 735,386 / 3,395 | GitHub job `150538092142` at `eeb60b88` failed pinned preflight; receipt upload was skipped and the run had zero artifacts. No verified channel, guest administrator, or release-signing administrator. Owner's separate repository-support search also found no route. |
| W2 D2 replay admission | GPT-6.2 Sol | 11 / 10 | 1,315,226 / 6,266 | Retained product startup returns `Unavailable`; only core and desktop compose. No retained Rust save/replay or authorized historical-read seam was established. The legacy implementation dedupes against the current head; a proposed legacy characterization test is not Rust proof. The checked-in heading numbered 167 is unrelated; it is not provenance for the historical Owner turn. |
| W3 I3 existing intake | MAI Code 2 | 11 / 8 | 641,677 / 4,453 | No eligible route found. The original plan's W3 live-acquisition hold remains; R188 uses only injected bytes, cooperative time and a recording sink. R190 and R192 stopped before the proposed behavior ran. No engine or launcher retry. |
| W1 issuer source review | GPT-6.2 Sol | 8 / 8 | 273,929 / 3,234 | No retained production issuer found; no launch ran. |
| W0/W2 G0 writer-exclusion trace | GPT-6.2 Sol | 9 / 9 | 1,169,160 / 5,034 | Legacy lock and actual store can be identified separately; source-only, no runtime observation. |
| W0 metadata first author | MAI Code 2 | 5 / 7 | 724,074 / 2,678 | Redundant doctor exceeded the author window. No claim or write. |
| W0 metadata normalization | MAI Code 2 | 5 / 7 | 603,344 / 2,390 | Returned exact normalization; the unchanged graph gate exposed missing required fields. |
| W0 graph metadata | MAI Code 2 | 7 / 7 | 835,957 / 2,490 | Returned six admitted additions. Coordinator reproduced exact byte equality and rendered graph inclusion. |

The three leaf runs started together and reached terminal receipts, reducing
the unreturned count from three to zero. D2 exceeded the cap by one tool
execution including a skill call; I3 exceeded by three when tool batches
expanded. Later briefs count constituent executions, not dispatcher calls,
and prohibit starting a batch that would cross the remaining cap. Token counts
are harness-reported input and output after deduplicating usage ids; repeated
prompt context is not fresh input or a measure of uncached spend.

The receipt fan-out was planned for at most three read-only lanes and no
writers, independent after the common pinned-baseline check. Harness lifecycle
timestamps verify about 448 summed agent-seconds across 181 elapsed seconds
between dispatch and last return, with peak width three. This measures
overlap, not a speedup against a serial benchmark. The later W0 edit and G0
trace share no authored paths. Integration remains a serial dependency, and
no floor was replaced by the fan-out.

The W0 pre-author review passed only after the oracle required exact decoded
association equality, an unchanged raw body, negative mutations for missing
and misassociated metadata, and unchanged graph and citation gates. The pinned
blob is `e217f92f92d5103eea917bb08b87cae7ae407b30`. The two unchanged citation
gates were replayed against the retained base: 180 cited / 180 defined, zero
frozen exceptions. That does not repair the observed graph error.

The first MAI Code 2 author window ended without a claim or edit. The author
started another `coord doctor` and it did not return within the five-minute
contract. The Coordinator had already observed the ordinary doctor pass in
that same tree and independently read back the unchanged HEAD, census blob
and clean status. A fresh admission is required; the prior contract did not
renew itself.

The fresh MAI Code 2 run consumed that doctor receipt, released the lease
and returned blob `0e940b9057a9a921b2bcc0eda9406a3b3d3c6e0c`. Independent
readback matched all decoded metadata and all 60,223 evidence-body bytes;
both negative metadata mutations were refused. Both citation gates again
reported 180/180 with zero frozen exceptions. The unchanged graph gate is
still red: a valid parse exposes three missing required fields (`id`, `type`,
`summary`). Isolated derivation indexed the existing rulings note, not the
census. Index drift and orphans were zero. No commit was made.

The Owner admitted exactly six additive fields: the census graph ID, the
proof-pack type, a candidate-only summary, the adjacent proof's owner and
review date, and one typed edge to the execution-goal spec. The independent
oracle refused the normalization-only preimage and four deliberate metadata
changes before the author started. The existing evidence, status and body
remain outside the edit. This is not a commit or integration admission.

The isolated follow-on returned census blob
`90a7ea292b6a09c405b78176040293a9f66ad7a0`. Independent byte and metadata
readback matched the original's 60,223-byte body and every existing value,
verified the six additions, and refused all four mutations. The regenerated
index has 681 entries; its only additions over the retained base are the
exact candidate census with its spec edge and the pre-existing rulings note.
The unchanged graph gate reports zero defects, orphans and drift, with 426
non-blocking freshness suggestions. Both unchanged citation gates report
180/180 with zero frozen exceptions. This does not qualify the evidence for
G0 closure or permit a join.

The independent Test Architect passed only this two-file patch. The review
read the Git blob, compared the body and decoded metadata independently,
and relied on the Coordinator's recorded normal graph and citation runs.
It did not clear later gates. The Coordinator returned the exact scope to
the Owner for the separate local commit decision.

The Owner admitted a local commit of the census and its derived index only.
`e29813dc88ff0ff77a6ddcff9c21c03d3ae96502` in
`rust-port-resume-w0-meta` has parent `adcc5ae3`, the exact verified census
and index blobs, and no other paths. The existing hook checked both staged
paths; the worktree was clean after commit and its registration was released.
The separate coordination draft was neither joined to that branch nor
delivered to `spec/rust-port`. The named checkout and remote are unchanged.

The W1 Native review did not find a production issuer seam. At `adcc5ae3`,
desktop `main.rs` reaches `product_startup.rs`, which returns `Unavailable`.
The Win32 example and legacy ConPTY or ACP constructors are not this Rust
composition. No guest or process was launched. W1 implementation or a launch
review requires a separate Owner decision; the failed or retired attempts
remain held.

## W2 serial design receipt - proposed, not implementation admission

The retained Rust composition cannot enforce a durable contract today. Owner
admits review of the following candidate seam, not a writer. R167 is the
original plan's recorded synthetic C# atomic-transaction cutpoint, not the
unrelated numbered ruling and not a donor authorization.

| Surface | Proposed responsibility | Refusal or proof requirement |
|---|---|---|
| `rust/crates/aide-desktop/src/product_startup.rs` | Wire one scoped notebook client at the product composition, and keep native input, Files and transient drafts independent. | If the daemon is absent, show durable save unavailable and preserve the draft in memory. Do not create another writer or fall back to legacy. |
| `rust/Cargo.toml`, new `rust/crates/aide-daemon/` | Compose the candidate daemon as the only Rust endpoint with store authority. The trusted endpoint obtains actual caller identity from the qualified local transport; it resolves workspace and operator from the admitted workspace authority, not payload claims. | G0 must prove every legacy, maintenance, and standalone MCP writer participates in the same fence or is externally excluded. The fence must cover commit, not only admission; after interruption it must remain enforceable before any new writer is admitted. Exact exclusion mechanism is **Flagged**, not recorded as a choice or verified contract. |
| `rust/crates/aide-core/src/lib.rs`, proposed `rust/crates/aide-core/src/workspace/` | Workspace notebook aggregate protects the invariant that a committed authorized save adds one immutable revision and its matching command result together. The command identity, request fingerprint and revision identity are value references; desktop, daemon and MCP do not create independent histories. One receipt is one committed command for the authorized writer and workspace; one revision is one immutable notebook save. Neither is a time-additive product measure. | Commit persists the exact append and replay result together; abort exposes neither. A changed payload/context under the same command identity conflicts without a write. An identical retry after B returns A's original result only after authorization is re-established. Replay cannot bypass present policy. |
| Exact-revision read and retry disclosure | Authorize the scoped target without publishing existence, then keep the same authorization valid through response disclosure. The versioned wire, scoped desktop projection, and visible reopen must preserve A's identity, bytes and provenance when B is latest. | Revoke between selection and disclosure; wire and UI expose neither data nor an existence distinction, and never use latest as a substitute. Test through a real composed caller, including no daemon and denial. |

No schema, transport, manifests, startup, lockfile or ADR has been changed.
`main.rs` and `Cargo.lock` are not assigned. Keep the existing ADR-0039 grain
and history, and ADR-0046 proposed status. Require positive red/green evidence
for abort versus commit, A -> B -> exact retry A, changed-context refusal,
revocation through disclosure, durable reopen with checkout unavailable, and
competing or interrupted writer recovery. Operators need duration and outcome
from the scoped command span, disposition from the writer fence, and a
redacted denial diagnostic; measures must not disclose notebook content or
existence to a denied caller. Neither this table nor the offline C# proof
selects or validates the transport or the cross-runtime fence.

Design verdicts: **Security BLOCK** on commit-time exclusion after interruption;
**Data Integrity BLOCK** on unproven cross-runtime store authority; **Test
Architect BLOCK** until the G0 fence and a real composed fixture are admitted.
**Native advisory:** without a composed Windows workbench, a daemon-absent
fallback cannot be rendered or proven. The retained exit-70 test is not the
oracle. Verify the actual product entry, usable input and offline Files, a
visible durable-save refusal, and the same in-memory draft after returning to
it. None of these verdicts permits touching a store or implementing a writer.

The G0 source trace found the first unproved exclusion at legacy daemon
startup. `src/AiDe.Daemon/Program.cs:50–63` acquires a workspace-root lock
before startup maintenance and store open. `:153–159,231–247` can resolve
the durable database from a separate data-directory setting. The source does
not establish one fence identity per actual durable store. The trace stopped
at that finding without opening a store or exercising a lock. It does not
clear other legacy, maintenance or MCP writers. Require an explicit
store-identity and interruption proof before a new writer can be admitted.

**Identity and fixture receipt (source and manifests only).** The candidate
must bind the named workspace to the actual durable store and one exclusion
identity before recovery or compaction can mutate it. That binding must
survive the write and commit and be re-established before any post-interruption
writer is admitted. Every independent writer must share it or be demonstrably
excluded. Legacy startup as inspected does not establish that invariant; no
implementation mechanism was selected.

R169's manifest pins closed synthetic v2 bytes at SHA-256
`f891cf2e40bd7efe73ffe21d956d154764a3c0383d7749357aa5b4cd1a15561c`.
The recorded scope is scratch synthetic only, with no Rust access granted by
the manifest. The later historical-read plan names a verifier-owned copy,
conditional on exact Native and Security clearance; that clearance did not
land for execution. **No admission demonstrated** for a two-writer exclusion
fixture. Data Integrity must identify an independently held synthetic test
store and commit/recovery custody; Test must admit the actual writer classes,
controlled interleavings and durable readback through close. A fixture digest
is not a grant or an observation of those outcomes.

Security, Data Integrity and Test each retained their BLOCK after receiving
this receipt. The review narrowed what must be proven; it did not admit the
fixture, clear a veto or observe a competing write.

## Replan: keep foreground qualification off the development path

The operator directed W0-W5 to advance without waiting for foreground input
where an independent slice can be built, verified and integrated locally.
The [execution spec](../specs/rust-workbench-execution-goal.md) makes the
distinction explicit: G0 does not gate G1 or G2, and G1 does not require
durable write authority. The configured join's full recount is a real
foreground dependency, not a dependency of every product or test task.

Work in three classes: **headless now**, **native at qualification**, and
**external authority**. A headless receipt must name its exact source, oracle
and limits; it does not mark a native test passed or populate the release
baseline. A local integration branch is not the normal conductor join. Keep
the configured join and every release gate unchanged. Re-run changed proof on
the integrated candidate, then run all native and release requirements on the
qualified candidate. Do not use a skip to make a qualification green.

| Wave | Headless work to admit and execute independently | Keep out of the headless verdict |
|---|---|---|
| W0 | Transfer only the verified census blob to the six-path W0 reference parent, derive the index on that base, and rerun graph and citation checks. | Full recount, normal join and authoritative delivery; do not inherit the mixed W0-W4 source branch. |
| W1 | Prove local layout, draft and startup refusal independently. Design the launch boundary for review; do not wire a real launch on a refusal-only approval. | First key, focus, IME, interactive isolation and teardown need the qualified Windows desktop. |
| W2 | Advance read-only assurance and source-understanding contracts independently of the records writer. Use synthetic evidence for the narrow reader claims. | Store writer, qualified historical disclosure, and composed native or live-source proof still need their own approvals. |
| W3 | Advance route, Stop and protocol state semantics against offline fixtures when the exact slice has no live transport, daemon or acquisition side effect. | Scoped live acquisition, real tool dispatch/acknowledgment and watcher integration. |
| W4 | Replay the retained offline Review path and advance composition with admitted producer fixtures, separate from W1 startup ownership. | Real native F7/G2 journey, durable reopen and acknowledged Stop from qualified producers. |
| W5 | Read back retained package and unsigned recovery identities. Open a new static slice only for a demonstrated manifest-to-payload defect in the actual packaging path; do not repeat the unsigned rehearsal. | Signing, foreground install/performance, and bidirectional recovery of the same signed candidate. |

Dependency graph: classify each test and pin each source independently; admit
disjoint local slices; independently review each result; integrate reviewed
paths serially into the isolated candidate; then run the unchanged final
qualification. Draw an edge from a missing proof only to the consumer that
requires it. At each checkpoint the finite list of admitted slices loses one
terminal receipt or one narrowly recorded hold. A hold must name the first
unmet condition and the adjacent slice that can still progress. No repeat
route searches, speculative gate changes or retries without new evidence.

### First headless checkpoint

The fresh coordination doctor passed on the plan tree. The broader pack doctor
still detects the pre-existing census frontmatter problem there. W0-only graph
validation reproduced that parse failure and the missing `note-rulings` index
entry before the transfer. The approved donor was independently checked against
the six reference blobs: 60,223 evidence-body bytes and decoded associations
unchanged; all four metadata mutations refused.

W0 landed locally at `1b512583bba37e0eced5f88bc39b15cdf2802422` on sole parent
`fc584690f3d26190f3c57bf715119618ca328d2a`. The existing hook checked both staged
paths. The Test Architect independently cleared the exact census blob
`90a7ea292b6a09c405b78176040293a9f66ad7a0` and freshly derived index blob
`63a61e963e477dab20637097819da0f9fe19030d`; the Owner authorized only those two
paths. The W0 branch is clean and contains no mixed Rust ancestry. The named
checkout's HEAD, tracking ref, 30-path footprint and raw index did not move.

On `adcc5ae3` with Windows MSVC Rust 1.99.1, the selected headless tests did not
launch the product, Win32 examples or the native first-key harness. The proof
receipt pins all tested input bytes, commands, results, log hashes and counts.

| Wave | Observed result and disposition |
|---|---|
| W1 | Three startup-helper tests passed. The product calls that helper, which still returns `Unavailable` (exit 70). The Owner admitted a design-only table at that call edge, tied to the R217 Native and Security verdicts. The first unbound requirement is the launch-policy owner and guest namespace custodian. No process creation, edit or qualification was admitted. |
| W2 | Two assurance targets passed. The standalone core tests use different fixture IDs from desktop. In the desktop proof-detail tests, the real core projection receives the same selected observations and rendered baseline: `old`/`old-content` stays recorded as `Verified` while live state is `Disproven`; `foreign` and `unknown` both refuse without fallback. This proves an offline projection-to-renderer seam, not a live producer, writer, or historical disclosure. |
| W3 | The pinned R188 receipt uses injected bytes and a cooperative clock, with no network or eligible transport. No-op pending a named production receipt reader with a reproducible error, or a separately approved live intake route. |
| W4 | The six crate-root exports are already retained. The pinned selected-slot mutant failed the named assertion; all 26 intact tests across the five targets passed (7/3/9/2/5). No Rust edit or candidate merge was needed for this slice. This is not F7/G2. |
| W5 | The R164 initial, tamper-refusal and escrow-recovery readbacks match the earlier unsigned payload; the R165 retained archive matches its manifest pin. No payload was extracted or run. No-op pending a demonstrated identity defect, G2, or a qualified signer route; none of these pins establishes signed install, performance or recovery. |

**Planned vs actual.** One authored W0 lane; all other observed work was
readback, design-only, or test-only. W1, W2 and W4 used one serial Cargo build
series with isolated scratch outputs. The four measured test commands totaled
8.87 seconds, including the expected red. There is no serial/parallel
comparison for this batch. Two harness setup attempts did not reach Cargo;
the verified third invocation consumed the exact mutant bytes. The main-line
checkpoint exceeded its 35-call estimate: 136 tool starts were recorded from
replan grounding before the W0 landing. The W0 and W4 trees are retained
because neither is integrated into the authoritative branch.

## Wave status and blocker ownership

| wave | evidence retained / status | remaining handoff |
|---|---|---|
| W0 | Census graph repair landed on the W0-only reference line at `1b512583`. The earlier `e29813dc` is part of the mixed line and was used as a single-blob donor only. | Coordinator owns the eventual normal integration on an eligible host. No G0 closure. |
| W1 | Synthetic first key; read-only route and issuer reviews returned negative. | Owner needs a production-owned native launch boundary and qualified issuer; guest administrator needs a disposable reservation and private console with input observation, teardown, expiry and cost cap. No verified channel or ETA. |
| W2 | R167 C# reference; source-only design and fixture reviews returned. Security, Data Integrity and Test still block implementation. | Owner can reopen on a concrete route to prove the store-bound fence through commit/recovery and a qualified fixture. Rust durable reopen and producer proof remain. |
| W3 | R188 offline transport only; no eligible existing route. | Owner only reopens for an accountable mechanism enforcing exact anonymous requests, byte/time/cleanup limits, and atomic verified private publication; Security reviews before any acquisition. MCP, routes/Stop and watcher remain unqualified. |
| W4 | R197 offline Review is retained, not native F7/G2. | Native composition executor needs accepted W1/W2/W3 receipts, then demonstrates one Factory to Understand to Review to active-work scenario with durable reopen, provenance and acknowledged Stop. |
| W5 | Unsigned rollback rehearsal only; signer route negative. | Release-signing administrator must attest publisher, account/profile/trust class and exact authorized ref/environment identity. Release verifier needs G2 and the exact same signed artifact for install, performance and bidirectional recovery before join or push. No verified ETA. |

At the external routing deadline (2026-12-14 07:33 UTC), record still-missing
returns. This is a reporting deadline, not approval, provisioning or an
estimate of unblock time.

| Completed | Remaining | Best next action |
|---|---|---|
| W0-only census landed locally. W1/W2 selected tests and W4 headless red/green ran; W3/W5 pinned receipts and W1 launch-boundary design are recorded. | Formal join and G0–G3 qualification remain open. No verified guest, issuer boundary, live-intake or signing route. | Open only the affected lane when a named owner supplies its missing prerequisite; keep the formal join unchanged. |
