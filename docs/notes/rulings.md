---
id: note-rulings
title: Rulings register - partial archival recovery
type: decision-note
status: accepted
owner: "@timianmalloo"
tags: [ruling, recovery, workbench-loops]
links:
  - { to: note-addendum-c-council-rulings, rel: relates-to }
review-by: 2027-03-11
summary: Accepted-plan decisions 32-35 and 37 are recovered; their original council returns are not recorded.
---

# Rulings register - partial archival recovery

This register remains partial as a record of original council returns. The accepted-plan decisions for rulings 32-35 and 37 are recovered without claiming to reproduce those returns. The Ruling 182 source block is unchanged. Archival metadata and canonical headings marked (new) below are register additions; source blocks retain their original bytes.

Source: commit 3f22efa8edc921faaa74882b1581eb5f9a8461ca; docs/notes/addendum-c-council-rulings.md (V2 id: note-addendum-c-council-rulings); blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3643-3653.
Archived block SHA-256 (base64url, no padding): H4hyDiAVzzOzaTAklr6hj4XtePw1gP2qUvpOzt89fjs

### Ruling 182 — Ruling 180 (3) amended: a kept line survives the next prepare now; surviving an app restart lands with WL-2's draft store, and the residual is stated to the user

Option A. T30 n2 measured that neither a kept Goal line nor the unsent typed words survive a restart: the revived composer starts from a new ComposerDraft (ComposerSurface.cs:96). That gap predates the drive. The Owner checked: src/AiDe.Core/Presentation/Composer/ComposerDraftStore.cs exists (131 lines) with no caller in src/AiDe.App, and ADR-0043 gives WL-2 the draft store's new shape (:78) with scratch edits living in it until saved (:102). Building persistence into today's field composer (option B), or wiring the store WL-2 reshapes (option C), would be work WL-2 discards. AC-L01a (workbench-loops-ux.md:376) requires recovery only for content 'acknowledged as saved'. An unsent draft is never acknowledged as saved, so no specified behaviour is broken today.

The decision:
(1) Ruling 180 (3) now requires survival across the next prepare, which is proved by T30 n1 (C). Restart survival of the draft and its kept lines is a WL-2 obligation, owned by the draft-store work in ADR-0043.
(2) No user-facing text may imply that an unsent draft or a kept line is saved: no 'saved' badge and no saved-state copy on the composer. A test refuses one.
(3) The residual is stated in the WL-1a and prefill Proof Packs, and told to the user directly: unsent typing and kept suggestions are lost on restart until WL-2.
(4) Whatever WAS sent survives. A sent turn's compiled prompt, including its goal block, is on the turn row's disclosure after a restart (Rulings 163, 181). A test pins that a restarted notebook shows the sent turn's goal line.

- request: req-01M5AWXP9M7Z9MZE0DNYBCCGE1 · ruled by: wl-owner-20261018 · at: 2026-10-19T20:44:10Z


## Archive entry 1 (new)

**Archival metadata (new; register entry):** Source: commit a35ebac931704d1903811bcfc8c41c6da2d17ae0; docs/notes/conductor-r4-core-phase1-scope.md (V2 id: note-conductor-r4-core-phase1-scope); blob 89da8e7d5d11e166d490598c4de8c2b2e856fa14; inclusive lines 1-68; source note SHA-256 (base64url, no padding): G9F4_Bs6sXWNh2twQqetCF_RYcpQ1kLERdFnGpP4vWw.

Copied original body SHA-256 (base64url, no padding): l42WLa_N31lE1V1moNZ-StKvqnWvHEp_ClebxhRARE4

### Ruling 1 — original filed decision (new; register heading)

# Decision note — R4-core scope for Conductor Phase 1

**Ruled by:** Owner agent (delegated CT20 authority), 2026-09-09. Confidence: **Verified** —
the Owner opened the spec and the cited source itself.

## Question

Spec §12 assigns Phase 1 the requirements `R1 R2 R4(core)`, with exit evidence naming only
claude-code. But R4's first acceptance bullet requires a run with a **claude-code governed lane
and a grok-build observed lane**. The readiness profile and terminal binding for grok-build are
R11's first bullet, which §12 assigns to **Phase 4**. Building it now pulls Phase 4 forward;
ignoring the bullet drops an acceptance criterion silently.

## Ruling

**R4-core in Phase 1 means exactly three things, each proven by test:**

1. `GovernedSessionSource` lands episodes in the same `IWatcherObservationStore` by the live
   path `InjectedContractIngest` already uses, and they are scored by the **unchanged**
   `ScoringService`.
2. **Mode travels as a cohort attribute** and no leaderboard cell splits by it.
3. A governed lane's **out-of-lease edit raises a seam**, and the run **cannot close with an
   open seam** (outcome forced `Blocked`).

Plus: the existing `AuditLogEpisodeSource` import path is **demonstrated still working in the
same test run**, so the "two modes coexist" claim is evidenced rather than asserted.

The **live grok-build observed lane is R11 and stays in Phase 4.**

## Because

- §12 row 1 assigns `R4(core)` with exit evidence naming only claude-code (spec line 447).
- R4's first bullet (line 376) requires a grok-build observed lane, whose readiness/terminal
  binding is R11's first bullet (line 431), assigned to Phase 4 (line 450).
- R4's second and third bullets carry **no Phase-4 dependency** and are therefore "the core".
- The *coexist* half of bullet one is evidenceable without a live terminal, by exercising the
  import path in the same run.

## Conditions on this ruling

- The Phase-1 close must show the audit-import path and the governed path producing episodes
  **in one store in one test**, not in two separate tests.
- "Scored by the unchanged `ScoringService`" is shown **by diff** (no semantic change in
  `ScoringService`/`WeaveScorer`), not asserted.

## Scope effect

Admits R4 bullets 2 and 3 and the coexist-by-test proof. Defers R4 bullet 1's live grok-build
lane to Phase 4 (R11). Freezes the programme's Not-in-scope list as stated in the goal block.


## Archive entry 2 (new)

**Archival metadata (new; register entry):** Source: commit a35ebac931704d1903811bcfc8c41c6da2d17ae0; docs/notes/conductor-agents-gitignore-deviation.md (V2 id: note-conductor-agents-gitignore-deviation); blob 99c0db4bb55ed9ab0b578d8ae3fa20404dc66bca; inclusive lines 1-71; source note SHA-256 (base64url, no padding): jgNTIMYOyWk14pp_qZ69cr9zUU0s0_5A_GaGL1pbXes.

Copied original body SHA-256 (base64url, no padding): 1HCE351NKLEpBqIll6AfHlLIDOKbVs6pHda0cJikQPw

### Ruling 2 — original filed decision (new; register heading)

# Decision note — decline the pack rev-63 `.agents/*` ignore lines

**Ruled by:** Owner agent (delegated CT20 authority), 2026-09-09. Confidence: **Verified** —
the Owner read `.gitignore` lines 531-544 and re-ran `git check-ignore` itself, including on a
hypothetical `.agents/log/probe.jsonl`.

## Question

`pack-apply.py plan` against source clone `[REDACTED:checkout]` reports **235 UNCHANGED,
12 KEEP, 3 SKIP, 1 UPDATE**. Both repos are at **pack revision 63**. The single UPDATE is
`.gitignore`: pack-apply wants to add `.agents/*` followed by `!.agents/artifacts.yml`, and the
revision-63 changelog instructs exactly this.

This repository deliberately does not carry those lines.

## Ruling

**Keep the deviation.** Do not apply the pack's `.agents/*` + `!.agents/artifacts.yml` lines.
Record the decision here so pack refreshes stop proposing it and nobody re-argues it.

## Because

- `.agents/decisions/`, `.agents/log/` and `.agents/sessions/` are the **committed loomkeeper
  contract logs** that `AGENTS.md` mandates and `tools/verify-stranded-audit.py` checks.
  `.agents/log/` is `$AIDE_CONTRACT_LOG`, where every episode-close capture is written.
- The `.gitignore` block records a **measured** past failure: a new capture under `.agents/log/`
  was invisible to git while the already-tracked ones looked fine — the capture mandate failing
  silently. The mechanism is that the stock `[Ll]og/` rule excludes the **directory**, so a
  file-level negation can never re-include it.
- The pack's stated invariant is that **the registry travels with the repo**. That invariant
  **holds here by a wider route**, verified: `git check-ignore --quiet .agents/artifacts.yml`
  exits 1 (not ignored); `git ls-files .agents/` returns 18 tracked files;
  `coord-core.py doctor` reports `registry ok - 6 pattern(s)` with both merge drivers declared
  and registered; `pack-doctor.py` reports **PASS** on `coordination`.
- The rejected middle option — apply the pack default, then negate `decisions/`, `log/` and
  `sessions/` — reproduces the exact directory-exclusion trap already measured here.

Applying the pack's letter would break the pack's own capture mandate. Where a pack instruction
and a pack mandate conflict, the mandate wins and the conflict is recorded.

## Scope effect

Freezes `.gitignore` treatment of `.agents/` for this programme. No effect on Phase 1 work.

## For the next `/updatepack`

The declined instruction is **pack revision 63**, coordination area, the entry whose deploy note
reads "Check the target .gitignore carries `.agents/*` then `!.agents/artifacts.yml` in that
order." Cite this note rather than re-deriving the argument. If `pack-apply`'s existing KEEP
mechanism can be taught to carry `.gitignore` as a declared repo-local deviation, register it
there as well; that path was **not** inspected when this ruling was made.


## Archive entry 3 (new)

**Archival metadata (new; register entry):** Source: commit a35ebac931704d1903811bcfc8c41c6da2d17ae0; docs/notes/conductor-episode-source-seam.md (V2 id: note-conductor-episode-source-seam); blob c22afb451e86ae38cb09ba64522e3e80b4ce03ca; inclusive lines 1-80; source note SHA-256 (base64url, no padding): C8-1WrUHOnbwRma4ImJ70gh6Sa7PQ88LTdOmsQOaxUU.

Copied original body SHA-256 (base64url, no padding): _vZEZIAdmxEbQYXWFXXubfgeNujnuT9KhLKmxfqiRSc

### Ruling 3 — original filed decision (new; register heading)

# Decision note — spec §6.2 "same source seam" read as the live `IngestHost` path

**Ruled by:** Owner agent (delegated CT20 authority), 2026-09-09. Confidence: **Verified** —
the Owner grepped `src/` and opened the cited call sites.

## Question

Spec §6.2 states: *"`GovernedSessionSource` implements the same source seam as
`AuditLogEpisodeSource`."* §10 lists `GovernedSessionSource` under `AiDe.Core/Watcher`.

**No such seam exists.** Verified in `src/`:

- There is **no `IEpisodeSource` interface** anywhere.
- `AuditLogEpisodeSource` is a `public static class` (`AuditLogEpisodeSource.cs:17`), called
  only from `WatcherHost.cs:95,126` as a **batch reader**. It implements nothing.
- `OtlpHttpReceiver` produces no episodes at all; it feeds spans to `IngestHost.Enqueue`.
- The **live** episode verbs are `IngestHost.OpenEpisode` / `CloseEpisode` /
  `DeclareEpisodeArtifacts` (`IngestHost.cs:217,227,249`), driven by
  `CoordinationContract.cs:487,548,550`.
- `ClosedEpisodeScoring.cs:22,89` deliberately **skips episodes with no `SessionRecord`**.

So the spec's §6.1 table pairs governed lanes with a *runtime emitter* and observed lanes with
`AuditLogEpisodeSource` "exactly as today" — a live source and a batch source. The two are
different shapes **by design**, which is itself evidence the §6.2 phrase is loose.

## Ruling

Read §6.2 as **intent**. `GovernedSessionSource` enters through the live path: register a
session, then `IngestHost.OpenEpisode` / `DeclareEpisodeArtifacts` / `CloseEpisode` under a
capability from `ITrustedRegistrar` — landing in the same store and swept by the **unchanged**
`ClosedEpisodeScoring`.

**Do not invent an `IEpisodeSource` interface in Phase 1.**

## Because

A governed source that registers a session is the **only shape the existing sweep scores**
(`ClosedEpisodeScoring` skips sessionless episodes). That is precisely the spec's own sentence
in §10 realised: *"Nothing in `ScoringService`, `WeaveScore`, `Leaderboard` partitioning,
`MessageBoard`, `ProofPackVerifier`, or `EgressGate` changes semantics; they gain callers."*

Inventing an interface over a batch importer and a live streaming source would modify working
code to satisfy a phrase, and would produce an abstraction with two implementers of genuinely
different shapes — the Simplifier's standing objection.

## Scope effect

Cuts the `IEpisodeSource` retrofit from Phase 1. Defers a shared interface until a **third**
implementer exists (`BenchImportSource`, spec §10) and then only as a refactor, never as a
phase obligation.

## Conditions on this ruling

- Before design closes, verify **how audit-imported episodes are scored today**
  (`WatcherHost.cs:95-140`). The Owner read the call sites, not the bodies, and marked
  "they score at import" as **Inferred**. If observed and governed episodes reach
  `ScoringService` by two different entry points, that is a **finding to record**, not a
  reason to reopen this ruling.
- `mode` is added as a **cohort attribute on open**. It must not appear in any partition key —
  `weave/1` is unchanged and out of scope.


## Archive entry 4 (new)

**Archival metadata (new; register entry):** Source: commit 4ef4429f309123ff523e7ebbf2aa1a05982d934d; docs/notes/conductor-mode-cohort-not-partition.md (V2 id: note-conductor-mode-cohort-not-partition); blob 30cd11aab9250e195e701cd1d39b0bde1d315a69; inclusive lines 1-90; source note SHA-256 (base64url, no padding): S1sfA6an1_8TkEiPauHkfgc6RjIrn2ukWc2ZuRebi1Q.

Copied original body SHA-256 (base64url, no padding): D897Ho_KNfRWUFwuWy-HaNgYsEFyQttmFAvcGeggAjM

### Ruling 4 — original filed decision (new; register heading)

# Decision note — R4 bullet 2 proven by one cell holding both modes

**Ruled by:** Owner agent, 2026-09-09. Confidence: **Verified** — the Owner opened every
citation below.

## The problem, which is worse than it first looked

R4 bullet 2 requires: *"Mode appears as a cohort attribute; leaderboard cells never split by
mode."* The partition key is `ScoreSegment(Workspace, TaskClass, SchemaVersion)`
(`Leaderboard.cs:25-70`), and a comparison never crosses any of its three axes.

The two ingest doors default to **different task classes**:

| Door | Task class | Citation |
| --- | --- | --- |
| Audit import (observed lanes today) | `"audit-import"` | `WatcherHost.cs:118` |
| Registered-session sweep (the governed path) | `ScoreSegment.Unclassified` | `ClosedEpisodeScoring.cs:69`, `WatcherHost.cs:146` |

So the same work lands in different cells — the split R4 forbids, **wearing the task-class
column instead of a mode column**.

It is worse than a two-cell split: **`Unclassified` is `IsComparable == false`**
(`Leaderboard.cs:66-70`). A governed episode would rank **nowhere**, while an observed episode
of the same work ranks in a real cell named after *the door it came through*.

## Ruling

Phase 1 adds `mode` as a **nullable cohort column** and proves, **in one test**, that a governed
and an observed episode carrying the **same caller-chosen task class** land in **one
`ScoreSegment` cell as two mode cohorts**.

**The door determines the mode; the work determines the task class. Never the reverse.**

## Because

`ScoringService.ScoreAndRecord` **already requires `taskClass` from the caller with no default**
(`ScoringService.cs:75`). So this needs **no production change to the scoring contract** — the
two *door-level defaults* are what make the same work diverge. A test that passes one explicit
task class through both `ImportAndScoreEpisodesFromAuditLog` and `ScoreClosedEpisodes` is the
oracle that *"mode is absent from the key"* can never be: the negative check proves a
compile-time tautology and cannot fail for the right reason.

Recording the divergence as a mere limitation would let the Phase-1 close claim "one scoring
path" while the board visibly shows two.

Spec §8.4 pins the partition and puts mode **inside** the cell as a lens — exactly what the
positive test demonstrates.

## Conditions

1. Pre-existing `scored_episode_cell` rows read `mode` as **NULL, meaning "not recorded"**. No
   backfill infers "observed" from the absence of a session record.
2. The test asserts the **positive** shape — one cell, exactly two distinct `mode` values, both
   episodes present. It does not sleep and does not depend on ingest order.
3. `mode` is **never** a `ScoreSegment` member. The negative check may exist but does not stand
   alone.
4. The **Data & Persistence Architect signs the migration as expand-only.**
5. The door-named default is registered as a defect class (condition 5 of the ruling).

## Scope effect

**Admits:** the `mode` column (additive, nullable, no backfill), the one-cell-two-cohorts test,
and mode set from the ingest path.

**Cuts:** no task-classification work; no change to `ScoringService`/`WeaveScorer` — the R4-core
"unchanged by diff" condition stands.

**Defers:** retiring the `"audit-import"` default — a task class that names the *door*, not the
*work* — to **Phase 3**, when spec §8.4 controlled task classes arrive. Changing it now would
silently move existing observed episodes from a comparable cell into `Unclassified`, a
history-rule change with no spec basis.


## Archive entry 5 (new)

**Archival metadata (new; register entry):** Source: commit 4ef4429f309123ff523e7ebbf2aa1a05982d934d; docs/notes/conductor-latency-slo-not-assertion.md (V2 id: note-conductor-latency-slo-not-assertion); blob bb42f5a2357bffdc29bc7625b6a19605bb19780b; inclusive lines 1-88; source note SHA-256 (base64url, no padding): JnmgnoAJjpvt9XWbHzLdIGq6RR0AvVW8wUbxdqr_bZw.

Copied original body SHA-256 (base64url, no padding): fA6GEwzlbvoSu6YGSq1adkmm1PMJ8Nvi7_KQpAQLZ5M

**Relationship (new):** This is original Ruling 5 only; Archive entry 11 records its later amendment separately.

### Ruling 5 — original filed decision (new; register heading)

# Decision note — R1's 250 ms and R7's 2 s are recorded SLOs, not CI assertions

**Ruled by:** Owner agent, 2026-09-09. Confidence: **Verified** (gate, spec text and the DC-107
register entry all opened). One sub-claim marked Inferred below.

## The conflict

Spec R1 bullet 2: *"Tool calls, edits, messages, and permission requests from the lane appear as
normalized run events **within 250 ms** of receipt."* R7 similarly requires live fields at
**"≤ 2 s lag"**.

`tools/verify-perf-assertions.py` is a **fail-closed CI gate** (`build.yml:162-166`, run with
`--self-test` first). Its rule: *"A test may not assert that a measured duration is under a
constant."* It is the control for **DC-107**, where `Assert.True(p95 < 16.67)` — a frame budget
taken on a developer workstation — failed deterministically on a ~3x slower CI runner **while
the code was correct**, stayed red for 38 runs, and took 26 other gates down with it.

A literal `elapsed < 250` is therefore **not a floor being thinned — it is a registered defect
class being re-created.**

## Ruling

R1 bullet 2 **passes as a test** when:

- the test asserts the event **arrives normalized**, under a **hang guard**; and
- the receipt-to-event **latency is emitted and recorded on the normal path**.

The **250 ms is an operator SLO**, evaluated against the recorded measurement at the Phase-1
exit run — **never a CI verdict**. The same rule applies to R7's "≤ 2 s lag": **record, do not
assert.**

**Distinguished:** R7's *"within one event cycle"* is an **ordinal, not a duration**. It **is**
asserted deterministically, and must not be quietly downgraded to telemetry.

## Because

The gate's own distinction is that *a hang guard asserts **finished**, a budget asserts
**fast***, and only the latter makes the host part of the verdict. The rejected alternatives:

- A `// perf-budget:` marker with a bound loose enough to be safe (say 5 s) is **an assertion
  that cannot fail**, and therefore proves nothing — a Test Architect finding.
- A same-host relational comparison has **no natural baseline** for "within N ms of receipt" and
  would be contrived. *(This sub-claim is **Inferred**.)*

**Marked plainly:** the spec names a duration **with no host**, which is under-specified as an
assertion. Reading "within 250 ms" as an SLO with a recorded measurement is an **extension of
the spec, not a reading of it.**

*(Correction carried from the ruling: the "measurable by default" rule cited in support is the
pack's instrumentation doctrine in `AGENTS.md`, not spec §8. Same conclusion.)*

## Conditions

1. The test asserts the latency measurement **exists and is a number**. A test that emits
   nothing and passes has **not** met R1.
2. The metric degrades to **"not recorded", never to 0**, when the receipt timestamp is missing.
3. The Phase-1 exit run **reports the measured latency against 250 ms with the host named**. A
   measured breach there is **a finding to bring back to the Owner**, not a silent pass.
4. The hang-guard bound is a **timeout argument**, not a relational comparison, so the gate
   stays green **without** a marker.

## Scope effect

**Admits:** arrival assertion + hang guard; a named latency metric emitted per event; recorded
p50/p95 with hardware named in the Phase-1 Proof Pack.

**Cuts:** any `// perf-budget:` marker in Phase 1 — none is needed, and one used to dodge the
gate is itself a finding.


## Archive entry 6 (new)

**Archival metadata (new; register entry):** Source: commit 327426e62f5aa7f037749bcaad37087c345cd910; docs/notes/conductor-spec-errata-policy.md (V2 id: note-conductor-spec-errata-policy); blob 52dea78caf574f99c8b3e99a2881ab1a58bff098; inclusive lines 1-76; source note SHA-256 (base64url, no padding): hv72uh-EAJ43g2ek2j_XvzspQ7FeB2jB_Z-PQQvn7wk.

Copied original body SHA-256 (base64url, no padding): jcwvqQwcu-VvhrqQWRBXUTgAD7Q00u_tUg-DL3Tn6y0

### Ruling 6 — original filed decision (new; register heading)

# Decision note — the received spec is byte-frozen; corrections are quoted-line notes

**Ruled by:** Owner agent, 2026-09-09. Confidence: **Verified** — the Owner grepped the spec; I
independently re-ran the search and confirm **zero** hits.

## The general policy

The received specification (`docs/specs/conductor/ai-de-conductor-spec-v1.html`) stays
**byte-intact**. Its SHA-256 in the provenance README is the control. Corrections are recorded as
**decision notes linked from that README** — never by editing the HTML.

An **erratum note MUST**:

1. **quote the spec line it corrects, verbatim, with its line number**;
2. cite the evidence that the fact changed; and
3. be linked from `docs/specs/conductor/README.md`.

**A correction that cannot quote the spec text is not an erratum, and is refused.**

Editing the spec in place is **refused permanently**. It destroys the received artifact's
integrity and makes "the spec is authoritative" unfalsifiable — anyone could later "correct" it
into agreement with the implementation.

## This instance is the proof of why the rule has that shape

The ACP spike reported the spec's adapter package names as "stale", naming the `@zed-industries`
packages. Applying the quote-the-line requirement showed **the spec names no package at all**:

- Case-insensitive search for `zed-industries`, `@zed`, `claude-code-acp` across the spec HTML →
  **0 hits** (verified independently).
- §4.1 says only *"ACP via Claude Code adapter (wraps official Agent SDK)"* and *"ACP via Codex
  adapter"*.
- §4.1's preamble states engines are **"data, not code paths"**; §13's risk table already says
  **"Pin adapter versions per workspace."**

So there is **no erratum**. The spec is *silent*, not stale, and the package identity is a
**catalog fact to be pinned**, exactly where the spec says such things live.

The false claim was in the spike's own README and has been **corrected in place with the
correction recorded**, not silently edited away.

## Pinned catalog values

| Engine | Package | Version at pin |
| --- | --- | --- |
| `claude-code` | `@agentclientprotocol/claude-agent-acp` | 0.75.1 (2026-09-09) |
| `codex` | `@agentclientprotocol/codex-acp` | 1.10.0 (2026-09-09) |
| `copilot` | ACP native — `copilot --acp` | preview since 2026-01-28 |

The superseded `@zed-industries/claude-code-acp` last published 2026-03-26 at v0.16.2, pinning ACP
SDK 0.14.x — reaching for that name from memory silently yields a March build.

## Scope effect

**Freezes** the spec HTML. **Refuses** in-place editing, permanently. **Admits** the pinned catalog
values above as engine-catalog data plus this note. **Establishes** the quote-the-line test for
every future correction in this programme.


## Archive entry 7 (new)

**Archival metadata (new; register entry):** Source: commit 327426e62f5aa7f037749bcaad37087c345cd910; docs/notes/conductor-acp-lane-separate-shape.md (V2 id: note-conductor-acp-lane-separate-shape); blob afbefe91c7246ac493bda8d2b550f573a6ea8848; inclusive lines 1-83; source note SHA-256 (base64url, no padding): MlyXUn8LgUJTDDT9QtVjzTxRRQsLBhKaedLQGVk2SgA.

Copied original body SHA-256 (base64url, no padding): KLtgMB9L51gB_b2sLdDXtTYHPMm72PWKMEGN_0tR_ag

### Ruling 7 — original filed decision (new; register heading)

# Decision note — `ITerminalSession` stays frozen; the ACP lane is a separate shape

**Ruled by:** Owner agent, 2026-09-09. Confidence: **Verified**.

## The tension

Spec §10 (a `class="note"` paragraph, not a numbered bullet) says: *"The dispatch seam
(`ITerminalSession`, `DispatchService`) generalizes to lanes: a lane is ACP-backed or
terminal-backed behind one interface."*

The ACP spike established by execution that **ACP is bidirectional** — the agent calls the
*client*: `session/request_permission`, `fs/read_text_file`, `fs/write_text_file`,
`terminal/create|output|wait_for_exit|kill|release`, `elicitation/create`. A .NET implementation
needs a **server loop**, not a request/response client. `ITerminalSession` is a strictly one-way
byte surface with no inbound-request concept.

## Ruling

**Leave `ITerminalSession` and its conformance suite untouched.** Build the ACP lane on its own
types (`AcpClient` / `AcpSession`, which spec §10 already lists as new). The **§7.2 run-event
stream is the only shared surface.** Defer "one interface" until `ObservedLaneBinding` lands.

**Also cut:** any new `ILane`-style interface in Phase 1. *An interface with one implementer is
the same defect in a new coat.*

## Because — and the strongest reason is not the one first offered

1. **It is a privacy-contract collision, not merely a shape mismatch.**
   `src/AiDe.Core/Dispatch/ITerminalSession.cs:68-72` documents `Output` as:
   *"Bounded, ephemeral output. Terminal text **never enters the fact store, an audit entry, a log
   or telemetry** (spec privacy) — reading this channel is the only way it is ever observed."*
   ACP events are the **exact opposite**: §7.2 requires them persisted to the run log. Folding one
   into the other would route persist-forbidden bytes through a persist-required channel.
   *(Verified — I read this line.)*

2. **The spec's own type list already contains two shapes plus a binding.** §10 names `AcpSession`
   as new in `AgentPlane/`, and `ObservedLaneBinding` as new in `Terminal/`. So "one interface" is
   read as the **lane concept above both**, satisfied by convergence once both exist — not as a
   Phase-1 instruction to unify. *(This is an interpretation, and is marked as one.)*

3. **Widening buys nothing at the consumer anyway.** `src/AiDe.App/Workbench/TerminalSurface.cs:39`
   and its pump are hard-typed to the **concrete** `ConPtyTerminalSession`, not the interface.

4. **DC-096** — an invariant that holds only because every input so far shared an incidental shape.
   `ITerminalSession` has had exactly one implementer; an ACP lane is precisely the
   differently-shaped second input. Plus the Solution-Selection Ladder's YAGNI rung.

**Citation correction:** DC-002 (unrepeatable "Verified" evidence) and DC-079 (two coexisting
conventions) are **not** the single-implementer class and must not be cited for it. Cite **DC-096**
and the ladder only.

## Scope effect

**Cuts** widening `ITerminalSession` and any serialize-ACP-into-bytes approach. **Freezes**
`ITerminalSession`, `TerminalSessionConformanceTests` and `ConPtyTerminalSession` for Phase 1 —
which also satisfies the programme's Not-in-scope rule against degrading the terminal stack.
**Defers** the one-interface convergence to the phase that builds `ObservedLaneBinding`
(R11, Phase 4), by a decision note at that time.

## Conditions

`DispatchService` may gain a lane-typed entry point **only if** a Phase-1 acceptance bullet
requires it. Otherwise it is not touched.


## Archive entry 8 (new)

**Archival metadata (new; register entry):** Source: commit 327426e62f5aa7f037749bcaad37087c345cd910; docs/notes/conductor-tos-invariant-observed-auth.md (V2 id: note-conductor-tos-invariant-observed-auth); blob baa995230934bd9c0ba2d7953c8fa58da97756b6; inclusive lines 1-98; source note SHA-256 (base64url, no padding): 134b3wP0Rxfog-Or33bYG6HUzCUCNH9mjtGFEjm39bU.

Copied original body SHA-256 (base64url, no padding): 53rBwxc7F5TRq-7EuiPGOc77HAVWKBfQhhlbCwYpXjk

**Relationship (new):** This is original Ruling 8 only; its later clause-1 restoration is separate and is not merged into this source.

### Ruling 8 — original filed decision (new; register heading)

# Decision note — the ToS invariant is enforced against observed auth status, fail closed

**Ruled by:** Owner agent, 2026-09-09. Confidence: **Verified** for the spec text and the observed
status line; **Inferred** for the adapter's internal override list (the adapter source is not in
this tree — the spike reports it).

## The gap

Spec §4.2: *"The AgentPlane MUST NOT offer an Anthropic direct-api entry while a subscription
account is configured."* R1's last acceptance bullet: *"An Anthropic direct-api spawn attempt is
rejected with the ToS reason while a Max account is configured."*

The spike found that `ANTHROPIC_API_KEY`, an `apiKeyHelper`, or a `/login` managed key **outrank**
the stored subscription inside the adapter. So a lane can be launched **believing it is on the
subscription and be silently billed to the API** — with **no spawn attempt to reject**.

Read literally, the spec's invariant guards an explicit direct-api *entry*. The real failure is an
implicit *environmental override*. §4.2 says the invariant is *"enforced in code"* and names the
object of that enforcement as **where Anthropic-bound requests bill** — which a silent override
defeats entirely.

## Ruling

Enforce **both**, shaped smallest-correct:

1. **Reject an explicit direct-api spawn** with the ToS reason — the spec's letter.
2. **Gate every `claude-code` spawn on the adapter's OBSERVED auth status** matching the configured
   subscription account, and **fail closed when that status is absent.**
3. The **API-key-source list is the attached refusal *reason*, not the primary detector.**

## Because

The spike observed, live:

```
_auth/status_update → {"authStatus":{"kind":"account","label":"Claude Max","account":{"plan":"max"}}}
```

That is a **measurement** — version-robust, and the thing to assert. The
`API_KEY_SOURCES_ABOVE_SUBSCRIPTION` list is adapter-internal, unopened in this tree, and pinned to
a version; making it the primary detector would bind the invariant to a constant that can be
renamed.

This is **not new scope**: §4.3 already specifies an *"auth-status command"* probe with the three
states `ready` / `needs-login` / `quota-degraded`. This is a reading of that probe requirement.

Option (b) — enforce only the letter, record the override as a finding — is **refused**: a UI that
reads `max-personal` while billing an API key is a **false measurement**, and this pack does not
ship those.

## Conditions

1. **Absent or unparseable auth status degrades to "not recorded" and REFUSES the spawn.** It never
   assumes subscription.
2. `_auth/status_update` is an `_`-prefixed **extension**, so the assertion must survive its absence
   — which condition 1 already specifies — and must **pin `protocolVersion: 1` and assert the echoed
   value.**
3. The override list is copied from the **pinned** adapter's source with a `file:line` citation at
   that version, and **re-checked on every adapter bump** by a test that fails if the pinned
   constant's name or contents change.
4. **Red-first:** the refusal test exists and is observed failing before the gate does.

## Scope effect

**Admits** into Phase 1: the probe mapping observed auth status to `ready`/`needs-login`; the spawn
refusal when observed auth kind is not a subscription for a subscription-configured account; and
the env-source check as explanatory detail on that refusal.

**Cuts** a fourth probe state, and any repurposing of `quota-degraded` for this.

## Related, and NOT ruled here

Whether a third-party product **may** drive a customer's Max subscription is a **commercial and
licensing question**, outside the authority delegated to the Owner and explicitly escalated to the
human operator. See `spikes/acp-subscription-lane/README.md` residual risk 1. The spec itself
states at §4.2 that *"Anthropic prohibits third-party tools from using Pro/Max subscriptions"* and
enacts a mitigation — so the prohibition was known when subscription-first was locked; what is
unverified is the **adequacy of the mitigation**, not its existence.


## Archive entry 9 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/conductor-phase1-plan-approval.md; blob 0d0f0eba53d4ae9d2ad686978f60fe3ac2a52221; inclusive lines 63-78; block SHA-256 (base64url, no padding): iS97LTQqQBenO107zdqT-27AfPxsHIWLroH_vcDvmKI.

### Ruling 9 — width 1

**Adopt a fully serial plan. Delete the fan-out contract, the join rule and both stubs.**

GO5 independence was never true; the second track adds no completeness and no rigor while raising
tokens, and **speed ranks last** (GO4a). The verified reuse rung means the 3.0-unit size that
carried the width argument was overstated anyway.

*Scope effect:* the ACP→plane edge becomes a real serial dependency **at no cost**. The SRE's
shared-NuGet-cache contention and cost-model findings become **non-load-bearing and are closed by
this ruling**, not by re-derivation.

*Conditions:* the ACP-client node records the reuse rung; the migration node records
`SqliteWatcherObservationStore:988-1030` as its template; planned-vs-actual carries a **measured**
duration (`audit-log.py start`, AL4a), never a modeled one.


## Archive entry 10 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/conductor-phase1-plan-approval.md; blob 0d0f0eba53d4ae9d2ad686978f60fe3ac2a52221; inclusive lines 79-92; block SHA-256 (base64url, no padding): msyWL-mH7BvqRUrWTXwVeC0od4VhoeYk48Hctq8dAUo.

### Ruling 10 — Conductor Surface deferred to Phase 1b

Spec §12 lists the surface in Phase 1's **ship** column, but the same row's **exit criterion names
no UI**, and no R1/R2/R4-core bullet requires a pane. **This is an Owner scope cut that EXTENDS the
spec, not a reading of it — marked plainly.**

*The E7 surface list is **NOT** suspended.* It is still written for Phase 1 with the UI row marked
**"deferred to 1b"** explicitly, and `verify-surface-ownership.py` still runs over the surfaces that
remain. **Frozen: no reviewer may later treat "deferred" as "not on the list".**

*Conditions:* (1) the exit run is launched through **real App-layer composition** — a test harness
that assembles the plane by hand **fails** it; (2) the Phase-1b entry note names the surface as its
first node and carries the E7 UI row forward.


## Archive entry 11 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/conductor-phase1-plan-approval.md; blob 0d0f0eba53d4ae9d2ad686978f60fe3ac2a52221; inclusive lines 93-98; block SHA-256 (base64url, no padding): abD_g_kLS4Nssl06QvOtFi_5ZIfOt9xM7WbDH0YiHYU.

### Ruling 11 — Ruling 5 amended

Keep the recorded SLO; **add a host-independent deterministic ordinal as the required assertion**;
attach the latency conditions to the ACP-client node as tests. See
`note-conductor-latency-slo-not-assertion` for the amendment in place.


## Archive entry 12 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/conductor-phase1-plan-approval.md; blob 0d0f0eba53d4ae9d2ad686978f60fe3ac2a52221; inclusive lines 141-158; block SHA-256 (base64url, no padding): Z-t_6Jl5sgQhIMpldDNX48pXAfMULrF4mwsbcJmBj88.

## Ruling 12 — the governed path passes `taskClass` explicitly

**Verified by the conductor and re-verified by the Owner:** `Leaderboard.cs:66-70` makes **only**
`Unclassified` and a null `Workspace` incomparable. So **`"audit-import"` is a comparable class** —
and it is a **parameter default** at `WatcherHost.cs:118`, acquired by omission. A governed episode
picking it up does **not** surface as unranked; it **silently ranks inside the wrong cohort**. DM's
*"a backfill never guesses"* means Phase 3 cannot repair it.

**Ruling:** the governed call site passes `taskClass` explicitly in Phase 1, and the integration
node asserts **neither episode's `TaskClass` came from a parameter default**. Retiring the default
still waits for Phase 3 — the observed path is untouched, so no existing episode moves.
*"Retiring the default may wait; passing the argument may not."*

**Condition:** the assertion **reads the stored `TaskClass`, not the call argument.**

**New Phase-3 finding, surfaced by the Owner:** `WatcherHost.cs:118` and `:146` carry **two
defaults for one concept** — one comparable (`"audit-import"`), one not (`Unclassified`).


## Archive entry 13 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/conductor-phase1-plan-approval.md; blob 0d0f0eba53d4ae9d2ad686978f60fe3ac2a52221; inclusive lines 159-172; block SHA-256 (base64url, no padding): yQkYFimg2jw7WwnmRlBfxYr7Ae_dH1Fb3KnIBB64CkA.

## Ruling 13 — split the launcher from the Surface

Ruling 10 cut the Surface node wholesale. But that node was *"App wiring **+** single-lane
Conductor Surface"* — cutting it deletes **the only launcher in the graph**, making Ruling 10's own
condition (the exit run must use real App-layer composition) **unsatisfiable**.

**Ruling:** cut the Surface (pane render, `ui-craft-gate`, `verify-surface-ownership.py`, declared
owner — honestly gone). **Keep** the headless App-layer launch path. Floor row becomes **"9/9, UX &
Accessibility retired from Phase 1 by the surface deferral"** — a 10/10 claim would be contradicted
by the artifacts at close. **Amends Ruling 10; does not reverse it.**

**Condition:** the launch path is **the same composition root the Surface will later call** — no
test-owned wiring, no second entry point.


## Archive entry 14 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/conductor-phase1-plan-approval.md; blob 0d0f0eba53d4ae9d2ad686978f60fe3ac2a52221; inclusive lines 173-186; block SHA-256 (base64url, no padding): KkrVTs2peSfInt-940vTbIaMSudrzObvIlwhz8JpdIA.

## Ruling 14 — two deferrals were misfiled

- **"Phase 1b" is retired as a label.** It appears **nowhere** in spec §12 (grep: 0 matches), so it
  is an invented, ownerless container — the standard shape of debt that becomes permanent. Replaced
  by a named **re-entry trigger**: *"the first time a run must be watched by a human rather than
  read from the store,"* carried as a line in Planned-vs-actual.
- **The one-interface lane convergence is NOT debt.** Ruling 7 *decided against* `ILane`. Filing a
  decided non-goal as debt **invites a future session to build the thing Ruling 7 forbids**.
  Recorded as a **non-goal with a trigger** (`ObservedLaneBinding`, Phase 4). Non-goals and
  deferrals are now **separate sections** in the plan.
- The codex/copilot deferral is named **the gold standard**: N2's *"an unknown engine is refused,
  not defaulted"* means the deferral is **enforced by a test that goes red** the moment someone
  half-implements it, rather than remembered.


## Archive entry 15 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-a-ratification.md; blob 598ff11055d4498b3d83c043df1e9ad98a262ec4; inclusive lines 63-85; block SHA-256 (base64url, no padding): 7JNDBoQCe6QZ70kRqyK6q_AcHgpeKPx7_zXe29M3by8.

## Ruling 15 — the two type renames happen now

**Amended by Ruling 15a** (`note-addendum-a-ruling-15a-governed-episode`): `GovernedSession`'s
target is `GovernedEpisode`, not `GovernedLane` — `GovernedLane` was already the name of the
pre-existing episode+worktree composite in the same file/namespace, unseen when this ruling was
written. `GovernedLaneSource` below is unaffected.

`GovernedSessionSource` → **`GovernedLaneSource`**, `GovernedSession` → ~~**`GovernedLane`**~~
**`GovernedEpisode`** (see amendment above),
**including the consumer** at `GovernedRunHost.cs:114`. The Watcher-side callee
(`IngestHost.OpenEpisode`, `agent_session_dim`) stays session-named until touched.

A3 defines Lane as *"one agent's participation in a run — ACP-governed or terminal-observed"*,
which is exactly what `GovernedSession` is. The boundary confusion is the one A3 explicitly
accepts, and it is **the same boundary whether the rename happens now or later — only cheaper
now.** v1.0's use of the old name in §6.2/§10/§11 is superseded by A3 and goes in the errata
note.

**Conditions:** the rename carries R14's lint/doc note — a comment at the `GovernedLane` →
`IngestHost` boundary stating the callee's "session" is the Watcher's lane-identity sense,
pending opportunistic migration. **`GovernedLane` must not grow an interface** — Ruling 7's
refusal of `ILane` is untouched because this is a concrete type.


## Archive entry 16 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-a-ratification.md; blob 598ff11055d4498b3d83c043df1e9ad98a262ec4; inclusive lines 86-105; block SHA-256 (base64url, no padding): pAkdiH2BfY0y8kKPPoukVtzcijRULXu1ugGiA-tHQFQ.

## Ruling 16 — Phase 1 re-opens; its Agent Plane close stands

The **E18 close stands unaltered** as the signed close of the *Agent Plane* delivery. **Phase 1
as a spec phase re-opens** under its amended exit evidence, and R13–R16 form a second delivery
under Phase 1, named by the spec's own words: **"Phase 1 — Session front door."**

*Rewriting the existing close to `Superseded` would make the audit trail say Phase 1 was never
`Completed` when its four clauses were, on evidence the Owner opened.* So the close gains **one
header line, not a rewrite.**

This is **not** the ownerless "Phase 1b" that Ruling 14 retired — the container is Phase 1,
which §12 owns. Ruling 14's re-entry trigger (*"the first time a run must be watched by a
human rather than read from the store"*) is now **fired** by the addendum and retired from
Planned-vs-actual.

**Condition:** the front-door slice gets **its own plan-approval ruling before its first code
node** — it is not authorised by this ruling alone. Ruling 13's condition carries verbatim: the
session document calls **the same composition root** `GovernedRunHost` uses. No second entry
point.


## Archive entry 17 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-a-ratification.md; blob 598ff11055d4498b3d83c043df1e9ad98a262ec4; inclusive lines 106-125; block SHA-256 (base64url, no padding): eAte3dd1a9vId0rZtcc8y1STJ7Sa0LMcvR4qurykA70.

## Ruling 17 — Phase 2 N0 continues; Phase 2 code waits

**N0 continues to close unchanged.** It holds no Phase 2 code — only the DC-115 control, the
curated docs and the profiler, all of which are Phase 1 debt. And the DC-115 control now
**also gates the front-door exit run**, which will be a scored governed run and must not be
scored in a linked worktree until the control exists.

**Phase 2 N1 and every later Phase 2 code node wait behind the front-door E18.**
`ConductorHost` and the session document both rewire the same composition root, so **the
coupling test fails and they do not run in parallel.**

**Order: N0 → rename node → front-door slice → Phase 2 N1.** No Phase 2 node is cut.

**Conditions:** N0 **absorbs nothing** from the addendum (CT22) — the rename lands after N0
closes, and N0's `/document` half is written against the current name and migrates as touched
code. If the front-door exit run roots in a clone rather than a linked worktree, **the DC-115
qualification is carried exactly as Phase 1 carried it, never silently.** A `Not Scored`
verdict under the linked-worktree shape remains an **EvaluatorIntegrity trip that goes to the
human.**


## Archive entry 18 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-a-ratification.md; blob 598ff11055d4498b3d83c043df1e9ad98a262ec4; inclusive lines 126-146; block SHA-256 (base64url, no padding): EZngIVWFsoGrGqavLJqmypH_XizZ3XL-6ABU77Rm924.

## Ruling 18 — the surface-kind collision, and a false premise in the addendum

The session document kind is **`"session-document"`**, never `"session"` — which would sit one
letter from the existing `"sessions"` and is a defect signature.

**`"sessions"` (the Watcher lane pane) stays untouched:** it is used as `restorableKinds` in
`WorkbenchShell.cs:366,635`, so renaming it is a **saved-layout migration, not a rename**, and
that is outside this change order. A re-entry trigger is recorded instead.

**A5's premise is contradicted by main.** It states the surface "is already WebView2 + React".
WebView2 hosting exists; **React and CodeMirror do not** — no `package.json` in the repo names
either. **R15 therefore carries a new web dependency, not a reuse**, which is why (b) and (c)
above exist.

**Under-specified, to be resolved at front-door plan approval rather than invented now:**
R13's inline engine-native login is provable only against `claude-code` in Phase 1 (codex and
copilot are refused by N2's own test) — *state that in the exit evidence; do not stub two
engines* · A2's "accumulates blocks over days" is R13's draft/mode/layout restore only, not
console history, because there is no run log · A6's canvas split is proven with **Console
beside Terminal**, the only two modes with content.


## Archive entry 19 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/front-door-council-rulings.md; blob 9c193babd5e8de0d45de78e57a358327f49c5a73; inclusive lines 41-58; block SHA-256 (base64url, no padding): a3X42ysceE63wSLTQwsRZH6HbOhHSWg6JxSSuQ4fg84.

## Ruling 19 — the sheet carries only fields the run consumes

**Cut** routing mode, autonomy, default policy and per-session MCP selection.
**Add `TaskClass`** (required, **no default**) and show the derived `Lease`.

`GovernedRunRequest.cs` — the one composition root Ruling 13 forbids bypassing — takes **none**
of the four cut fields, and **requires** `TaskClass` and `Lease`. Its own comment: *"Required: a
defaulted class ranks in the wrong cohort."* **That is DC-110**, which this programme registered.
A hidden `TaskClass` default would make the exit run `IsComparable == false` on its own.

Zero `autonomy` hits in `src/`; no `RoutingMode` or `*Policy` type; one MCP server, auto-ensured
per workspace at `WorkbenchShell.cs:2565`, never selected per session. Routing modes are R9,
Phase 3.

**Marked plainly as extending A4.3, not reading it** — the addendum listed fields the run cannot
consume. Re-entry triggers: routing mode → R9 lands; autonomy/policy → the spawn contract carries
them; MCP toggle → a second MCP server exists.


## Archive entry 20 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/front-door-council-rulings.md; blob 9c193babd5e8de0d45de78e57a358327f49c5a73; inclusive lines 59-70; block SHA-256 (base64url, no padding): fIFVA5FiI-wXHNx4V_l8IP6qU5AfTBOy2LXiJLU9nME.

## Ruling 20 — login remediation leaves the sheet

Keep the per-account **health display** (`ready` / `needs-login` / `quota-degraded`). Move
remediation to a **"Sign in" action** launching the engine-native flow (**claude-code only**) that
re-probes on return, under a `simplify:` marker.

Ruling 18 required the login *provable against claude-code*; it did not require an in-modal auth
subsystem, and A4.3 says **one screen, not a wizard**. No auth code exists in `src/`;
`NeedsLogin` is only an `AccountHealth` value meaning *absent*.

**Not cut:** toggling a `needs-login` engine is still **refused for routing**.


## Archive entry 21 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/front-door-council-rulings.md; blob 9c193babd5e8de0d45de78e57a358327f49c5a73; inclusive lines 71-76; block SHA-256 (base64url, no padding): WUvFNvjoeiT6eNPDjB8M4YqZPC9iVhEg2dHpn31qlqA.

## Ruling 21 — the canvas split is IN

Proven as **Console beside Terminal**, with a clause and a red-first oracle in the merged node.
Ruling 18 deferred it *to this plan* with the proof shape already stated. **A deferral pointing at
this document that then resolves nothing is a vanish, not a cut.**


## Archive entry 22 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/front-door-council-rulings.md; blob 9c193babd5e8de0d45de78e57a358327f49c5a73; inclusive lines 77-91; block SHA-256 (base64url, no padding): CipO9Z5bLN_HCES1NUSnT6mLo9-ov34IMnYmcuExsxA.

## Ruling 22 — descriptor lists, not registries, and not switch arms either

Condition (a) does **not** require a registry type. Register the two modes and two picker sources
as **data** — a descriptor list consumed by `SurfaceContentFactory` and the picker.

(a)'s operative words are *"data-driven registrations, **never a hard-coded five-tab strip with
placeholders**"* — the target is placeholders, not the absence of a registry class. An abstraction
with two implementers is what Rulings 7 (`ILane`) and 15 (concrete `GovernedLane`) already cut.
**But a `switch` arm is not data-driven either** — the mode set must be a value a later phase
appends to **without editing the factory**.

Clause: *"adding a mode is adding a row, not a switch arm — fails if a placeholder tab exists or a
new mode requires editing the factory."* Upgrade trigger: a third registrant outside the App
assembly.


## Archive entry 23 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/front-door-council-rulings.md; blob 9c193babd5e8de0d45de78e57a358327f49c5a73; inclusive lines 92-102; block SHA-256 (base64url, no padding): 2fIFMucQHFsZ_2N4u1W2jejAE4RZ8Zj5DUZ2ByHUZ2s.

## Ruling 23 — `session.json`, not `session.yaml`

**No `.csproj` references a YAML package** (verified, zero matches) while `System.Text.Json` is in
use in 38 files, and the sibling artifact in the same tree is `.jsonl`. The addendum states **no
rationale** for YAML, so there is no human-editability argument to clear a new dependency against
the ladder. `providers.yaml` is the precedent in the *other* direction — the spec names it and
`ProviderRegistry.cs:87` leaves parsing to a caller that does not exist.

Recorded as an **A3 erratum**, marked as extending the addendum. Re-entry trigger: the operator
asks to hand-edit session config and JSON proves hostile in practice.


## Archive entry 24 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/front-door-council-rulings.md; blob 9c193babd5e8de0d45de78e57a358327f49c5a73; inclusive lines 103-116; block SHA-256 (base64url, no padding): QLCt0qRT4CoVgiFWHEqRM01IVBagzWvw_TmRBab8Yeo.

## Ruling 24 — CodeMirror as a vendored, hash-pinned bundle, after trimming

Cut `@codemirror/language-data` **first**, re-measure, **then** execute option (c).
*"I do not rule on inputs one reviewer has shown to be wrong."*

**The trim was executed and reported:** packages **52 → 26**, disk **11 MB → 7.5 MB**, import-map
entries **51 → 24**. Everything re-verified in headless jsdom *and* real Chromium; an unlisted-
language fence **observed** rendering as plain unstyled text.

**It did not change the ranking, and said so plainly:** the mandatory cost is untouched by package
count — `NavigateToString` cannot serve import-map ES modules at all — and the live map *still*
needed a hand-added transitive entry. **Option (c) stands.** Bundle committed at 508,337 bytes,
SHA-256 `ee3d19a4…`, hash independently recomputed against the committed bytes: **match**.


## Archive entry 25 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/front-door-council-rulings.md; blob 9c193babd5e8de0d45de78e57a358327f49c5a73; inclusive lines 117-132; block SHA-256 (base64url, no padding): mn2k3QJusCurp9lwuV8O52pWQ67bgtnrU4VN__IUcSA.

## Ruling 25 — F2/F3 merged; budget re-derived; nothing may vanish

**Merge F2 and F3** into one serial node. F2's exit (*"opens the document"*) consumes F3's output
(the `"session-document"` kind), and by the plan's own contention statement the split buys **zero**
parallelism while forcing a stub — HYG-A.

**Re-derive the verification half of the budget from N4/N7**, keeping N0 only as a ceiling
reference. N7's **23:1** verification-to-run ratio is the recurring shape.

**And the binding half:** the six uncut R13–R16 bullets the Test Architect named each get **a clause
and an oracle, or a fresh recorded cut with a reason. None may vanish.** F5 gains a `Fails if` line
and restores N7's **pre-committed oracle** plus the `terminalHostConstructions` **companion
falsifier**. *"One event cycle"* is rewritten as an **observable** (the permission overlay is raised
before the next event is dispatched), never a duration, so DC-107 does not trip. The ADR-0017
clause states an oracle that **detects disposal** — `Assert.Same` passes on a disposed instance and
therefore cannot.

## Archive entry 26 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-b-ratification.md; blob 0e9518d38d860f3649c5fff1a19cdc61738773ad; inclusive lines 43-76; block SHA-256 (base64url, no padding): P790CpEtSf9ofa5JPy7RfbTp0TxAfoLjgJUwk-fmOu4.

## Ruling 26 — ratified, with four cuts

**R18** (schema + validator + deterministic compiler + built-in catalog + precedence + tooltip
rendering) and **R19** (Free-form default, S1 guard, picker → validated form, per-block shape,
badges) are **admitted** to the front-door slice.

**Four cuts, each marked as extending the spec:**

| # | Cut | Why |
| --- | --- | --- |
| i | Catalog sources ship **built-in + workspace only** | The **pack** source's lifecycle *is* R22's "`/updatepack` catalog change notice". Precedence `personal > workspace > pack > built-in` is **fixed in the contract now**, so later registration is data, not renegotiation |
| ii | The Templates **catalog canvas view** is R22 | Addendum A cut 1 (Console + Terminal only) stands |
| iii | The sheet's **"Start from template" row** is cut | One picker entry point (composer header) in Phase 1; the sheet row creates a **back-edge from F4 to F2** |
| iv | free-form→template preserves content by **per-shape draft retention**, not transformation | B6 already says drafts persist per shape, per block. **The transform is R20.** This resolves B's own internal collision |

**Conditions:**
- **(a)** Ruling 16 stands — **this is not plan approval.** The revised plan must fold R18/R19, the
  ten Test-Architect Blockers, seven Simplifier Majors, C1–C8, **and file Rulings 19–25** before
  submission.
- **(b) One definition of goal-block validity.** The goal-block send gate calls
  `SpawnContract.Validate`; a test asserts the generic form engine's required-field errors and
  `SpawnContract.Validate` name **the same field set for every input**; `SpawnContractTests.cs`'s
  four tests stay **byte-unchanged**.
- **(c)** The form's `fan_out_cap`/`budget` hints **must not read as enforced** — `GoalBlock.cs`'s
  remark carries through: **validated, not enforced**, in Phase 1.
- **(d)** React stays refused; the form engine is one surface inside the composer and is **not** the
  re-entry trigger. If the conductor believes otherwise, it returns with evidence.
- **(e)** A template that fails load surfaces as a **disabled picker entry carrying its error**,
  never silently dropped. (The catalog view R18 names for this is Phase 3.)
- **(f)** The block recipe records `template_id` + `version` + `values` in the composer's existing
  draft persistence; `RunLogStore` remains Phase 3.
- **(g) Recommended, not ruled:** the template spine (schema, validator, compiler, catalog — pure
  `AiDe.Core/Sessions`) is **its own T1 node, parallel with F0/F1, in its own worktree**.


## Archive entry 27 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-b-ratification.md; blob 0e9518d38d860f3649c5fff1a19cdc61738773ad; inclusive lines 77-93; block SHA-256 (base64url, no padding): VyViV23CRtuZHUlUOVVxEHiRguyE68zoudQtR7DjQkg.

## Ruling 27 — R21 deferred to Phase 3, beside R20

**Do not build an assist-provider concept, gate, or Settings surface in Phase 1.**

R21's only consumer is the assist call path, which is **R20, Phase 3**. A first-run gate on an
account that nothing in Phase 1 calls is the class Addendum A cut 1 refused — *"a tab with nothing
behind it is dead UI"*. And R21's §4.2 test — *"no assist path exists outside the subscription
engines"* — **proves nothing while no assist path exists at all.** R13's sheet already lists
accounts with live health, which is the whole of the gate Phase 1 can honestly demonstrate.

**Marked plainly as EXTENDING the spec** — B8 phases R21 to Phase 1 and this overrides it on the
no-consumer argument.

**Condition:** when R21 lands, the gate's naming must not collide with ACP's `session/new` (the A3
collision the reconciliation found *in code*), and the gate must be a **data-driven readiness read
of `ProviderRegistry` state**, not a second health model.


## Archive entry 28 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-b-ratification.md; blob 0e9518d38d860f3649c5fff1a19cdc61738773ad; inclusive lines 94-101; block SHA-256 (base64url, no padding): KAIM4XITVl5zbY_fHYSUgRhIWZTTvpene7esqCdIIL8.

## Ruling 28 — one config serialization

Moot for Phase 1 by Ruling 27. When the assist node lands, providers config takes **the same
serialization the session config actually landed in — one config format in the codebase, not two**
— and the spec's `.yaml` becomes an errata entry if that format is JSON.

*"'Meant to be hand-edited' does not buy a second parser."*


## Archive entry 29 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-b-ratification.md; blob 0e9518d38d860f3649c5fff1a19cdc61738773ad; inclusive lines 102-114; block SHA-256 (base64url, no padding): SN0QAMu90UvGiU_YZG8ylYSfDFtrPkGyCjgxSrhmcQM.

## Ruling 29 — create the pinned-contracts registry now

One small registry page — **id, version, home document, evolution rule per contract** — that
**links to `weave/1` and `loomkeeper/1` where they already live** and does not move or duplicate
them. Ships in the template-spine node.

**Because:** the `template-schema/1` validator ships in Phase 1 and **enforces a shape**; a
contract enforced in code with no documented shape is *a shape asserted from code*. B9 assumes the
home exists; the reconciliation verified it does not.

**Condition:** the declaration must say whether `min` and `tier_default` are **schema-1
constraints** or **preserved-unknown fields** — not leave it ambiguous.


## Archive entry 30 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-b-ratification.md; blob 0e9518d38d860f3649c5fff1a19cdc61738773ad; inclusive lines 115-128; block SHA-256 (base64url, no padding): cMH06lKi7adaVFrjfnLKixTyIEaNxNe51GsIqoYI4aM.

## Ruling 30 — transcribe the twelve, do not author them

`when_to_use` and `why` come **byte-for-byte from B4's columns**; fields from B4's core-fields
column; **a fixture test compares the built-in catalog against the transcription with each row
citing B4**. `launch` and `change-order` are **additionally checked field-by-field against the two
real prompts in the audit log** — they were derived from them, so "authored from imagination" is
avoidable by *evidence* rather than by care.

**Three deviations recorded:** (i) `goal-block`'s `why` drops the parenthetical re-base commentary
from the tooltip — it is spec commentary that means nothing to an end user — and keeps it as
template provenance; (ii) `ruling-request` uses the B3.1 excerpt verbatim for its body;
(iii) **all built-ins ship at `version: 1`** — B3.1's `version: 3` is illustrative, and *a v3 with
no v1 or v2 claims a history that was not observed*.


## Archive entry 31 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-b-ratification.md; blob 0e9518d38d860f3649c5fff1a19cdc61738773ad; inclusive lines 129-140; block SHA-256 (base64url, no padding): RmVC659bOMuyXwbapUeufkfwvxpmVyZUBAV88HXPx6Q.

## Ruling 31 — collision check

**No standing ruling is overturned.** The only collision is **Addendum B's own** — R19 routing a
switch direction through R20 — resolved by cut (iv).

Touch-points, each already a condition: cut 1 vs the catalog canvas view (deferred, R22) · cut 2 vs
conductor round-trips and the auto-applied `ruling-request` (Phase 2, needs `ConductorHost`) ·
cut 3 vs the block recipe (condition f) · React vs the form engine (condition d). Ruling 17's
ordering is unchanged, but **Phase 2 N1 now waits longer.**

**Condition:** Rulings 19–25 filed, then **the collision check is re-run against them** and any hit
reported **before plan approval**. *Their absence was the finding, not a clearance.*

## Archive entry 36 (new)

### Ruling 36 - canonical heading (new; source heading follows unchanged)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/front-door-ruling-36-yaml-guard-scope.md; blob d0ac447dece6e80862d8d3cbace14e4780c1b130; inclusive lines 43-63; block SHA-256 (base64url, no padding): NtiJrvVu_Lrxw9_ZG-fw-T6zl5Xn1iKl63bcbYBnGWw.

## The ruling

> **Rulings 23 and 35 do not conflict.** Ruling 23's subject is session config
> (`note-front-door-council-rulings`: *"`session.json`, not `session.yaml`"*). Ruling 35 explicitly
> carves itself out of it (`conductor-front-door.md`: *"Ruling 23's ladder argument does **not**
> transfer... Ruling 28 unchanged"*).
>
> **Narrow F0's guard to the session-config path.** Rewrite `CoreProject_TakesNoYamlDependency` as
> a source scan of `SessionConfig.cs` and `SessionConfigStore.cs`, in the same shape as the
> existing `RunLogFile` scan in that file, renamed to say what it now proves. **Nothing else.**
> Test count stays 2037; no test is deleted.
>
> **Refused:** an allow-list inside the repo-wide guard (*an allow-list that grows is how a guard
> stops meaning anything*), and splitting YamlDotNet into its own project (*real cost, no benefit —
> the collision is a test's scope, not a layering problem*).

Verified on evidence rather than expectation: `Yaml` appears under `src/AiDe.Core/Sessions/` in
exactly two files, `TemplateSchema.cs` and `TemplateFrontmatterReader.cs`. `SessionConfig.cs` and
`SessionConfigStore.cs` are clean, **so the narrowed guard is green today because of what the code
is, not because of what it is expected to be.**


## Archive entry 38 (new)

### Ruling 38 - canonical heading (new; source heading follows unchanged)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/front-door-ruling-38-run-log-guard-scope.md; blob 3dc087d89a258dbd29b4faff16859bc0debb731c; inclusive lines 59-90; block SHA-256 (base64url, no padding): fNHA6qTTeNkB07MeCbz8XdE_o7g-H7xYe1yJb9pac1o.

## The ruling — option (b), widen before F2

The conductor offered (a) declare the residual and brief F2, or (b) widen first and delay F2. Ruled
**(b)**, on one line:

> **A brief is not a control.**

Cost is one small red-first node; the guard passes on today's tree — verified, not assumed: a grep
of `src/**/*.cs` shows **zero** use sites of `RunLogFile`, `RunsDirectory` or `RunsDirectoryName`
outside their declarations in `SessionPaths.cs`.

### Scope of the widened guard

| | |
| --- | --- |
| **Root** | `src/`, **recursive**, `*.cs` |
| **Tokens** | `RunLogFile` \| `RunsDirectory` \| `RunsDirectoryName` |
| **Allowlist** | `{ SessionPaths.cs }`, as a **named constant** |
| **Not scanned** | `tests/` — tests legitimately reference these (`SessionConfigStoreTests.cs:145-146`) |
| **Extension, not deletion** | Phase 3 adds `RunLogStore.cs` to the allowlist **citing its ruling**. *A guard that must be deleted to make progress is one people delete.* |
| **Doc comment** | states scanned root, recursion, token set and allowlist **verbatim** — the repo's own practice at `defect-classes.md:1788` |

### Declared residual, and its cover

A **hard-coded `"runs"` literal** bypasses any token scan. This is **not chased statically**. It is
covered **dynamically, by F2**: for each App surface F2 builds, exercise it and then assert
`SessionPaths.RunsDirectory(...)` **does not exist** — the App-layer twin of
`Lifecycle_NeverWritesUnderTheReservedRunsDirectory`.

> **That is a control F2 writes, not a sentence F2 is told.** F2's brief cites this ruling as a
> **test obligation**, not a caution. Recorded in the plan under F2, not only here.


## Archive entry 41 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/front-door-rulings-41-42.md; blob 9b7961429c4bebbda1f9b7ba3eba34f7d14a1fb0; inclusive lines 33-70; block SHA-256 (base64url, no padding): rUtlGYGjZXKCwkeYxXKcdgwuayEU1xN6oapA2drnv9I.

## Ruling 41 — the placement was a false dichotomy, and the conductor walked into it

**The apparent conflict:** Addendum A §10 places the session ViewModels in `AiDe.Core/Presentation/`.
F0's `tools/verify-r14b2-session-naming.py` fails any **new** type under `src/` whose name contains
"session" unless its path carries a `Sessions/` segment. So §10's location appeared to be forbidden
by a control this slice had itself shipped, and the conductor put it up as *"accept the deviation,
or move and amend the lint"*.

**Neither.** The Owner read the lint:

> Its only test is `"/Sessions/" in path` (`verify-r14b2-session-naming.py:59,138`), so
> **`AiDe.Core/Presentation/Sessions/` satisfies both §10 and the lint with no amendment.**

**Ruled:** the two §10-named types move to `src/AiDe.Core/Presentation/Sessions/`; the WPF surfaces
stay in `src/AiDe.App/Workbench/Sessions/`. No erratum. No lint amendment.

**The conductor's objection was also wrong on the facts.** It argued that moving would "split the
session surfaces across two projects" and bend the MVVM seam. The Owner verified the opposite:
`WatcherSessionsPaneViewModel` already lives in Core/Presentation with its surface in App, and both
of F2's types are already WPF-free (`System.*` and `AiDe.Core.*` only). **That split *is* the
convention.** Ruling 38's controls sit on the surfaces, which stay in App either way.

### A second deviation, unreported, and the conductor propagated it

> You wrote *"the ViewModels"*; the files on the branch are **`NewSessionSheetModel`** and
> **`SessionDocumentModel`**. **Neither §10 name exists anywhere in `src/`.**

§10 names them `NewSessionSheetViewModel` and `SessionDocumentViewModel`. The conductor took F2's
naming into a ruling request without opening the files — **DC-116 again**, and the reason the
ratification note's E7 surface list currently names a type that does not exist. The rename is part
of the move.

**Conditions:** (1) the r14b2 lint, the other nine gates and both suites re-run green on the merged
tree, no count lowered; (2) the ratification note's E7 surface list resolves to a **real** type name
after the move; (3) the placement rule — *"§10 Presentation types with 'session' in the name live at
`Presentation/Sessions/`"* — is written into `session-contracts.md` §2, so the next node does not
re-derive it.


## Archive entry 42 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/front-door-rulings-41-42.md; blob 9b7961429c4bebbda1f9b7ba3eba34f7d14a1fb0; inclusive lines 71-102; block SHA-256 (base64url, no padding): gD2HJszM0rYI7JEt6ErVxUDeRNe3d95WMbIzZKak90A.

## Ruling 42 — the sheet carries no lease

R19 says *"`Lease` is derived and displayed"*. At **sheet** time there is nothing to derive **from**:
the lease belongs to the **goal block** (spec §14.3), which is **F4's**. F2 built it as the whole
bound workspace, `["**"]`, under a `simplify:` marker — and then said so, volunteering that showing
*"not derivable until a goal block exists"* would be a better statement.

**The Owner went further than F2's alternative, and the reason is the point:**

> This is **worse than a weak display.** `NewSessionResult(Config, TaskClass, Lease,
> RoutableBackends)` carries a **live** `Lease(["**"])` out of the sheet, and `GovernedRunRequest`
> *requires* a lease — so the first downstream node that wires sheet-to-run hands the exit run a
> lease that never seams, which is exactly the case `LeaseAndSeams.cs:22-24` refuses:
> *"covers everything … looks like it is working."*
>
> **A `simplify:` whose stated ceiling is "the seam control does not discriminate" is not a bounded
> shortcut; it is a disabled control marked as one.**

**Ruled:** delete `NewSessionSheetModel.Lease` **and** the `Lease` member of `NewSessionResult` —
gone, not defaulted, so no downstream node can pick up a lease that never seams. The sheet displays
`Lease: not derivable until a goal block exists`.

**Marked plainly as EXTENDING Ruling 19, not reading it:** R19's purpose was that a lease is never
operator-typed. At sheet time there is no input to derive from, so **the honest display is its
absence.** Phase 1 exit evidence is unchanged — the exit run's lease comes from the goal block.

**Conditions:** (1) a test that `NewSessionResult` exposes **no** lease and the sheet renders that
sentence; (2) the plan's F4 section gains *"Fails if: a `GovernedRunRequest` is built with a lease
of `["**"]` or with no lease; the lease is the goal block's `lease.exclusive` (spec §14.3)"*,
red-first when F4 starts — **done, recorded in the plan under F4**; (3) the `simplify:` marker is
deleted **with** the property, not left describing code that no longer exists (HYG-A).


## Archive entry 43 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/front-door-rulings-43-44.md; blob edae00b8fb82f523829077fda9c0223978eeb8ed; inclusive lines 61-81; block SHA-256 (base64url, no padding): _vLBaXvvvDAjEG9gwnAL_3MOZegVuI0nyguWFitnRx0.

## Ruling 43 — the attachment caps

**32 KiB per file · 128 KiB per send · 5 files per send.** Each a **named constant** with its own
red-first test. The fence header names the source file **and its byte count**.

> **Because:** the only Phase-1 control is a human reading the compiled text, so **the cap must
> bound what a human can actually read, not what a file can hold.** 32 KiB is roughly 800 lines of
> source, and this repository's larger files (`GovernedRunHost.cs`, `GoalBlock.cs`) are ~300 lines /
> ~14 KB, so real files fit. 64 KiB is ~1,600 lines, **which is scrolled past, not read.**

**Confidence: Inferred, with the gap named** — *"no measurement exists of how much compiled text the
operator reads before skimming; the model is 'lines a human reads in one sitting'."* Rather than
hide that, the ruling closes it:

**Condition:** the `metrics` kind records **per-send attachment count and bytes on the normal path**,
so the numbers are **revisited on data at Phase 2 instead of re-argued**. Over-cap is a **refusal
naming the file and its size**, never truncation. **No config knob** — nobody asked for one.

The byte count in the fence header is the one addition to Security's draft, and its reason is
one line: *"it is what makes the human's read informed."*


## Archive entry 44 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/front-door-rulings-43-44.md; blob edae00b8fb82f523829077fda9c0223978eeb8ed; inclusive lines 82-129; block SHA-256 (base64url, no padding): p7cLBHodAn3PK9vFXgGvg-R60p8H0AErzHGylAngEak.

## Ruling 44 — the Phase-1 posture accepted, its description corrected, its acceptance given an expiry

**Accepted as an Owner residual, NOT a floor trip.**

> **Because:** this is **the spec's own Phase-1 posture**, not a gap the code invented — §14.3's
> example policy is `edits: worktree-only, shell: allow`, and §4.4 places human permission answers
> in the conductor's shared queue, which is Phase 2 by the roadmap. **Security holds the floor, was
> convened specifically for this, and chose deferral over veto.** What tipped it: the injected
> content in F4 is content **the human personally chose** — a paste or a picked file — and **C15
> guarantees nothing reaches the prompt that the human did not see in the compiled view.**

### Condition (1) — the containment sentence overstated it, and that is the important part

Security wrote, and the conductor transcribed into the plan:

> *"Phase-1 containment is therefore the worktree plus one human read, and nothing else."*

**Verified false, in the direction that matters.** The ACP session's cwd **is** the worktree
(`GovernedRunHost.cs:117-119`), but `Decide` bounds **only edit kinds** by lease and worktree
(`:285-313`). **For a shell call the worktree is a starting directory, not a boundary** — `cd ..`,
absolute paths, network and push are all reachable, and **the spec's own `network: deny, push: deny`
is not implemented anywhere in `Decide`.**

The plan now reads: *"Phase-1 containment **for edits** is the lease inside the worktree; **for every
other tool kind it is one human read, and nothing else.**"*

This is a **third-order correction** — Security wrote the paragraph, the conductor transcribed it,
and the Owner caught it by opening `Decide`. Three reviewers, and the sentence was still wrong until
someone read the function it described.

### Condition (2) — the acceptance is not open-ended

> **The acceptance is VOID, and human Allow/Deny plus policy bounds on non-edit kinds become a
> BLOCKING PRECONDITION, the moment ANY text reaches the prompt that the human did not personally
> read in the compiled view.**

That means: conductor-drafted replies (Phase 2), mention or template **expansion** (R20),
graph-query results, or any assist. **Phase 2 cannot start those nodes without it.** Recorded in the
plan's Deferred list, and required in F4's Proof Pack residual entry.

**The assumption that carries the ruling, stated so it can be falsified:** *"Inferred that this is a
single-operator desktop app whose only user is the one doing the reading — **if that assumption is
wrong, this is a Security floor question and goes to the human.**"*

### Condition (3)
F4's Proof Pack entry records this residual under **this ruling's title**, not as a Security
finding. It is an accepted decision, not an outstanding defect.


## Archive entry 45 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/front-door-rulings-45-48.md; blob b8dcd35cc1496b5037ca78151f09fa528d4c017d; inclusive lines 54-85; block SHA-256 (base64url, no padding): nGe0fj-gfQriExB-R53VgL2HDBbLfSVro-MBkNCrZEc.

## Ruling 45 — Terminal leaves Phase 1's built-in canvas modes; Console-only strip

**Operator feedback, verbatim:** *"a session should not have a terminal here - a session output is in
a console - dispatching to an active CLI session should be a fallback experience and to an active
terminal in the tool already not here"*.

**Ruling.** Drop Terminal from Phase 1's `BuiltIn` rows. Console is the only built-in mode until
observed-lane binding exists. **This is a Phase-1 registration cut — not a spec change and not a
default change.**

**Reasoning.** Ruling 21 is, in full, *"the canvas split is IN"*; it says nothing about a terminal.
The mode set is governed by **Ruling 22**, which requires modes to be data rows a later phase
appends. Addendum A §A6.1 defines Terminal as *"Observed lanes' live terminals for this session"* —
but `CanvasModeCatalog.cs:64-65` constructs a **new `TerminalSurface` per session**, which is not
what A6.1 specifies, and the ratified Phase-1 goal block reads *"with zero terminal hosting"*. The
ratification note already cut Artifacts, Profiler and Board on the rule *"a tab with nothing behind
it is dead UI"*; the same rule reaches the row that was left in. The operator's *"dispatch to an
active CLI is a fallback"* **is already the spec** — transfer-to-terminal survives as the
observed-lane path via the target selector — so that half changes nothing.

**Constrains.** `BuiltIn` = Console; split-control visibility binds to `CanvasModeCatalog.All.Count`;
Ruling 22's clause is re-proven with a test-registered mode; **Ruling 21 stands**.

**Explicitly does not touch.** Addendum A's text, ADR-0017, `TerminalSurface`, `Dispatch/`,
`Terminal/`, File → New Terminal Session (a spec invariant), or the Console default. Terminal
re-registers as a row — showing *existing observed lanes*, per A6.1 — in the phase that binds
observed lanes to a session.

**Confidence:** Verified.

---


## Archive entry 46 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/front-door-rulings-45-48.md; blob b8dcd35cc1496b5037ca78151f09fa528d4c017d; inclusive lines 86-108; block SHA-256 (base64url, no padding): Irqde92bOuKDAh8WmTRnuCA6p8mqUMGoWXZMA46n3gA.

## Ruling 46 — Every EDGE in a slice's surface list is assigned to a node (retroactive filing)

**Filed retroactively.** This number was already cited as authority by DC-130's control and by node
F4b's audit entry before any note existed. It is recorded here as it has been applied, not
re-litigated.

**Ruling.** A slice's E7 surface list assigns every **edge** to a node, not only every surface, and
**plan review fails when an edge is unowned**. The cheap form: for each pair of adjacent nodes,
write *"A's output reaches B by ___, owned by ___"*. If the blank cannot be filled with a node id,
the plan is incomplete — whether or not every node is.

**Why it was needed.** DC-130: F4 built a composer that constructed a real request and returned it to
a discarding caller; F2 built a lane reading a channel that was already drained exclusively
elsewhere. Both nodes discharged every clause they were given. Nothing in the product launched a run
from the UI at all, and the gap was found by the exit-evidence node writing an oracle for a clause
that turned out to be unsatisfiable. **A clause saying "the request is constructed" and a clause
saying "the lane renders events" do not, between them, say "the request starts a run."**

**Confidence:** Verified (the instance); the control's sufficiency is Inferred — no plan in this
repository carried an edge-ownership list before this slice.

---


## Archive entry 47 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/front-door-rulings-45-48.md; blob b8dcd35cc1496b5037ca78151f09fa528d4c017d; inclusive lines 109-167; block SHA-256 (base64url, no padding): BLCDxNUY8xYpoIfV6lzuJRmiREjwwGqIRNV8-z01yuA.

## Ruling 47 — New Session maximizes its document via the existing `maximized` dock state

*(The Owner allocated this 46; renumbered per the table above.)*

**Ruling.** **Ratify** maximize-on-create, reopen-does-not-maximize — **on one condition**: it gets
its own red-first oracle before merge.

**Reasoning.** `DESIGN.md:157` already defines the state, and `StackState.Maximized` /
`workbench.maximizePane` are pre-existing and tested (`WorkbenchLayoutTests.cs:285-311`,
`WorkbenchControllerTests.cs:171-180`), so **no concept and no ADR is reopened**. The refusal path is
announced rather than swallowed (`MainWindow.xaml.cs:363-365`). The design review itself proposed
exactly this resolution and flagged that it *"needs an Owner nod before U2 builds it"* —
**U2 built ahead of the nod, which is a process breach, not a silent reinterpretation.**

**The gap that makes the condition non-negotiable:** no test in `tests/` exercises
`NewSession → Maximized` or `Reopen → not maximized`. The only maximize tests cover the command path,
so **this product behaviour currently has no oracle at all**.

**Conditions.**

1. One App-level test: creating a session leaves its stack in `StackState.Maximized`; reopening an
   existing session leaves the arrangement unchanged.
2. Register the defect class *a node executes a design-review recommendation that was marked as
   needing a ruling*, with the control being that a review's **"needs an Owner nod"** phrase becomes
   a **plan floor node**, not prose.

### CORRECTION, 2026-09-11 — this ruling's premise does not hold for the running path

**The ruling's reasoning cited coverage that does not cover the product.** It said
`StackState.Maximized` and `workbench.maximizePane` are *"pre-existing and tested"*, naming
`WorkbenchLayoutTests.cs:285-311` and `WorkbenchControllerTests.cs:171-180`. Node U2 opened them:
both construct **`new LayoutService()`**, the tree service. The shell constructs
**`new ZoneBackedLayoutService()`** (`WorkbenchShell.cs:113`), whose projection builds every stack
at the default `Docked` and hands `Layout` an **always-empty** maximize memo
(`ZonesToTree.cs:67` — `ImmutableDictionary<string, StackState>.Empty`). **`StackState` does not
round-trip, so `Maximized` is unobservable in this product.**

Swept: **66 tests construct the tree service, 8 construct the one the shell runs.**

**The ruling itself stands** — maximize-on-create is still ratified, and the behaviour still
arrives, because `ZoneLayoutService.Maximize` really does minimise siblings and `ZonesToTree`
renders that by omitting a collapsed zone. What was wrong was the *evidence* the ruling rested on,
which I supplied. The condition saved it: demanding a red-first oracle is what exposed the premise,
because the obvious assertion went red against a stub and **stayed red against the real body**. The
shipped oracle observes the effect `DESIGN.md` promises rather than the unobservable state.

Registered as **DC-135**. The lesson for every future ruling: *"pre-existing and tested"* must name
**which implementation** the coverage constructs, or it ratifies a property of code that does not
ship.

**Constrains.** Admits maximize-on-create as the delivery of feedback item 3's *"full window"*
request. Freezes `ShellViewMode` at two values. Cuts any *"third shell mode"* reading.

**Explicitly does not touch.** ADR-0017, A4.4.

**Confidence:** Verified.

---


## Archive entry 48 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/front-door-rulings-45-48.md; blob b8dcd35cc1496b5037ca78151f09fa528d4c017d; inclusive lines 168-230; block SHA-256 (base64url, no padding): OFO2Iok6xDHkdOR_3W2NhLEikJbRF5mRnvxD0_THrVg.

## Ruling 48 — Craft gate reads committed source only; fail-on-Major scoped to the artifact under review

*(The Owner allocated this 47; renumbered per the table above.)*

**Ruling.** Fix the **corpus** first — pin targets to committed source paths. **Then** flip to
fail-on-Major **scoped to the artifact under review**, landed at the wave-2 join as a
conductor-owned commit. Not all of `docs/mockups`, and not inside a node branch.

**Reasoning.** `ui-craft-gate.py` hands targets straight to the detector with **no `bin`/`obj`
exclusion** (`:125`, `:290`), so a `src/AiDe.App` scan reads the git-ignored `bin/Debug` and
`bin/Release` copies. **The corpus is build-state-dependent.** But the consequence is smaller than
the conductor published: `src/AiDe.App/Web/composer.html` carries the same hex literals as its
`bin/Debug` copy — **19 and 19, re-measured** — so a clean checkout still finds them. **The defect is
duplication and staleness, not a phantom corpus**, and the node's claim that *every one of the 51*
came from `bin/Debug` **cannot be right as stated** while `Web/` is in the same walk. That count is
**Flagged until re-run on `src/AiDe.App/Web` alone**.

On the threshold: `ui-craft.yml` scans only `docs/mockups` and `DESIGN.md` and **declares itself
advisory in its own header**, so AGENTS.md's *"gate CI on it"* floor is **unmet, not falsified**.
`--gate` can fire only on Blocker (`:314`) and none exist. **Gating all of `docs/mockups` on Majors
would go permanently red on 66 findings the workflow header says are deliberate DX17 dense-meta
text — and the next step would be muting, which is worse than advisory.** The new artifact measured
**0 Majors**, so a Major gate *there* has discriminating power and costs nothing.

**Admits.** A `--fail-on <severity>` option in `ui-craft-gate.py`; a second CI step gating
`docs/mockups/session-front-door.html` + `DESIGN.md` at Major; an **advisory** scan of
`src/AiDe.App/Web` — committed source, **never `src/AiDe.App`**.

**Defers.** Major-gating `src/AiDe.App/Web` until the composer HTML is tokenized. Major-gating the
legacy IDE mockups until `docs/reviews/ui-mockups-craft-gate.md` dispositions them.

**Cuts.** Any new exclusion machinery — **the explicit path is the fix**.

**Conditions.**

1. The corpus fix lands **before or with** the threshold flip, never after.
2. `src/AiDe.App/Web` is re-measured alone and reported with paths; **the 51 is not carried forward**.
3. The workflow header's *"advisory"* sentence is rewritten to name what is gated and what is not.
4. Register the defect class: a gate whose target directory includes generated output. *(Filed as the
   2026-09-11 recurrence of **DC-006**.)*

**Confidence:** Verified on the script, the workflow and the corpus. The **13-vs-66 Majors discrepancy remains NOT RECONCILED** rather than resolved — the scopes were never compared.

### Condition 2, discharged 2026-09-11 — and the arithmetic is exact

Re-measured with `--json`, per target, over committed source:

| Target | Findings | Severity | From build output |
| --- | ---: | --- | ---: |
| `docs/mockups/session-front-door.html` | 5 | all Minor | 0 |
| `DESIGN.md` | 0 | — | 0 |
| **`src/AiDe.App/Web`** (committed source alone) | **17** | **all Major** | **0** |

**51 = 17 × 3** — the source file, its `bin/Debug` copy and its `bin/Release` copy. So the node's attribution was wrong in the way the Owner said (the findings are not *from* `bin/`), and right about the magnitude for a reason nobody had stated: **every finding was reported three times**. All 17 are real and live in committed source. The 51 is not carried forward.

### A deviation from this ruling's STATED MECHANISM, recorded rather than taken quietly

The ruling admits *"a `--fail-on <severity>` option in `ui-craft-gate.py`"*. **That was not built.** `ui-craft-gate.py` lives in `docs/ai-forward-pack/`, whose entire file history is pack-revision commits; `pack-apply.py` three-way-merges repo-local deviations and, **on conflict, parks the incoming text under `docs/ai-forward-pack/conflicts/`** for manual reconciliation. A threshold this repository's CI depends on should not live where a future pack update can send it to a conflicts directory.

Instead: **`tools/verify-ui-craft-floor.py`**, a repo-owned wrapper — the shape `tools/regenerate-derived.py` and `tools/verify-derived-views.py` already use for pack scripts. It invokes the pack script with `--json` and applies the threshold itself. **The ruling's substance is unchanged** — corpus pinned to committed source first, threshold scoped to the artifact under review — and it asserts two things the pack script cannot: a gated target under a build-output directory is **refused outright** rather than filtered (a gate that silently drops part of its corpus is the defect one level down), and an empty corpus is refused (CD9). Wired into the **every-push** ring, not the weekly one, because a floor that runs weekly is not a merge gate.

---


## Archive entry 49 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/front-door-ruling-49.md; blob ad234ad3e9583883c749d93279ce1146fa56e79b; inclusive lines 28-59; block SHA-256 (base64url, no padding): rs4oDiJRaIoWLUGH0kt1NE65HaB2-wWPJoi1UL0E288.

## Ruling 49 — the exit run is triggered by the operator's own `File → New Session` gesture, and no headless entry point is built

**Context.** Both operator-owned preconditions ahead of the F5 exit run were answered: the
provider file (`~/.aide/providers.json`) exists and was verified rather than trusted — one
`anthropic` account, label `max`, `engines.claude-code.model = claude-sonnet-5`, the adapter
install root resolves, and the pinned engine version matches. The account's health is
`quota-degraded`, which **binds** by `AccountHealth.QuotaDegraded`'s own words — *"Under quota
pressure — a signal, not an absence. A lane still binds, and carries the pressure."* Only
`NeedsLogin` is refused (`ProviderRegistry.cs:178`), so a quota refusal, if one comes, comes from
the API rather than from the binding, and is the recorded result, not grounds to re-run
(re-running until it passes would be DC-127 aimed at the exit evidence itself).

**A headless entry was proposed to substitute for the gesture. It was refused**, on reasoning
from the plan's own text rather than from preference:

| Branch | Why it fails |
| --- | --- |
| Headless entry stamps `main-menu.new-session` | Falsifies clause 1's meaning — *"origin set **only** on the `Ctrl+N` / `MainMenuBuilder` command path"* (`conductor-front-door.md:811-814`) — and makes the front-door proof harness-producible. **That is the "asserted-about" failure N7 was blocked for. Refused outright, not available for approval** |
| Headless entry stamps some other origin | Fails the oracle: `FRONT_DOOR_ORIGIN` is checked at line 112 against line 44, and clause 0 forbids widening it |
| Run anyway, report clause 1 partial | Clause 1 is one of the six that *"Fails if any of 1–6 is absent"* (`:831-832`). **A failed exit wearing a partial-pass headline**, not "not recorded, never zero" |

**Clause 5 says the same thing from another angle** (`:820-821`): *"no second entry point (Ruling
13), asserted by a ledger counting roots."* The headless entry would not have tripped that ledger
— it would have reached the one composition root — but the hands are the plan's **intended**
trigger rather than an accident of its wording.

**The control that would not have caught this.** `ExactlyOneSiteInSrcCanStampTheFrontDoorOrigin`
checks who *names* `SessionOrigins.MainMenuNewSession`. A headless entry driving
`NewSessionSheetViewModel.Create()` names nothing, so **the guard would have stayed green while
the claim it protects became false.** The allowlist stays at two entries and its comment now
carries Ruling 49's answer.


## Archive entry 50 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 54-81; block SHA-256 (base64url, no padding): 5C0HE1JlsuWIX4jSlAV0lOk4h9PC0POxgTh1rH3Svcc.

## Ruling 50 — Vocabulary: the concept is a *Perspective*; "canvas mode" and `ShellViewMode` are not renamed by the spec

**RULING:** Name Addendum C's concept **Perspective** (Coding · Explore · Architecture; Tests
reserved), define it on page one in a three-row vocabulary table beside *canvas mode* and *primary
view mode*, and ban the unqualified word "mode" from Addendum C's normative text.

**BECAUSE:** Three meanings already exist — *canvas mode* is per-session, per-canvas, splittable
(`ai-de-spec-addendum-a-session-experience.html:174-185`, R16 at `:238-244`;
`CanvasModeCatalog.cs:21,46`); *primary view mode* is the shell's body swap
(`0017-primary-view-mode.md:79-82`; `ShellModeController.cs:6-11`); the operator's concept is a
task-scoped view-set plus menu contribution, which is exactly the Eclipse *perspective* — a term with
zero collisions in `src/` (only a 3D-projection comment at `CanvasPage.cs:20`). Renaming
`ShellViewMode` now would touch code F5 is measuring (Ruling 51).

**CONFIDENCE:** Verified.

**SCOPE EFFECT:** Freezes the terms *canvas mode* (Addendum A) and *primary view mode* (ADR-0017)
as-is; `ShellViewMode` is renamed to `Perspective` only in the commit that implements Ruling 52,
never before.

**CONDITIONS:** Revisit if the spec finds a fourth meaning it must name; the fix is a fourth table
row, not a synonym.

**RECORD AS:** Ruling 50 — Addendum C's concept is "Perspective"; canvas mode and primary view mode
keep their names until Ruling 52's implementation touches `ShellViewMode`.

---


## Archive entry 51 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 82-107; block SHA-256 (base64url, no padding): aaGFzPvesOvHx7pMisTb53BCaPFW7lSuPfprPxk9UnI.

## Ruling 51 — Phasing: F5 stands untouched; Addendum C is the next delivery, specified now, built from `main` after F5 merges

**RULING:** Write Addendum C's spec now in its own worktree (docs only), and start its implementation
branch from `main` only after `feature/exit-evidence` has merged; F5's exit evidence stands exactly as
Addendum A + Ruling 49 wrote it.

**BECAUSE:** F5's pending clauses measure `File → New Session` under the current menu and shell
(`conductor-front-door.md:50,73` in the F5 worktree; Ruling 49 at `front-door-ruling-49.md:28`), and
Addendum C rewrites the menu (`MainMenuBuilder.cs:77-99`) and the rail (`MainWindow.xaml:65-107`) — a
run taken against a changed shell would measure something Addendum A did not specify. The Ruling 49
note exists only on the feature branch (no match for "Ruling 49" under `[REDACTED:checkout]`), so
a ruling file on `main` numbered from 50 has a dangling predecessor until F5 lands.

**CONFIDENCE:** Verified.

**SCOPE EFFECT:** Defers Addendum C code to after F5 merge; admits Addendum C spec work in parallel.
Addendum C does not amend Addendum A's text; it cites §A6.1 as-is.

**CONDITIONS:** This note cites `docs/notes/front-door-ruling-49.md` by path and notes it lands with
`feature/exit-evidence`. If F5 is abandoned rather than merged, re-rule before Addendum C branches.

**RECORD AS:** Ruling 51 — F5 exit evidence stands untouched; Addendum C is the next delivery, spec
in parallel, code from `main` after F5 merges.

---


## Archive entry 52 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 108-145; block SHA-256 (base64url, no padding): iGLU8m_Yz3xrgAsxVaKAiCGULjX3AszFIybAoJnhWUQ.

## Ruling 52 — ADR-0017: retain and amend, do not supersede; a Perspective *is* a primary view mode, and a perspective body may be a docking host with a surface-kind allow-list

**RULING:** Keep ADR-0017's body-content swap and its retain-never-rebuild invariant; amend it so
(a) the closed mode set becomes the Perspective set, (b) a perspective's body content may be a docking
host of its own (Coding = today's workbench host unchanged; Architecture = a second host), (c) each
perspective declares an allow-list over `SurfaceContentFactory.Kinds` expressed as a column on the
existing descriptor rows, and (d) Explore keeps the full-window `ExplorerSurface` and does not become
docked panes.

**BECAUSE:** The ADR already anticipates this — "new full-window surfaces are new modes, not new
shell mechanisms" (`0017-primary-view-mode.md:89-90`) — and its rejection of option A (dock pane:
graph and reader compete) at `:51-56` still holds for the operator's own UC2 description. The
invariant is preserved by construction: the presenter holds every body content alive and only
unparents (`ShellModeController.cs:19-28,68-74`; ADR `:93-98`), so a terminal in Coding keeps running
while Architecture is open, exactly as it does while Explorer is open today.
`knowledge-explorer-mode.md:73-75` (non-goal 5) forbids restructuring the dock from a mode switch,
which this keeps. Ruling 22 requires kinds to be rows, not switch arms
(`SurfaceContentFactory.cs:58-61`), so the allow-list is a row attribute.

**CONFIDENCE:** Verified for the invariant and the ADR's reasons; **Inferred** that a second
AvalonDock host survives unparenting as the first does — the ADR's T1 no-rebuild test (`:98`) must be
re-run against the second host, and this is an extension of the ADR, not a reading of it.

**SCOPE EFFECT:** Cuts "Explorer becomes docked panes". Admits an ADR-0017 amendment (status
`proposed` → accepted-as-amended; it is implemented on `main` yet still `proposed` at `:5,27`).
Layout persistence gains one envelope slot per perspective (ADR-0013 amendment already named at
ADR-0017 `:99-101`); an old envelope carrying a kind a perspective now disallows migrates by
drop-with-report, never crash.

**CONDITIONS:** Falsified if the no-rebuild test fails for a second live docking host (a hidden
`HwndHost` in host 2 restarts); then Architecture's body becomes a non-docking composite and the
ruling is re-issued.

**RECORD AS:** Ruling 52 — ADR-0017 retained and amended: perspectives are primary view modes; a
perspective body may be an allow-listed docking host; Explorer stays full-window.

---


## Archive entry 53 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 146-174; block SHA-256 (base64url, no padding): 27v2v-t8FOVpD40uvE2w7HxwBkb-zS2QvvqXk1xDKCA.

## Ruling 53 — UC2 vs UC3: one graph substrate, two surfaces; no "graph with two modes"

**RULING:** Explore's surface is the existing `ExplorerSurface` (graph + reader, node-walk);
Architecture's graph is a **second `CanvasSurface` instance** scoped by a node-kind filter (code ·
data · architecture) that composes with the Model surface — the same substrate, the same neighbourhood
query, no second graph store, and no in-surface "knowledge/architecture" toggle.

**BECAUSE:** `knowledge-exploration.md:69` (US-K1) commits to *one graph over all artifacts* with
node kinds enumerated at `:56-58`, and `:62` defines UML/ER views as projections of that graph;
`uml-erm-surfaces.md:55` says the Model surface is "not a re-implementation of the graph explorer —
structural views that compose with it", with drill-to-node-walk at `:78` (US-U8) and its IA at
`:90-92`. `ExplorerSurface.cs:20-21` already establishes a second `CanvasSurface` instance as the
pattern (a canvas is never reparented across visual trees). A toggle inside one surface would be a
fourth "mode" (Ruling 50).

**CONFIDENCE:** Verified.

**SCOPE EFFECT:** Freezes the graph model; the kind filter is a parameter on the existing
neighbourhood query. The class-diagram scaling defect the operator named routes to US-U7 / US-K10–K11
(aggregation, LOD) on the substrate, not to a new surface.

**CONDITIONS:** Falsified if the projection's node-kind set cannot express "code/data/architecture
only"; that is a substrate finding to fix first, not a reason to fork the graph.

**RECORD AS:** Ruling 53 — one graph substrate; Explore = `ExplorerSurface`, Architecture =
kind-filtered second canvas composing with the Model surface.

---


## Archive entry 54 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 175-206; block SHA-256 (base64url, no padding): gGBo4UG5Led9fEvsaHFK3YIuF_I-cus3LB41X2-KS8c.

## Ruling 54 — The 80% case: the spec defines every perspective's allow-list and menu, but admits into Addendum C's build only Coding, the mechanism, and the Architecture views that already have a surface; the rest are named-and-deferred; UC4 is a named non-goal

**RULING:** Order Addendum C as (1) Coding perspective, (2) the Perspective mechanism — rail,
per-perspective menu, allow-lists, persistence slots, (3) Explore unchanged, (4) Architecture with
only its existing surfaces (`classdiagram`, `sequence`, `contexts`) plus the class-diagram scaling
fix; name entry-points view, data-flow, ER diagram, and bicep-derived layer/component diagrams with
acceptance criteria and **defer** them; name Use Case 4 as a non-goal with no rail item.

**BECAUSE:** The operator's priority is explicit ("80% case … where most of our calories must be
spent"). Kinds that exist today are the descriptor rows at `SurfaceContentFactory.cs:107-127` — there
is no ER, entry-point, data-flow, or solution-tree kind, and no `SolutionTree`/`WorkspaceTree` type in
`src/AiDe.App`. `MainWindow.xaml:108-111` (AR3) forbids a rail item that does nothing, so Tests gets
no icon until it exists. Coding's three models are not new scope: session-primary is Addendum A;
terminal-secondary is `TerminalSurface` + `File → New Terminal Session` (a spec invariant, Ruling 45
at `front-door-rulings-45-48.md:77-80`); "hybrid" is Addendum A's **Terminal** canvas row (`:183`),
which re-registers when observed-lane binding exists (Ruling 45 `:79-80`).

**CONFIDENCE:** Verified.

**SCOPE EFFECT:** Cuts four of the six understanding views from Addendum C's build (they remain
specified). Cuts UC4 entirely. Cuts any new graph capability in Explore
(`knowledge-explorer-mode.md:66-67`). Coding's allow-list excludes `classdiagram`, `sequence`,
`contexts` per the operator's "no sequence diagram in the agentic coding use case".

**CONDITIONS:** Revisit the deferral list only when a deferred view has a substrate query it can be
built on; an operator request re-admits one at a time, not the set.

**RECORD AS:** Ruling 54 — Addendum C priority: Coding, mechanism, Explore-unchanged,
Architecture-existing-surfaces; four views named-and-deferred; UC4 non-goal.

---


## Archive entry 55 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 207-236; block SHA-256 (base64url, no padding): TB_v97xRQQBoQ9k0GYpfhc4kuQl81fJWF3IV2V3fzKs.

## Ruling 55 — What the spec gets wrong on page one without these four facts

**RULING:** Addendum C must state on page one that (a) Addendum A §A6.1 defines **five** canvas
modes, Terminal included, and the "hybrid" coding model is that row — not a new thing; (b) the
per-perspective menu is **derived** from the active perspective and the allow-listed `Kinds`, the way
the Terminal menu is derived from `AgentReadinessProfiles`, never a second hand-written list; (c) the
"New session" primary action stays visible in every perspective and switches to Coding; (d) the
Coding default layout drops the "Explore" pane and resolves the Domain/Provenance duplication in its
E7 surface list, with the owed "two kinds render different content" test landing in the same slice.

**BECAUSE:** (a) `ai-de-spec-addendum-a-session-experience.html:174,183` — the conductor's summary
listed four. (b) `MainMenuBuilder.cs:77-99` is a static tuple list mixing shell mode, Coding and
Architecture commands; `:89-96` already shows the derived pattern and says why a second list is
wrong. (c) `MainWindow.xaml:70-85` (AR2/AR5) — one door, above the destinations.
(d) `SurfaceContentFactory.cs:70-106` is an open finding: "Explore … duplicates the Explorer rail
mode", Domain wired to `view`, and the control is owed but deliberately not landed.

**CONFIDENCE:** Verified.

**SCOPE EFFECT:** Admits (d) into Addendum C's Coding slice — it is the default layout of the
perspective being specified, so it cannot be left to "another session". Freezes Addendum A's text.

**CONDITIONS:** (d) is contingent on INV-0006's zone/tree repair having merged; if not, the Coding
default-layout node blocks on it and says so.

**RECORD AS:** Ruling 55 — page-one facts for Addendum C: five canvas modes, derived menus,
New-session in every perspective, Coding layout resolves the Explore/Domain/Provenance duplication.

---


## Archive entry 56 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 271-310; block SHA-256 (base64url, no padding): llHv7RxfK69Z4qlxc4JGehX-q8tlrXr2J5VR0yQdqSY.

## Ruling 56 — PR-A filed: fan-out cap, budget **and tier** are session settings with defaults; no per-prompt field, no per-prompt override

**RULING:** File the operator's verdict (2) as superseding Addendum A `:234` (R15 b2) for fan-out
cap, budget and tier, and Addendum B `:135` and `:209` accordingly: the three are **session settings
with defaults**, set in the New Session sheet and changed only in session settings, inherited by
every prompt; tier is included — "etc." is read as tier, and that reading is now ruled, not inferred.

**BECAUSE:** The operator's words are verbatim in `al-01M28T8C2WEVN4J0D10XQJMJAZ`: *"budget, cap etc.
are not intrinsic to the prompt, they are intrinsic to the session settings"* — a decision, filed
here. Tier cannot stay per-prompt once the cap is per-session: CT19 defines the cap **as a function
of the tier** (*"0 at T0, 2 at T1, the GO7 width cap at T2"*,
`communication-and-task-discipline.md:93`), so a prompt-authored tier beside a session-authored cap
is two definitions of one quantity (DM: derive-don't-store), and the spec's own state list already
carries the symptom as a warning (*"T0 with fan-out 3"*, `:1374-1377`). The contract is unaffected:
`SpawnContract.Validate` requires all six fields tier-blind (`GoalBlock.cs:131-149`) and the compiled
block still carries the session's tier, so the audit `tier` field (AL5b) maps 1:1 as before. CT19's
unit is the agent's *turn*; Addendum A §A3 (`:121`) makes bare "session" the user-facing container —
the product's session is where a turn-level default is authored. **This is an extension of CT19 to
the product, marked as such, not a reading of it.**

**CONFIDENCE:** Verified (operator text, CT19, `Validate`, the spec's rows); the tier reading is the
Owner's ruling on an open word.

**SCOPE EFFECT:** S-1, S-2, S-4 filed. Cuts every per-prompt tier/cap/budget box and every override
state (the spec's *"No override state: the settings have one home"* `:1376-1377` stands). Goal /
Done-when / Not-in-scope stay content fields, refused inline at T2 (S-1; `GoalBlock.cs:121-125`). A
send with empty derived structure is a Message shape (US-C13 shape rule `:715-721`) — that, not a
lower session tier, is how a trivial prompt in a T2 session stays one action. Regression tests
re-scope to the content fields (S-4).

**CONDITIONS:** If the operator answers the tier question directly, their answer is filed over this
ruling. Revisit if the operator is observed changing the session tier prompt-to-prompt — that is the
signal a per-prompt tier was real, and the remedy is re-ruled then, not pre-built now.

**RECORD AS:** Ruling 56 — PR-A filed: tier, fan-out cap and budget are session settings with
defaults, inherited by every prompt, no per-prompt field or override (A `:234`, B `:135`, `:209`
superseded).

---


## Archive entry 57 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 311-350; block SHA-256 (base64url, no padding): aU1uwUbAlNciKl5Jabj5HIKEOhcG6gaX0nyYK0NEMnI.

## Ruling 57 — PR-B filed: the composer is a conversation; S-3 and S-5 superseded, S-8 admitted as an Owner extension under D-6, S-6/S-9 kept, Ruling 42 intact

**RULING:** File the operator's verdict (3) as superseding Addendum B `:183` (template form
rendering) and `:216` ("as a validated form"): the composer is one primary prompt editor, a
template's structure renders as derived, prefilled, inline-editable structure, and the compiled
prompt is on demand only; **admit S-8** (B `:187`'s "reviewable form" for conductor round-trips
becomes the same inline structure), marked as the Owner's extension and phased under D-6; Ruling 42
is untouched.

**BECAUSE:** Verdict (3) verbatim: *"the whole enter-in-text-boxes-and-see-the-render-below is
awful"*. The as-built composer is exactly that: *"The compiled view is a plain text box showing the
whole prompt"* (`ComposerSurface.cs:25-27`) — which contradicts B `:184`'s own word *toggle*, so S-6
is a restoration, not a supersession. S-8 is admitted because B `:187` defines the round-trip as
arriving *"exactly like an assist result"* — the same form mechanism the operator condemned;
refusing S-8 would keep the condemned mechanism alive on one path. It is an extension (the operator
did not name round-trips), and D-6 (`:328-330`) defers the build until a reply-channel seam exists,
so the operator can reverse it at zero cost. Ruling 42 stands: the lease is derived from `@mentions`
in the compiled text (`LeaseDerivation.cs:49-50`, `@(\S+)`; the Ruling 42 note `:73-74,:89-91`), and
the only composer change touching it is the refusal copy at `ComposerSurface.cs:288-291`, which
never says that an `@path` mention is what derives a scope — US-C13 fixes the copy and offers the
picker; who computes the glob is unchanged.

**CONFIDENCE:** Verified for S-3, S-5, S-6, S-9 and Ruling 42; **Inferred** for S-8 (Owner extension
of the verdict to a case the operator did not mention).

**SCOPE EFFECT:** S-3, S-5 filed; S-8 admitted, build gated on D-6 (until then B `:187` as written).
Kept as written: B `:181` shape control (S-9), B `:184` compiled-on-demand (S-6), US-ED5/ED6/ED7
staging. Cuts: any field box above or below the editor, any permanently rendered compiled block, any
`ComposerFieldDescriptor` widget at rest (US-C13 oracle `:711-714`). The layout defect of verdict
(1) stays an investigation finding (`investigate/composer-input`, INV-0007), not spec.

**CONDITIONS:** The operator may overrule S-8 before D-6 is admitted; then B `:187` stands
permanently. Ruling 42 is falsified — and this ruling re-opened — if any composer change lets a
write scope be typed as a pattern rather than derived from a mention.

**RECORD AS:** Ruling 57 — PR-B filed: the composer is a conversation (B `:183`, `:216` superseded;
S-8 admitted as Owner extension under D-6; B `:181`, `:184` kept; Ruling 42 intact).

---


## Archive entry 58 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 351-382; block SHA-256 (base64url, no padding): M0Fa-4PKqPL6PzaIWeVUvcLkVgG6_uxBW-bZyYjt5EY.

## Ruling 58 — §R row 3: Explore's top-bar view selector loses its structural entries; UML/ER views are Architecture kinds reached by a routed kind-open

**RULING:** Cut the *view selector (graph / UML class / UML component / ERM)* from Explore's IA as an
in-surface control: the three structural entries become kind-opening actions that route to
Architecture per US-C3, and with only "graph" left the selector is dropped, not repointed;
`spec-knowledge-exploration` Part B IA `:96` gets an erratum row citing this ruling.

**BECAUSE:** Ruling 53 bans an in-surface knowledge/architecture toggle and makes UML/ER views
projections owned by the Model surface; `uml-erm-surfaces.md:90-93` gives those views their own IA —
catalog → view master-detail with a C4-level switch — that *"composes with — does not duplicate"*
the explorer. A selector in Explore that renders UML class/component/ERM is the duplicate that clause
forbids and a fourth "mode" under Ruling 50. US-C3 `:520-527` already defines the routed kind-open in
the order Architecture · Coding, with the reading host winning a shared kind. US-K7
(`knowledge-exploration.md:75`) is unaffected: it requires standard notation *when the operator picks
a structural view*, and that pick now lands in Architecture.

**CONFIDENCE:** Verified.

**SCOPE EFFECT:** Constrains Explore to graph-only (consistent with `spec-knowledge-explorer-mode`
non-goal 1 and Ruling 54's "no new graph capability in Explore"). The 2D/3D toggle, depth control and
metric overlay at `:95-96` are untouched — they are graph controls, not view kinds. Adds one erratum
row to `spec-knowledge-exploration`; the HTML addenda are not touched (Ruling 51).

**CONDITIONS:** Revisit if Architecture's Model surface cannot open scoped to Explore's current
selection — then the drill loses its context and the fix is a scope parameter on the kind-open,
still not a selector in Explore.

**RECORD AS:** Ruling 58 — Explore's view selector cut; UML class/component/ERM are Architecture
kinds opened by US-C3 routing; erratum on `spec-knowledge-exploration` Part B `:96`.

---


## Archive entry 59 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 383-416; block SHA-256 (base64url, no padding): JhsKlrspYF8_7LHy6RFHAmQNsyZ4U5fcnOoAEA7W3M4.

## Ruling 59 — §R row 7: `joins` and `codeviewer` admitted to Architecture; `search` and `diagnostics` stay out; D-0 deferred

**RULING:** Admit `joins` and `codeviewer` to the Architecture allow-list — Ruling 54's principle
was *existing surfaces only* and its three names were an enumeration of what was shown to me, not a
closed set — with `codeviewer` at default none (opened from a node) and `joins` in the default only
while it renders real content; confirm the Simplifier's cut of `search` and `diagnostics`, and
confirm D-0 (solution/tree view) as a fifth named-and-deferred view.

**BECAUSE:** Both kinds exist as descriptor rows (`SurfaceContentFactory.cs:112` `JoinSurface`,
`:122` `CodeViewerView`). `joins` renders code/schema/infra joins with Verified vs Inferred — the
operator's UC3 (6) is *"layer and component diagrams derived from the code and from things like
bicep"* (spec `:76-77`), which is the infra join. `codeviewer` is required by US-C3's routing rule
(`:520-527`): "View source" from an Architecture node must not leave the reading host, so the kind
must be admitted there. `search` is an unwired scaffold (`:435`) and `diagnostics` answers no UC3
item (`:437`) — a menu row for what cannot work is AR3's forbidden empty gesture. D-0: no
`SolutionTree`/`WorkspaceTree` type exists (Ruling 54 BECAUSE), so it is deferred the same way as
D-1…D-4 (`:313-319`).

**CONFIDENCE:** Verified for existence, routing and the cuts; **Inferred** that `joins` renders
against a real workspace (the inventory's claim; the Owner did not open `JoinSurface`).

**SCOPE EFFECT:** Ruling 54's enumeration amended to five existing kinds: `classdiagram`,
`sequence`, `contexts`, `joins`, `codeviewer`. No new surface built. D-0 admitted to the allow-list
only in the slice that builds it (`:320-321`).

**CONDITIONS:** If `joins` renders empty against a real workspace, it stays admitted but leaves the
Architecture default (a default tab that is always empty is the Explore-pane defect Ruling 55d just
removed). `search` re-admits when an index is wired, one kind at a time.

**RECORD AS:** Ruling 59 — Architecture admits `joins` and `codeviewer` (existing kinds);
`search`/`diagnostics` cut; D-0 solution tree named-and-deferred.

---


## Archive entry 60 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 417-445; block SHA-256 (base64url, no padding): wZdc_m5SdGeOVkS0MB8KZt99Fcpb7DfV0m-N9JsOhDc.

## Ruling 60 — §R row 8: the Loomkeeper kinds are homed in Coding, `sessions` alone in the default; no fleet perspective

**RULING:** Confirm the placement — `sessions`, `board`, `leaderboard`, `ledger`, `daydreams` are
admitted to Coding, only `sessions` in the Coding default, none in Architecture, and `daydreams`
becomes reachable through the derived menu by construction (US-C4).

**BECAUSE:** The kinds exist (`SurfaceContentFactory.cs:113-117`) and observe the *terminal* side of
UC1 — `Sessions`' own empty state sends the operator to the Terminal menu (`:335-336`), which is
Ruling 54's secondary model. A "Fleet" perspective would be a new rail destination outside the closed
Perspective set (Ruling 50) and outside Ruling 54's build; hiding the kinds would drop working
capability. `daydreams` has no command, no menu row and no default-layout slot — in `src/AiDe.App`
the string appears only in `SurfaceContentFactory.cs` and `WorkbenchShell.cs` (grep, Verified) — so a
menu derived from the allow-list (Ruling 55b) is the smallest thing that makes it reachable without
a hand-written list. Architecture excludes them by intent as a reading host (`:448-451`).

**CONFIDENCE:** Verified.

**SCOPE EFFECT:** Freezes the Coding default at Left = Terminal sessions, Bottom = one terminal,
Center = empty state (US-C6 `:572-576`). No Loomkeeper kind may be hidden because it is empty at
startup — each keeps its teaching empty state.

**CONDITIONS:** Re-home the five as a set, in one ruling, if the operator names a fleet/observation
use case (a UC5); until then no kind moves individually.

**RECORD AS:** Ruling 60 — Loomkeeper kinds homed in Coding, `sessions` alone in the default,
`daydreams` reachable via the derived menu; no fleet perspective.

---


## Archive entry 61 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 446-475; block SHA-256 (base64url, no padding): wnqs7p0LXDxxNj_22j0LKt6WnoaMgwhNeID8jAjxtMQ.

## Ruling 61 — §R row 9: Provenance is not a Coding surface; the Evidence master-detail belongs to Architecture

**RULING:** Confirm that `view` (Evidence, master) and `inspector` (Provenance, detail) leave Coding
for Architecture (Left / Right), that the selection channel between them is a `/design-slice`
decision, and that the owed "two kinds render different content" test lands in the slice that moves
them.

**BECAUSE:** `SurfaceContentFactory.cs:83-88` records Provenance as *the DETAIL half of a
master-detail screen* whose selection wire was dropped, leaving two byte-identical copies of the
master (`:74-77`); the operator's UC1 names session, CLI and hybrid — no evidence list — and Ruling
54 already excludes the reading kinds from Coding (`:446-447`). Restoring the pair needs a selection
channel between two panes, which the same comment names as a design decision (`:99-101`); US-C6's
positive oracle (`:577-578`) is the owed control from Ruling 55d. What the operator may want *in
Coding* about evidence — "what did the agent change" — is `codeviewer` and `ledger` (both admitted
to Coding, `:433,:436`), not Provenance.

**CONFIDENCE:** Verified.

**SCOPE EFFECT:** Cuts "Explore", "Domain" and "Provenance" captions from the Coding host (US-C6
falsifier `:574-575`). Architecture default: Left Evidence, Right Provenance (`:439-440`). The
`inspector` kind must render the selected row's detail, never a second list.

**CONDITIONS:** Re-rule only if an evidence *row* (not source or ledger) is shown to be needed inside
a Coding session; the request re-admits `view` alone, never the pair.

**RECORD AS:** Ruling 61 — Provenance is not a Coding surface; `view`/`inspector` are Architecture's
Evidence master-detail, selection channel to `/design-slice`, US-C6 oracle in the same slice.

---


## Archive entry 62 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 476-506; block SHA-256 (base64url, no padding): fCxbXRs1HcYvBFfOCtaeM7tcZU51-ghjPPIuQMDaTLc.

## Ruling 62 — §R row 17: the caption is "Terminal sessions"; A3 needs no erratum; the kind string `sessions` is not renamed

**RULING:** Confirm the caption **"Terminal sessions"** for the `sessions` kind in the Coding
default; Addendum A §A3 needs no erratum because the caption is A3 executed, not amended; the kind
string `sessions` stays as-is.

**BECAUSE:** A3's rule (`ai-de-spec-addendum-a-session-experience.html:121`) already says bare
"session" means the user-facing container **and** that the Watcher's session vocabulary migrates to
*"lane"/"terminal session"* opportunistically — *"new code complies, touched code migrates"*.
Captioning the pane "Terminal sessions" is that migration on the one screen where both meanings
would otherwise meet. The surface lists Loomkeeper-observed terminals
(`SurfaceContentFactory.cs:315-323`). A kind string is a persisted layout key, not UI copy; A3
governs the words the operator reads.

**CONFIDENCE:** Verified for A3 and the caption; the one-letter-away hazard is cited by the spec to
Ruling 18 and not re-opened here.

**SCOPE EFFECT:** US-C6's falsifier (no bare "Sessions" caption in the Coding host, `:575`) stands.
Finding, not new scope: the same surface's empty-state copy says *"No sessions yet. Open a Claude
Code or GitHub Copilot session…"* (`:335-336`) — bare "session" for a terminal session; under A3's
*touched code migrates* rule, that copy changes to "terminal session" in the slice that touches this
surface, and no earlier.

**CONDITIONS:** Falsified if any Coding-host surface other than the session document is ever
captioned with bare "Session(s)"; the fix is the caption, never the rule.

**RECORD AS:** Ruling 62 — `sessions` kind captioned "Terminal sessions" in Coding; A3 executed, no
erratum; kind string unchanged; empty-state copy migrates when touched.

---


## Archive entry 63 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 516-555; block SHA-256 (base64url, no padding): W22N8NXOz6-V9tBt4O7vdZjSnwrj3HBxbUHA96oxaW4.

## Ruling 63 — filed over Ruling 56's tier clause: tier is not a session setting; it is a decoration the compile step attaches to the compiled prompt, and the compile step is the operator's to specify

**RULING:** Tier is removed from session settings. It is attached to the compiled prompt by the
**compile step** — the post-processing of the typed prompt — shown to the operator as a derived
decoration and confirmed at send. Fan-out ceiling and budget stay session settings (Ruling 56).
**How tier is derived is open**: the operator has said the compile step has not been thought through
explicitly and will do so; nothing in Addendum C, its design, or its architecture may fix the
derivation before that.

**BECAUSE:** The operator's own words, logged today (session `conductor-addendum-c`, two entries):
*"shouldn't tier be decided by the compilation of the prompt? A key aspect and benefit of being able
to type a prompt and then post-process it would be to decorate it with things like tier."* — and
*"that makes me realize we haven't really thought through the compile step explicitly — maybe I need
to do that."* Ruling 56's CONDITIONS said an operator answer files over it; this is that answer. It
is also more consistent with the spec's own shape rule (US-C13: a send with empty derived structure
is a Message shape — the compile step already decides the *shape*; the tier is the same kind of
decision) than a session-scoped value was.

**CONFIDENCE:** Verified (the operator's words). **Inferred:** the reconciliation with CT19's
tier→cap function — the session's fan-out value is a *ceiling* and the compiled tier's cap applies
within it — is the conductor's reading and is labelled so in the spec (S-1); the operator confirms
or corrects it when the compile step is specified.

**SCOPE EFFECT:** Ruling 56 stands for fan-out ceiling and budget; its tier clause is superseded.
Spec amended: §A6 session settings, S-1, US-C13's session-values criterion, §B2, Flow 6 node L. D1
designs tier as a derived decoration on the compiled-prompt disclosure with a *not derived yet*
state and no header field; it does not design the derivation. A1 must leave a **seam** for the
compile step (typed prompt → compiled prompt + decorations: shape, tier, lease, template) and must
not fix its internals. The compile step is a **named open item for the operator**, carried in the
plan's re-plan checkpoints.

**CONDITIONS:** Revisit when the compile step is specified; if it makes tier operator-typed after
all, S-1 and US-C13 revert to a per-prompt field (never to a session setting).

**RECORD AS:** Ruling 63 — tier is a compile-step decoration, not a session setting; derivation open,
the operator's to specify; fan-out ceiling and budget remain session settings.


---


## Archive entry 64 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 574-606; block SHA-256 (base64url, no padding): ZQe3xciQPPVDq6AA9RxNAKvV_WLH382fsMezNmkuU-4.

## Ruling 64 — PR-D1 filed: the session fan-out value is a ceiling; effective fan-out = min(cap(tier), ceiling); tier is overridable in Prepare and that is not "operator-typed"

**RULING:** File PR-D1 (`addendum-d-compile-step.md:827`): the session's fan-out value is a ceiling,
the compiled tier's cap applies within it (`cap(T0)=0, cap(T1)=2, cap(T2)=4`,
`effective = min(cap(tier), Current(ceilings).fan_out)`, a projection computed at Submit, `:309`,
`:262`), tier is the §A9 projection (`:295-311`) with an `operator` override on the compile line as
the only stored tier (`:305` R4), and this override does not trip Ruling 63's revert clause.

**BECAUSE:** Ruling 63 labelled the ceiling/cap reconciliation Inferred pending the compile spec; the
spec now states it as a rule with the cap function sourced to CT19 and GO7 (`:309`). Ruling 63's
condition reverts to a per-prompt *field* only if tier becomes *typed*; a Prepare override is a
control over a derived value that already exists, appears only after compile, has no box and no
required state (`:805` R-10) — that is Ruling 63's "confirmed at send", not Ruling 56's "per-prompt
field". Ruling 56 stands untouched for ceiling and budget: the spec keeps them non-overridable in
Prepare (`:309`, `:804` R-9).

**CONFIDENCE:** Verified (spec `:262, :295-311, :805, :827`; Rulings 56, 63 read).

**SCOPE EFFECT:** Admits the override control and the fourteen enumerated tier inputs (`:307`) as the
test. Cuts, as the spec does (`:297`): fan-out syntax in the text and template-declared tier. Freezes
tier ∈ {T0, T1, T2}; effective never exceeds the ceiling; the ceiling is never raised from Prepare.

**CONDITIONS:** (1) The override stores `source: operator` and the rule's value, so `override rate`
(§A14.3) is measurable — Ruling 56's revisit trigger transfers here as that metric. (2) The
`ceilings` snapshot names the draft's held value as its writer until the session settings exist
(`:123`, F-6); never a compile-time default.

**RECORD AS:** Ruling 64 — PR-D1 filed: session fan-out is a ceiling; effective = min(cap(tier),
ceiling), cap 0/2/4; tier overridable in Prepare, not typed (Ruling 63 confirmed, Ruling 56 intact
for ceiling and budget).

---


## Archive entry 65 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 607-634; block SHA-256 (base64url, no padding): NWDmCgKKYSg84eqNEcszbVMsz9_wQ_Tyn9sfLqzKneQ.

## Ruling 65 — PR-D2 filed: the compiler is the session's bound (engine, model, account); Addendum B `:152` superseded for the compile step

**RULING:** File PR-D2 (`:828`): the compile call runs on the session's bound `(engine, model,
account)`; Addendum B `:152`'s separately configured assist provider and its `assist:` node are
superseded for the compile step and not built; B `:162-163`'s one-shot mechanics and discipline are
kept as the `compile.*` events (`:796-797`).

**BECAUSE:** The spec's privacy ground is decisive on its own: the history window is a compile input
(`:460`) and must never cross a provider boundary (`:491` C6) — a second provider would receive the
conversation. The operator's ratifying words (*"the same model that the session is bound to"*) are
cited at `:796`; the ruling does not depend on them. Ruling 57 is intact — B `:184`'s compiled view
is kept (`:799`).

**CONFIDENCE:** Verified for the spec text and C6; Inferred for `ProviderConfiguration.cs:65-66`
(not opened by the Owner).

**SCOPE EFFECT:** Cuts the `assist:` node and any assist-provider settings surface. The `refused`
row (`:323`) stands: the compile passes `SpawnContract.Authorize` exactly as a lane does, so a compile
can never bill an API key while a subscription is configured.

**CONDITIONS:** The conductor commits the session audit entries so `:796`'s citation resolves (F-1);
if the committed words differ, re-file.

**RECORD AS:** Ruling 65 — PR-D2 filed: the compiler is the session's bound (engine, model,
account); Addendum B `:152` superseded for the compile, `assist:` not built, B `:162-163` kept.

---


## Archive entry 66 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 635-678; block SHA-256 (base64url, no padding): jrG9IM0S5IaXP_0B8yxai2Zt1qiOSc8cwZu3T1SCtL0.

## Ruling 66 — PR-D3 filed, and F-2 fixed now on `main`: lease derivation runs over the editor's source text only

**RULING:** File PR-D3 (`:829`) **and fix F-2 on `main` now, ahead of any Addendum D slice**:
red-first tests that an attachment body, a template body and a rendered goal-block line carrying
`@src/` derive no pattern while the same mention in the editor text does; then
`ComposerSendGate.cs:164` and the display caller `ComposerSurface.cs:449` both pass the editor's
held source text — the same symbol at both sites — and `LeaseDerivation` is unchanged.

**BECAUSE:** Today `Derive(compiled.Text)` runs over the rendered view (`ComposerSendGate.cs:146-147,
:164`), and `RenderAttachment` inlines `attachment.Text` into that view
(`ComposerCompiler.cs:149-150`); `Mention` is `@(\S+)` over the whole string
(`LeaseDerivation.cs:49-50, :69`). So a file the operator attached, or a template someone else
authored, mints a write scope. **This is a reading of Ruling 42, not an extension:** R19/42's purpose
is *"a lease is never operator-typed"* and *"the paths they referenced with a mention are the paths
they mean"* (`front-door-rulings-41-42.md:93-95`; Ruling 57) — "they" is the operator, and text the
operator did not author is not their reference. Ruling 42 simply never enumerated the render as a
non-source. It is a defect, not a floor trip: the Security veto cleared with this as the ordered fix
(`:478`, `:813`); the displayed lease is computed from the same text as the sent one
(`ComposerSurface.cs:449`) so the operator sees the widened scope before Send; and Phase 1 seams are
validated, not enforced (`:309`, Ruling 26c). It is fixed now because it is two argument changes and
one test, it is C17's own class (`LeaseDerivation.cs:43-47` records the prior widening instance), and
every day it waits is a day the F5 evidence run's lease comes from a render.

**CONFIDENCE:** Verified (both call sites, `RenderAttachment`, the regex, Ruling 42 and its erratum).
Inferred: that no existing test asserts either behaviour — the spec's grep (`:478`).

**SCOPE EFFECT:** Admits one T0 fix on `main`: the tests, the two argument changes, a
`defect-classes.md` entry for the class *"a derivation reads the render instead of the source"*.
Freezes: `LeaseDerivation` API unchanged; the lease stays a projection, never a stored decoration
(`:245`, `:263`); §A13.3's census gate (the `Derive(` argument is the `source_text` symbol, `:469`)
ships with D's C4, not as a blocker to this fix. **F-2 is disposed here; no separate ruling.**

**CONDITIONS:** (1) Red-first: the attachment-body and template-body tests fail on `main` before the
change (record the red run; `:478` marks it Inferred until then). (2) Display and Send derive from
the same symbol — a test asserts `Patterns(x)` at the surface equals `request.Lease.Exclusive` for a
draft with an attachment mention. (3) If the F5 exit run's prompt carries any attachment or template,
it re-runs after this fix; if it carries neither (a one-line write), it is unaffected.

**RECORD AS:** Ruling 66 — PR-D3 filed and F-2 fixed now on main: lease derivation over the editor's
source text only; `ComposerSendGate.cs:164` and `ComposerSurface.cs:449` change argument, red-first
(a reading of Ruling 42, not an extension).

---


## Archive entry 67 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 679-710; block SHA-256 (base64url, no padding): UcSY4kHaNS27SozyrULMRG1gjopNwngFrTYQ4pQU7j4.

## Ruling 67 — PR-D4 filed: mechanical pre-compile on debounce, agentic compile on the Send gesture; two gestures under an agentic rung

**RULING:** File PR-D4 (`:830`, §A10.1 `:315`): the mechanical projections settle live on the
debounced draft in memory and persist nothing; an envelope is opened and the agentic compile runs
only on the Send gesture; under `agentic-advisory` or `agentic` a prompt is two gestures, the second
the confirmation; Addendum C US-C13's *"when the draft settles (debounced), then … derived
structure"* (`addendum-c-perspectives.md:727`) is read as the mechanical path, with the agentic delta
surfaced (`:801` R-6).

**BECAUSE:** A compile per keystroke burns the plan window and multiplies the injection surface
(`:506` D row); one in flight per draft, cancel-on-edit and `inputs_sha` reuse are only coherent on a
gesture. US-C13's one-action property is preserved under `mechanical-only` (`:315`), and the
two-gesture shape is the operator's own *prepare-then-submit* word (`:315`); the *same key* for both
gestures is the author's Inferred choice (`:839`), reversible at zero cost.

**CONFIDENCE:** Verified (spec `:315`, `:506`, C `:725-729`); Inferred for the operator's "prepare"
words (relayed, F-1).

**SCOPE EFFECT:** Cuts a separate *Prepare* command (`:315`). Admits the `Prepare again` control and
the `stale` / `preparing` states. Freezes the 1 s mechanical bound as a defect signal, not a degraded
state.

**CONDITIONS:** (1) Under `mechanical-only`, US-C13's inline derived structure still appears on
debounce — the debounce experience is not lost, only the model call moves. (2) The `same key`
inference is recorded as Inferred in the note and the first operator observation settles it.

**RECORD AS:** Ruling 67 — PR-D4 filed: mechanical pre-compile on debounce; agentic compile and
envelope open on the Send gesture; two gestures under an agentic rung (US-C13 `:727` read as the
mechanical path).

---


## Archive entry 68 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 711-741; block SHA-256 (base64url, no padding): 1JKl2gAo2HUib6HgQdwjXJuKyGI_v9dXW9kz4ZCQH60.

## Ruling 68 — PR-D5 filed: the compile-mode ladder, gated by the pin spike, then 50 scored + 50 holdout envelopes

**RULING:** File PR-D5 (`:831`): `compile_mode` defaults to `mechanical-only`; `agentic-advisory` is
selectable only after the P-D5 pin spike's artifact exists with a recorded adapter sha equal to the
installed adapter's (`:486` C1); `agentic` only after the first 50 real envelopes are scored and the
next 50 holdout envelopes meet §A14.4's fixed floors (`:518`), D-D1 an order not a conjunction; the
agentic tier recommendation replaces the rule only under §A14.5 (D-D2).

**BECAUSE:** The pin is verified in adapter source (`acp-agent.js:5883-5884`, `:6008`) and unobserved
on the wire (`:836`); a model-backed capability with no eval is the AI Systems Engineer's hard veto
(`:511`). The floors are fixed before the sample and judged on a holdout (`:518`), which is the only
shape in which "passes" means anything.

**CONFIDENCE:** Verified (spec `:315, :486, :509-518, :836`; adapter `:5883-5884, :6007-6008`).
Inferred for §A14.5's content (cited, not opened).

**SCOPE EFFECT:** Freezes the order: spike → advisory → 50 → holdout 50 → agentic. Freezes
`tool_calls = 0` and `applied_denied = 0` as invariants over every `called` row, unfiltered by
`EffectiveMode` (`:518`). A failed spike is a hard stop for every agentic rung, never a fallback.

**CONDITIONS:** (1) The adapter version is pinned at 0.75.1; a bump re-runs the spike. (2) N = 50 is
Inferred (`:518`) and may be revised only upward. (3) The spike's fixture repository includes
`.mcp.json` with a stdio server so `mcp__*` frames are in the assertion (`:486`). **F-3 is not
disposed here** — it concerns lanes, not the compile session — see Ruling 71.

**RECORD AS:** Ruling 68 — PR-D5 filed: compile mode defaults mechanical-only; advisory after the
observed pin spike; agentic after 50 scored + 50 holdout meet the fixed §A14.4 floors (D-D1 an
order; D-D2 under §A14.5).

---


## Archive entry 69 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 742-769; block SHA-256 (base64url, no padding): l_pvtl3Zpw0dS_bjFj08bxV9SYVFGeT_b9futOczgEk.

## Ruling 69 — PR-D6 filed: v1's only agentic decoration is the structure; framing is mechanical; skill relevance and mention suggestions wait for their own evals

**RULING:** File PR-D6 (`:832`): the only `derived` decorations in v1 are `goal`, `done_when`,
`not_in_scope`, requested only for the open lines and skipped when all three are filled (`:260`,
`:289`); family framing is the versioned profile applied as a template (`:242`, `:266`); skill
relevance, mention suggestions, tier recommendation and any model rewrite of the framing are not
built until each is admitted to the allow-list by its own eval (D-D2/D-D3, `:270`).

**BECAUSE:** LOA P1/P2 and DM15 (`:806` R-11): a deterministic template covers ceremony and format
with no hallucination surface, and an abstraction with no reader is a scope cut. The deny-list
(`:289`) makes the allow-list the whole of what a model can touch, so each later admission is one
name plus one eval, not a redesign.

**CONFIDENCE:** Verified (spec `:242, :257-270, :289, :806, :832`).

**SCOPE EFFECT:** Cuts from v1: `tier_recommendation`, `family_framing` (as a model output),
`skill_ref`, `mention_suggestion`. Freezes the allow-list as case-sensitive and the deny-list as
"any unknown name" (`:289`).

**CONDITIONS:** Adding any name to the allow-list requires (i) its eval in §A14 form, (ii) a
`contract_version` bump so `inputs_sha` never reuses pre-admission decorations (`:293`).

**RECORD AS:** Ruling 69 — PR-D6 filed: v1's only agentic decoration is the structure (open lines
only); framing is mechanical; skill relevance, mention suggestions and framing rewrites wait for
their own evals (D-D3).

---


## Archive entry 70 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 770-828; block SHA-256 (base64url, no padding): A59o2p06VA95Qr8aXcrtZco9ztxuI467FvVB1yFocsQ.

## Ruling 70 — the operator's decision filed: task class is per prompt, a decoration of the compiled envelope; the session carries a default, not a constant

**RULING:** File the operator's decision: task class is chosen **per prompt** — a `mechanical`
decoration on the compiled envelope with `source ∈ {session-default, operator}`, never `derived` —
and the session carries a **default** the operator may set, not a per-session constant; the New
Session sheet's field becomes *default task class* and is **optional at create**, and Send is refused
for a prompt with no effective class (*"choose a task class for this prompt"*).

**BECAUSE:** The operator's words (`al-01M296K4DAJ7H8NP26WC7B135Y`, committed with this note): *"a
session is a conversation … task class seems like it should be something defined for every chat"*.
The code already scores per run, not per session: `GovernedRunHost.cs:172` passes `request.TaskClass`
per episode, and the partition key is `ScoreSegment(Workspace, TaskClass, SchemaVersion)` per scored
episode (`Leaderboard.cs:25`; ADR-0028). What is per-session today is only where the value is
*chosen* (`NewSessionSheetViewModel.cs:85, :166, :253-262`; `MainWindow.xaml.cs:290`;
`ComposerSendGate.cs:30, :162`). DC-110's standing rule — *"the work determines the task class;
never the door"* (`defect-classes.md:4276-4277`) — is *better* served per prompt: the prompt is the
work. Optional-at-create with a refusal at Send keeps Ruling 19's *no default* intent (no
system-chosen class can ever rank) while honouring the operator's objection to deciding before the
conversation exists — **that split is the Owner's extension, marked as such.**

**Supersedes (quoted):** spec `:245` *"Task class: … a setting, not a decoration: chosen on the New
Session sheet, required, no default"*; `:249` delta (3) *"task class moves from decorations to
settings"*; `:264` *"Task class … settings — `task_class` snapshotted on `opened`"*; `:804` R-9
*"task class stays a setting"*; Addendum A's R13/R14 sheet requirement (the sheet's task-class field
becomes an optional default); the exit-evidence clause *"a task class no earlier run has used"*
(`docs/plans/conductor-front-door.md`, §F5 / the Proof Pack's cohort check) now reads **per run**.

**Constrains:** the envelope gains `task_class` as a mechanical decoration with provenance;
`ComposerSendContext.TaskClass` becomes the nullable session default; `GovernedRunRequest.TaskClass`
stays required and non-null (`GovernedRunRequest.cs:19, :37`), filled from the envelope; the cohort
key is read per episode (already true — no Watcher change); the deny-list keeps `task_class` (`:289`)
so the model never sets it; `session.json`'s `TaskClass` is the default, labelled so (`:463`).

**Does not change:** DC-110 — a default is an operator-chosen setting, a per-prompt value is the
operator's; neither is a door default, and the provenance is recorded; ADR-0028 (mode is cohort,
never partition); the Work Episode as scoring unit; `ScoreSegment`.

**CONFIDENCE:** Verified for the code shape and DC-110/ADR-0028; **Inferred** for the operator's
words at the time of ruling (relayed; committed with this note) and for the two clauses the Owner
could not open.

**SCOPE EFFECT:** Admits the per-prompt decoration and the compile-line control; changes the sheet
field to optional default; cuts nothing from the Watcher. **F5 remains valid evidence:** the run
carries one prompt whose class the operator chose for that prompt (the sheet is merely where); under
this ruling its provenance is `session-default`, and `GovernedRunRequest.TaskClass` is already per
request.

**CONDITIONS:** (1) The audit entry is committed with this note so the citation resolves. (2) The F5
Proof Pack states the class and where it was chosen. (3) A per-prompt change never rewrites the
session default silently (DM: derive, don't store) — "use as default" is a separate explicit act.
(4) The conductor files the exact path:line of the exit-evidence clause and Addendum A's R13/R14 in
this note when the F5 Proof Pack lands on `main`.

**RECORD AS:** Ruling 70 — task class is per prompt: a mechanical envelope decoration with provenance
(session-default | operator), the sheet's field an optional default, Send refused without one;
supersedes spec `:245, :249(3), :264, :804`; DC-110 and ADR-0028 unchanged; F5 evidence stands.

---


## Archive entry 71 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 829-874; block SHA-256 (base64url, no padding): QXnMS9WWRhHTymdJT6kJF1KbL5_MEZMJGC4ojuo5W0c.

## Ruling 71 — F-3: governed lanes are not toolless; F5 proceeds only with the lane's shell pinned off and the pin observed; the launch pin is the agent-plane's, the spike is Addendum D's; the allow-list is a finding for the operator

**RULING:** (a) The F5 exit run may proceed on `feature/exit-evidence` @ `757af057` **only after**
`AcpLaneClient.NewSessionAsync` sends `_meta.claudeCode.options.disallowedTools: ["Bash"]` for the
governed lane, a unit test asserts that member on the outgoing `session/new` JSON, the run is
attended, and the run's Proof Pack records the outgoing frame, every observed tool-call name, and
`origin/main`'s sha before and after; (b) the standing control is **both**: the P-D5 wire spike
(Addendum D's C1, precondition for any agentic rung) and a typed `session/new` tools argument on the
one `NewSessionAsync` site (the agent-plane's; delivered on the F5 tree, reused by D's C1 with
`tools: []`); (c) `.claude/settings.json:4` is filed as a **finding for the operator**, not a defect
the Owner rules on.

**BECAUSE:** `session/new` today carries only `cwd` and `mcpServers: []` (`AcpLaneClient.cs:164-167`;
`GovernedRunHost.cs:140`); with no `_meta` the adapter gives the SDK the `claude_code` preset
(`acp-agent.js:5883-5884`, `:6008`), resolves the permission mode from
`settingSources: ["user","project","local"]` (`:5856`, `:5962`), and this repository's project
settings allow `Bash(git push:*)` (`settings.json:4`). The lease bounds file writes the seams observe;
it does not bound tools. The operator's user-level and `local` settings are **not recorded** — the
Owner cannot assume they add nothing, which is why the pin is required rather than an attended run
alone. This is not yet an escalation: no irreversible action has occurred and the plan is approved;
**if a lane pushes, or a `Bash` frame appears despite the pin, that is an irreversible action outside
the plan and goes to the human.** `disallowedTools` is honoured in source (`:6007`) and unobserved on
the wire — the Proof Pack's observed tool-call names are the evidence that closes it for F5; the
spike closes it in general.

**CONFIDENCE:** Verified (`AcpLaneClient.cs`, `GovernedRunHost.cs`, `settings.json`, adapter `:5856,
:5883-5884, :5962, :6007-6008`, branch ref). Not recorded: user/local settings; the *"canUseTool is
not guaranteed"* comment the spec cites at `:5883-5884` — the Owner did not see it at those lines.

**SCOPE EFFECT:** Admits one small agent-plane change (a record `{tools?, disallowedTools?}` on
`NewSessionAsync`, two callers) — not a launch-profile abstraction. Freezes: the Phase 1 governed lane
has no shell until a later ruling admits it with its own spike. Cuts nothing from F5's goal.

**CONDITIONS:** (1) The wire test is red-first. (2) A run whose Proof Pack lacks the frame or the
tool-call names is *not recorded*, not passed. (3) For the operator: `Bash(git push:*)` in the
committed project settings is now reachable by any governed lane in a worktree of this repo; keep or
drop is theirs; the lane control makes the lane independent of it either way. (4) Ruling 66's
condition (3) applies to the same run.

**RECORD AS:** Ruling 71 — F-3: F5 proceeds only with `disallowedTools: ["Bash"]` on the lane's
`session/new`, tested and observed in the Proof Pack; standing control = P-D5 spike (D) + typed tools
argument on `AcpLaneClient.NewSessionAsync` (agent-plane); `settings.json:4` filed as an operator
finding.

---


## Archive entry 72 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 875-924; block SHA-256 (base64url, no padding): l89Ib9dAuxhqepTYmSm6HrNcfCF0eAiSy-r12oBpj98.

## Ruling 72 — the operator's decisions filed: budget defaults to the subscription's bound with an optional cap; task class defaults to free-form and changes per prompt; the `git push` auto-allow stays

**RULING:** (a) The session's **budget** is an *optional cap*: its absent state means **bounded by the
subscription**, is the default, and is never a number the operator must type; the operator may
*enforce a cap* deliberately, in the sheet or in session settings. (b) The session's **default task
class is `free-form`** — an explicit, operator-visible value present from the moment a session
opens; any prompt may change its own class (Ruling 70); **Ruling 70's Send refusal for a missing
class is superseded** — no class can be missing. (c) The operator keeps `Bash(git push:*)` in
`.claude/settings.json`; Ruling 71's lane pin is therefore the only control on a governed lane's
shell, and the finding is closed as *decided*, not *fixed*.

**BECAUSE:** The operator's words, verbatim (`al-01M297VC0HTFJP761D9BVE9Z72`): *"budgets should be
max (i.e. limited by my subscription) by default and then optionally I can enforce … I don't know
what I intend to spend often … it is unreasonable for long running work to set a budget proactively
unless in cost capping. When I have a subscription with a cap then I don't need to cap. Also I don't
need to choose a task class … the basic should be free form upon open and then I can change it"* —
and *"1: yes auto-allow"*. These are decisions, filed by the conductor without convening the Owner:
there was nothing to weigh. Consistency: the compiled block still carries six fields and
`SpawnContract.Validate` stays tier-blind and blank-refusing — the budget projection carries the cap
when set and a declared *subscription-bounded* value otherwise (the architecture decides the
representation; derive, don't store); spend is **measured** per turn regardless (IO cost axes, ADR-0029
— recorded, never asserted). A `free-form` class is a legitimate cohort key: it is the operator's
stated default, not a value the door invented (DC-110), and `ScoreSegment(Workspace, TaskClass, …)`
partitions it like any other (ADR-0028 unchanged). Ruling 19's *no system default* intent is met —
the default is the operator's, declared here.

**CONFIDENCE:** Verified (the operator's words; Rulings 56, 70, 71; `SpawnContract.Validate`).
**Inferred:** the exact representation of "subscription-bounded" in the compiled block — A1's to
decide with a falsifying test.

**SCOPE EFFECT:** Supersedes: Ruling 70's *"Send is refused for a prompt with no effective class"*
and its *"optional at create"* framing (the sheet shows `free-form` selected, changeable); Addendum
C's sheet criterion (US-C5: no prefilled numeric budget; the sheet creates on defaults with **zero
required inputs**); Addendum D's budget snapshot (the `ceilings` decoration's `budget` is optional)
and its task-class rows (default `free-form`); D1's `new-session-sheet.html` (budget as a state, not
a number; task class preselected `free-form`) and D2's brief (no refusal state). Ruling 56 stands:
fan-out ceiling and budget are session settings — the budget one now optional. Ruling 71 stands
unchanged.

**CONDITIONS:** (1) If the subscription's own limit is not readable by the product, the budget's
absent state reads *"bounded by your subscription — not measured here"*, never a plausible number.
(2) A per-prompt class change never rewrites the session default silently (Ruling 70 condition 3).
(3) Revisit (a) only if a cost-capping need arrives from the operator — the affordance exists for it.

**RECORD AS:** Ruling 72 — budget is an optional cap defaulting to the subscription's bound; task
class defaults to `free-form` and changes per prompt, no Send refusal; the `git push` auto-allow
stays and Ruling 71's pin is the control.

---


## Archive entry 73 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 925-989; block SHA-256 (base64url, no padding): 6OelKAgyid_lSSMbxo9AMP6_lo1fQz1j35BWCVdOu_U.

## Ruling 73 — the operator's decisions filed: a turn that writes nothing needs no lease; persistence is the tool's purview; a security control gates only the shape it protects

**RULING:** (a) **A turn that writes nothing needs no lease.** A send whose compiled shape is a
*Message* — or a Goal-block whose source text names no write scope — runs as a **read-only turn**:
the lane is opened with every write-capable tool disallowed through Ruling 71's typed
`session/new` argument (at least `Write`, `Edit`, `MultiEdit`, `NotebookEdit`, `Bash` — the
architecture names the exact set from the SDK's tool list), **no lease is derived and none is
required**, and no worktree needs cutting for it. The lease gate (Ruling 42, C17) applies **only**
to a turn whose compiled shape is a write — a Goal-block with a derived write scope — and there it
stands unchanged: derived from the operator's `@mentions` over the editor's source text (Ruling 66),
never typed as a pattern, never universal. (b) **Session persistence is the tool's purview.** The
conversation, its envelopes and the session's state persist automatically under the tool's own
store (`<workspace>/.aide/sessions/<id>/`, ADR-0034) — the operator never names a file, a scope or a
location for the session to exist or to be resumed. (c) **A security control gates only the shape it
protects.** C17's rule — *a lane with no exclusive write pattern cannot be seam-monitored* — is a rule
about lanes that can write; applying it to a turn that cannot write refused straightforward
conversation for no protection gained. The class is registered with this ruling.

**BECAUSE:** The operator's words, verbatim (`al-01M29D65TJN0ZSKC4AZDZ9YVDC`): *"why wouldn't this be
a standard REPL loop between the prompt side and the console … why do I need to define a file …
this is our security part of the constitution being too restrictive in straightforward scenarios. A
turn that writes nothing needs no lease. But session persistence is important — that should be the
tool's purview not the operator's purview."* The enforceable reading of "writes nothing" is *cannot
write*: the tool does not infer from prose that a turn will not write; it **removes the capability**
and derives no lease, so C17's invariant — no lease ⇔ no write capability — holds by construction
(the pin exists: `LaneSessionOptions`, Ruling 71, delivered on `feature/exit-evidence` at
`246b38a3`). A turn that turns out to need writes fails visibly inside the read-only lane, and the
operator adds a mention (or, later, accepts a suggested one — Ruling 69's deferred decoration); the
compile step's shape rule (US-C13; Addendum D §A9) already distinguishes Message from Goal-block,
and this ruling attaches the lease gate to the *write* shape rather than to every send.
Persistence: ADR-0034's envelope store and Addendum A's session store are the tool's; nothing in
either asks the operator for a path, and nothing may.

**CONFIDENCE:** Verified (the operator's words; Rulings 42, 66, 69, 71; `LeaseDerivation.cs:25`'s
*"no lease means no run"* premise, which this ruling narrows to write turns). **Inferred:** whether
a read-only turn runs in the workspace itself or in a throwaway worktree — the architecture decides
(P1 slice), with the constraint that it cuts nothing the operator must clean up.

**SCOPE EFFECT:** Supersedes: `LeaseDerivation.cs:25` *"no lease means no run"* (→ *no lease means
no write capability*); Addendum D's tier rule row R1 (*"the send is refused separately for the
missing write scope"* → the turn runs read-only); Addendum C US-C13's send refusal for a missing
scope (→ applies to a write-shaped turn only; the read-only turn is the default conversation);
Ruling 42's *"nothing derivable means no lease, and no lease means no run"* clause (the derivation
and the refusal of typed/universal leases stand). Admits: a `read-only` turn shape in the compiled
envelope (a projection, like the others), the write-tools pin as the second use of Ruling 71's
argument (the first is `Bash` off for every governed lane; the compile session's `tools: []` is the
third), and one decoration line state (*"read-only — nothing will be written"*). Constrains D2's
design (the lease segment reads *none — read-only* rather than *not derivable*) and P1's slices
(the read-only turn is Coding's first slice, not its last — it is the 80% case's REPL).

**CONDITIONS:** (1) The read-only lane's tool set is asserted red-first on the outgoing `session/new`
frame and observed in the run's Proof Pack (Ruling 71's shape). (2) If a read-only turn is ever
observed writing (a `Write`/`Edit` frame, a dirty tree after the turn), that is an irreversible act
outside the plan and stops at the human; the pin is re-spiked. (3) The class in (c) is registered
with a control the Security lens runs on every finding: *name the shape the control protects; a
shape without the risk is exempt by construction* — a finding that fails to name its shape is
returned, not applied.

**RECORD AS:** Ruling 73 — a turn that writes nothing needs no lease: Message/no-scope turns run
read-only with write tools disallowed and no lease; the lease gate applies to write-shaped turns
only; persistence is the tool's, never operator-declared; a security control gates only the shape
it protects (class registered).

---


## Archive entry 74 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1007-1041; block SHA-256 (base64url, no padding): h41j4ZEgPM9z9jGTghdHq0MIvuVtbW1qcOPop018Fdg.

## Ruling 74 — the session document is a `StreamingThread`; the Console is the reply side of each turn; the split is on demand (D2 items 1, 2)

**RULING:** Amend Addendum C §C1 so the *session document* carries `Layout:StreamingThread` (the
shell stays `HubAndSpoke`/`MultiPanelWorkstation`); amend §B2's earlier-turns paragraph and Addendum
A §A2/§A6/R16's default so the turns live in the thread with the lane's reply folded beneath the turn
that caused it, and the Console split is an on-demand view of the same stream opened at a turn;
Addendum D Part C stands as written. Item 2 is a clause of this ruling, not an erratum.

**BECAUSE:** The two specs contradict each other today — C §C1 `:1288-1291` *"Not adopted …
`Layout:StreamingThread`"* vs D Part C `:782` *"unchanged from Addendum C §C1
(`Layout:StreamingThread` …)"* — so one must move, and the operator's verdicts (as quoted in Ruling
70 and `note-session-design-thread-not-panes` §Why) decide which. Item 2 changes a P0 default
(Addendum A `:104` *"composer pane left, output canvas right"*, R16 `:238-242`) and re-reads Ruling
21's *"the canvas split is IN"* as on-demand; a default-layout change to a P0 requirement is a
ruling, not a wording fix. Ruling 45 (Console-only strip) and Ruling 21's mechanism are untouched —
the split still exists and still has its oracle.

**CONFIDENCE:** Verified for the spec contradiction and the Addendum A default; Inferred for the
operator's verbatims (relayed via the note; consistent with the quote in Ruling 70).

**SCOPE EFFECT:** Admits the thread control (D2 ranked item 1) as the slice's first node. Cuts the
Console pane at rest. Freezes: the split is derived from the turns' events, never a second store
(SC1). Addendum D Part C: no change.

**CONDITIONS:** (1) Ruling 21's red-first oracle is re-pointed, not dropped: the split's rows equal
the folded events of every turn, in order (D2 item 7). (2) The split stays in the F6 cycle and
reachable from the header. (3) Addendum B `:186`'s Score outline is recorded as *superseded by the
jump list*, not silently dropped.

**RECORD AS:** Ruling 74 — the session document adopts `Layout:StreamingThread`; the Console is the
reply side folded per turn; the split is on demand (Ruling 21 honoured as on-demand); C §C1/§B2 and
Addendum A §A2/§A6/R16 amended; D Part C stands.

---


## Archive entry 75 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1042-1076; block SHA-256 (base64url, no padding): kc7CNW6_J7OR64m9osFtBhxJZn8yikeJpy_nKnn3ejw.

## Ruling 75 — the refusal sentence: a blank Not in scope on a goal block is refused tier-blind; a blank Goal or Done when makes a Message (D2 item 5)

**RULING:** The true sentence is *"This prompt is a goal block and needs Not in scope."* — the only
content-gap refusal that exists. *"compiles at T2 and needs …"* is superseded everywhere it appears
(C §C4 `:1381` *"A T2 session needs Done when."*, US-C13 `:741-747`, `DESIGN.md:937`, D1's
`conversation-composer.html` `refused` state, D2's `gaps` state). A blank Goal or Done when is not
refused: the turn is a Message (D §A12.2 `:406`), shown live on the decoration line and spoken at
Send. Under `agentic-advisory`: an unkept Goal or Done when → Message; an unkept Not in scope with
both others confirmed → refused with *keep* offered; the copy *"they send empty"* is true only for
lines whose blankness yields a Message.

**BECAUSE:** `SpawnContract.Validate` refuses a blank `not_in_scope` for any block with no tier input
(`GoalBlock.cs:131-134`), and D's shape projection makes a block exist only when Goal and Done when
are both non-blank (`:406`; §A9 P; enumerated input (3) *goal filled, done_when blank → R0*). So
"needs Done when" can never fire and "at T2" is never the reason. US-C13's *"empty Goal, Done-when
or Not-in-scope … refused on every gap at once"* is the older reading and is amended by
substitution.

**CONFIDENCE:** Verified.

**SCOPE EFFECT:** Cuts three refusal strings to one. Amends Flow D-1 `:716` (*T2 content gap* → *goal
block with blank Not in scope*), US-C13's falsifier (*a Goal-block send with a blank Not in scope
succeeds*), and D1's/D2's mockup states (a `gaps` state has exactly one gap). Ruling 73 unchanged: a
goal block with no mention still runs read-only and still needs its three lines.

**CONDITIONS:** (1) The send-gate test asserts both halves: blank Not in scope on a block → refused;
blank Done when → Message, not refused. (2) The shape demotion is announced (SC9's *"…as a message,
tier T0"*) — a silent demotion is the falsifier.

**RECORD AS:** Ruling 75 — the content-gap refusal is *"This prompt is a goal block and needs Not in
scope."*, tier-blind; a blank Goal or Done when yields a Message, never a refusal; *"compiles at T2
and needs…"* superseded in C §C4, US-C13, DESIGN.md and both mockups.

---


## Archive entry 76 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1077-1107; block SHA-256 (base64url, no padding): DiYOoQ7-lWujB23uX2hdSHENz9etJEi8Uyccw2QfJ7g.

## Ruling 76 — one degraded-rate floor; the latency floor is struck as a floor and reported as a measurement (A1 item 8)

**RULING:** The degraded-rate floor `(timed_out + malformed + unavailable) / every called row ≤ X`
stands as the one floor on this quantity, with **X = 5 %** as its first value; §A14.4's
`latency_p95 ≤ 60,000 ms` is struck as a floor and becomes a reported measurement — p50/p95 over
succeeded rows, timed-out rows counted as right-censored beside `n_measured / n_total` — with no
latency floor until 50 measured compiles, then a floor set from the measurement and revised only
stricter.

**BECAUSE:** With `bound_ms = 60000` (§A10.2 `:324`), a p95 ≤ 60 s over every row is a ≤ 5 %
timeout-rate floor in disguise (ADR-0036 `:233-235`), and over succeeded rows only it is vacuous —
no completed call exceeds the bound. Two floors on one quantity is two definitions of one measure
(DM: derive, don't store twice). Taking the stricter of the two readings (5 %, not 10 %) is what
"floors only stricter" (§A14.4; ADR-0036 `:108`) permits; loosening timeouts to 10 % would thin a
floor.

**CONFIDENCE:** Verified for the overlap; Inferred for the number (a first value under IO7, like
N = 50).

**SCOPE EFFECT:** Amends §A14.4 and ADR-0036's floor table; §A16's 15 s p95 stays a target. Nothing
else moves.

**CONDITIONS:** X lives in the host-compiled floor table only (ADR-0036 `:104-106`), never on
`opened.constants`.

**RECORD AS:** Ruling 76 — one degraded-rate floor, X = 5 % first value (the stricter reading);
`latency_p95 ≤ 60 s` struck as a floor, reported censored until measured; §A14.4 and ADR-0036
amended.

---


## Archive entry 77 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1108-1139; block SHA-256 (base64url, no padding): EilAM1ANhaiAmbalRIY_O16Wix1U7ARTn8G4ZTXADKg.

## Ruling 77 — gestures while something is in flight: no Send-now during `preparing`; one governed run at a time per session (A1 item 7; D2's send-while-running gap)

**RULING:** (a) There is no *Send now* during `preparing`: the gesture stays ignored with its reason
(§A10.1 `:315`; US-D5 `:551`); the operator waits or presses **Cancel**, which yields
`prepared — compiled mechanically — cancelled` and one more gesture sends the mechanical envelope;
Cancel's description reads *"Cancel — send without the model's lines"*. (b) A Send while a turn
runs or waits is refused with a reason naming the turn (*"b1 is running; the next turn waits for
it."*): **one governed run at a time per session** in Phase 1 — an Owner extension, marked,
reversible.

**BECAUSE:** (a) Send is the *confirmation* of a prepared turn (§A11 `:369`), and a prepared turn
does not exist until the call resolves; the mechanical envelope being complete does not make it the
turn the operator will confirm. US-D5's falsifier already names *"a submit of a half-prepared
envelope"*. A third affordance beside Cancel and wait is speculative generality. (b) No spec
sentence exists (D2 §9; the note's Inferred item); a queue is state nobody asked for; the refusal is
the smallest correct rule and costs nothing to reverse.

**CONFIDENCE:** Verified for (a); Inferred for (b) — the run host's concurrency was not read.

**SCOPE EFFECT:** Cuts *Send now*. Admits three refused-gesture states (preparing · running ·
waiting) as rows of the STA test (§B5). Freezes queued sends out of Phase 1.

**CONDITIONS:** (1) Each refused gesture is announced as a status with its reason (SC6), never
silent. (2) If Addendum A's run model later admits parallel runs per session, (b) is re-read as
*"queued after b1"* with a `queued` outcome and nothing else moves.

**RECORD AS:** Ruling 77 — no Send-now during `preparing` (wait or Cancel, then Send); one governed
run at a time per session, a Send while a turn runs or waits refused with the turn named (Owner
extension, reversible).

---


## Archive entry 78 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1140-1176; block SHA-256 (base64url, no padding): BAsR6x9ND5xsq6sdTf96zfsPVoHQPqXGPMyNMZ1KzU4.

## Ruling 78 — where spend renders, and what an enforced cap does (A1 item 9; D2 item 4's cap)

**RULING:** Spend renders at two grains, both folds over the store and never stored: **per turn** on
the reply side's outcome line (tokens in / cached / out · requests · duration, from the run's
`RunEventCost` and, for the compile, `called.cost` in *what was read*); **per session** in the
session header's budget state (*"12,400 tokens this session · bounded by your subscription"* /
*"38,900 of 40,000 · cap enforced"*). Not on the decoration line — decorations are inputs to a
compile; spend is an outcome. An **enforced cap** (Ruling 72) never refuses: a new turn does not
start once measured session spend has reached the cap without asking in-thread (SC7's `capask`); a
running turn is not stopped by the cap in Phase 1 and its outcome line reports the overrun; the copy
never predicts a turn's spend — *"would pass it"* becomes *"has reached the cap you set; allow this
turn, raise the cap, or stop"*.

**BECAUSE:** Ruling 72 makes spend *measured regardless* and the budget optional, so the header is
where the operator's question "how much this session" is answered against the cap state (IO2 cost
axes); the per-turn number already sits in D2's outcome-line counts (`DESIGN.md:1110`). "Would pass"
is a prediction with no emitting source (IO: never a plausible number); "has reached" is a
measurement. Mid-run stopping needs a pause on the run host the spec has not built — Ruling 26c's
*validated, not enforced* parity holds inside a turn.

**CONFIDENCE:** Verified for the spec and design facts; the cap semantics are an Owner extension of
Ruling 72, marked.

**SCOPE EFFECT:** Admits the header's budget state and the per-turn counts as the two spend
surfaces; cuts a spend segment from the decoration line; freezes mid-run cap stops out of Phase 1.
Amends the sheet's help copy (`new-session-sheet.html:261`, `DESIGN.md:1153`, `:1151`).

**CONDITIONS:** (1) Absent `usage` on the wire renders *not recorded*, never 0 (US-D10). (2) The
cap's help copy states the guarantee truthfully: *"a new turn will not start past it without asking;
a running turn finishes."*

**RECORD AS:** Ruling 78 — spend renders per turn on the outcome line and per session in the
header's budget state, both derived; an enforced cap asks in-thread before a turn starts once
measured spend has reached it, never refuses, never stops a running turn in Phase 1, never predicts.

---


## Archive entry 79 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1273-1316; block SHA-256 (base64url, no padding): oP4MINKixAcjtpOWp9bMZDOr4hnRKvXo5W4ZNzNv_Nk.

## Ruling 79 — the operator's decision filed: Ruling 51 relaxed — Addendum C/D code branches from `main` now; F5's tree is frozen for its run; the lane pin is carried onto `main` ahead of the F5 merge

**RULING:** (a) The implementation of Addenda C and D starts from `main` **now**; Ruling 51's
*"code from `main` only after `feature/exit-evidence` merges"* is superseded. (b) `feature/exit-evidence`
is **frozen at `135e05e1`** until the operator's attended exit run: it does not merge `main` again
before the run, its Release build (`1.0.0+135e05e1…`) is the binary the run uses, and its exit
evidence cites that sha — the shell it measures is the shell it was built for, which is what Ruling
51 protected. After the run, F5b merges `main` into the F5 tree (never rebases — DC-128), discharges
the clauses, and merges F5 into `main`. (c) The two lane-pin commits (`246b38a3`, `135e05e1` —
`LaneSessionOptions`, the governed `Bash` pin, the `session/new` frame recorded on the normal path;
code, tests, their notes and Proof Pack; **not** the frozen oracle, **not** `ConductorEntry.cs`) are
**cherry-picked onto `main`** so that CV-0's read-only pin, CV-3's `tools: []` and PD-5 reuse the
one typed argument; the coordination plan's S0 becomes this cherry-pick, and the F5 merge moves to
the converge step.

**BECAUSE:** The operator's words (`al-` entry of 2026-09-11, session `conductor-addendum-c`):
*"keep going — relax ruling 51 … let's get all of this stuff implemented so I can do deeper user
testing with a more complete build."* Ruling 51's reason was that a run taken against a changed
shell would measure something Addendum A did not specify; freezing the F5 tree at a named sha
preserves that guarantee without holding every downstream track behind a gesture the operator has
deferred. The cherry-pick is safe by inspection: the two commits touch `AcpLaneClient.cs`,
`GovernedRunHost.cs`, `WorkbenchDiagnostics.cs`, their tests, docs and derived views — the oracle
`tools/verify-front-door-exit-evidence.py` is not in either (checked with `git show --name-only`).
Their tests ran green on the F5 tree (Core AgentPlane 182/182, App Conductor 12/12) and run again on
`main` at the pick.

**CONFIDENCE:** Verified (the operator's words; the commits' file lists; the tests on the F5 tree).

**SCOPE EFFECT:** Supersedes Ruling 51's ordering clause; keeps its measurement guarantee by the
freeze. The coordination plan (`docs/coordination/addendum-cd.md`) reads: S0 = cherry-pick the lane
pin; S1, S2, W1… unchanged; the F5 merge joins the converge step. F5b's evidence gains one line: the
tree's sha and the fact that it was frozen while `main` moved.

**CONDITIONS:** (1) The cherry-picked tests are green on `main` before anything branches from it.
(2) If the F5 run is taken and its evidence cites any sha but `135e05e1`, the freeze was broken and
the run is *not recorded*. (3) The F5 tree's `git merge main` happens only after the run's
`exit-evidence.json` exists.

**RECORD AS:** Ruling 79 — Ruling 51 relaxed: Addendum C/D code from `main` now; F5's tree frozen at
`135e05e1` for its run; the lane-pin commits cherry-picked onto `main` as S0; the F5 merge moves to
converge.

---


## Archive entry 80 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1327-1342; block SHA-256 (base64url, no padding): EUVBsmn6yNbtVSosB-o5pjGCmAiM8BtNSO2VxSY36ZI.

## Ruling 80 — the editor's rest height is derived from the thread's need: it fills the body at 0 turns and rests at 280 px once the thread has turns; `ComposerShare` is retired

**RULING:** Operator: *"should be a larger window size so that the default isn't scrolling."* The composer's share of the session document is **computed, not a constant**. With **0 turns** the thread is its two-line empty caption (`DESIGN.md:1144`) and the editor takes the rest of the body — no scrollbar before typing. With **≥ 1 turn** the editor's **rest height is 280 px**; it scrolls only past that; the thread takes the remainder; the 130 px floor remains the floor under a small window.

**BECAUSE:** Today `SessionDocumentSurface.ComposerShare = 0.45` (`:45`) sets `Composer.BeltHeight` (`:884`) regardless of what the thread holds, so an empty thread keeps ~55 % and the editor sits at `EditorFloor = 130` (`ComposerSurface.cs:231`). `DESIGN.md:1087` (*"the editor's top edge equal at 1, 5 and 40 turns"*) says nothing about 0 turns; `:1097` (*"≥ 130px, ≤ 280px then scrolls"*) named 280 as a ceiling reached only by growth — it becomes the rest size. Finding, not scope: `composer.html:35-36` says `min-height: 110px` while the host says 130 — two definitions of one floor (DM-A).

**CONFIDENCE:** Verified (the constants, the belt, the DESIGN rows); the screenshots as described.

**SCOPE EFFECT:** Amends `DESIGN.md:747` (*"≥ 45 % of the zone height"*) and `:1097`; retires `ComposerShare`; keeps CV-1's belt mechanism (DS-1 Q14) with a derived value. **Lane: Conversation** (`SessionDocumentSurface.cs`, `ComposerSurface.cs`, `composer.html`); the two `DESIGN.md` rows by seam request to the Shell lane.

**CONDITIONS:** Red-first at the startup size: 0 turns → no vertical scrollbar, editor height = body − chrome − caption; 1 and 40 turns → equal top edge, editor 280. One floor constant, read by both the host and the page.

**RECORD AS:** Ruling 80 — the editor fills the body at 0 turns and rests at 280 px with turns; `ComposerShare` retired, `DESIGN.md:747/:1097` amended; Conversation lane.

---


## Archive entry 81 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1343-1358; block SHA-256 (base64url, no padding): 7pwxmLNGAafMzmmGORmewFk_M9oZIcvxmI33Ub6jkRg.

## Ruling 81 — the Console's row grain is the message, never the wire chunk; Ruling 74 condition 1 re-pointed to one `Coalesce` both views read

**RULING:** Operator: *"console output is too fine grained."* One pure function, `Coalesce(turn.Events)`, folds consecutive `agent.msg` chunks (and `agent.thought`, Ruling 82) into **one row per message**, breaking at any other kind; a coalesced row carries the first chunk's timestamp, the lane, the joined text and *n chunks*. `tool.call`, `tool.result`, `permission.request` and `acp.*` rows stay one per event. **Ruling 74 condition 1 is amended:** *"the split's rows equal the folded events of every turn, in order"* → *"the split's rows equal `Coalesce(turn.Events)` of every turn, in order, and the thread's reply side renders the same `Coalesce` output."*

**BECAUSE:** `ConsoleSurface.Derive` emits one `Line` per `EventLine` (`ConsoleSurface.cs:125-140`) while `RunChannelSessionThread.Append` already concatenates `agent.msg` into `Reply` (`:132-135`): the two views of one stream use two grains today. `ConsoleStreamModel.TextOf` states the rule — *one derivation, two readers* (`:254-258`, DM7). The raw chunks stay in the run channel: the mapper's *"nothing is dropped, ever"* (`AcpRunEventMapper.cs:22-25`) is untouched; *Open the log* reaches them.

**CONFIDENCE:** Verified.

**SCOPE EFFECT:** Ruling 74's identity oracle (M1) re-pointed, not dropped; SC1 stands (*"a view of the same stream … never a second store"*). **Lane: Conversation** (`ConsoleSurface.cs`, `RunChannelSessionThread.cs`, `SessionDocumentSurface.cs`).

**CONDITIONS:** (1) M1 red-first: `Rows == heading + Coalesce(events)`. (2) A message interrupted by a tool call is two rows — the boundary is the interleaving. (3) The chunk count is rendered, never asserted.

**RECORD AS:** Ruling 81 — Console rows are messages, not chunks; Ruling 74 condition 1 re-pointed to `Coalesce(turn.Events)`, one function read by thread and split; Conversation lane.

---


## Archive entry 82 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1359-1374; block SHA-256 (base64url, no padding): 8zAHxoZM98R2eHCUul23pSmlYiYbjKxbmqV6gSnSJcs.

## Ruling 82 — "the conversation" is the reply side's items in event order: prose, reasoning, tool call+result, outcome; `agent_thought_chunk` becomes a mapper row; Ruling 74's one-fold rule holds and today's thread violates it

**RULING:** Operator: *"the output should show the conversation and reasoning — just like in CLI — seems like it shows results and tool calls instead."* In ACP vocabulary the conversation per turn is, **interleaved in event order**: (1) assistant prose — `agent_message_chunk` → `agent.msg`, coalesced (Ruling 81), rendered as markdown, no link activation (`DESIGN.md:1116` stands); (2) reasoning — `agent_thought_chunk`, **today unrecognised** (falls to `acp.session.update.agent_thought_chunk` with an empty body, `AcpRunEventMapper.cs:35-40, :97`) → a new row `agent.thought`, coalesced, rendered dim and collapsible, never announced; (3) each `tool.call` with its `tool.result` as one inline item (title · status · detail on demand); (4) the outcome line. `acp.*` frames (`usage_update`, `available_commands_update`, `acp.result`) are **not** conversation — they are Console evidence; usage feeds Spend (Ruling 78).

**BECAUSE:** The thread renders `Reply` as one plain-text blob plus *N events* collapsed (`RunChannelSessionThread.cs:276-295`; `DESIGN.md:1116-1117`) — two projections of the same events, which is exactly *"results and tool calls instead"*. Ruling 74's rule — one fold, rendered in the thread and unfolded in the Console — **holds**; the thread simply does not render the fold. The corpus has **no** thought chunk (`spikes/acp-subscription-lane/frames/PROVENANCE.md:101-104`), so the `agent.thought` row's shape is Inferred from the schema until a frame is captured.

**CONFIDENCE:** Verified for the mapper and the thread; Inferred for the thought frame's shape.

**SCOPE EFFECT:** Amends `DESIGN.md:1116-1117` (the reply side is the conversation; only non-conversation kinds fold). Adds one mapper row — *"adding a kind is adding a row"* — with the 88-frame round-trip kept green. **Lane: Conversation** (mapper row as its AgentPlane seam).

**CONDITIONS:** (1) Capture a real `agent_thought_chunk` frame before the row lands (Spike Protocol). (2) Reasoning text is never spoken (SC9). (3) Ruling 87 lands first.

**RECORD AS:** Ruling 82 — the conversation = prose · reasoning · tool call+result · outcome in event order; `agent.thought` mapper row; thread renders the fold inline, `acp.*` stays Console evidence; Conversation lane.

---


## Archive entry 83 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1375-1390; block SHA-256 (base64url, no padding): dfXkZnNsXjAcXjUNfhey1gF0M-bXpNzKbxWbQizPKDA.

## Ruling 83 — a new session lands docked in Coding's Left zone; Ruling 47's maximize-on-create is superseded by the operator's own gesture

**RULING:** Operator: *"new sessions should default into the left dock."* In Coding a **newly created** session document opens in the **Left** zone, **docked, not maximized**; reopen is unchanged. **Ruling 47's *"ratify maximize-on-create"* is superseded** — the operator's later gesture (moving the maximized document, refused) is the decision. `workbench.maximizePane` (Ctrl+K, Z) remains the on-demand whole-tree.

**BECAUSE:** Ruling 47 filed the operator's earlier *"full window view"*; their newer words and act overrule it. `NewSessionPlacement.GiveItTheWholeTree` (`:57-58`) collapses every sibling zone, and the refusal they hit — `RefusedReconcileAnnouncement` (`WorkbenchShell.cs:1836-1846`) — fires precisely because *"a collapsed tool zone that still holds panes is not rendered, so it is absent from the view the reconcile reads"*: maximize-on-create made every subsequent drag refuse. Ruling 60's frozen default (*"Left = Terminal sessions, Bottom = one terminal, Center = empty state"*) is re-cut with Ruling 84: **Left = session documents (empty until one opens) · Center = empty state · Bottom = one terminal**; US-C6's caption falsifiers stand.

**CONFIDENCE:** Verified (placement, the refusal path, `ZoneLayout.CodingDefault :193-206`); the screenshots as described.

**SCOPE EFFECT:** Ruling 47 condition 1's oracle re-pointed: create → Left, `Maximized == null`; reopen unchanged. The `session-document` zone rule and `CodingDefault` change; `NewSessionPlacement` retires. Finding, not scope: the reconcile's blindness under a maximized stack stays a Shell-lane defect class. **Lane: Shell** (`ZoneLayout.cs`, `SurfaceContentFactory.cs`, `MainWindow.xaml.cs:287-294`; `NewSessionPlacement.cs` by seam with Conversation).

**CONDITIONS:** (1) Coding's Left `DefaultExtent` fits the thread's 96ch measure (`DESIGN.md:1066`) at the startup size — measured. (2) Center's empty copy never reads *"No session open"* while one is open at Left.

**RECORD AS:** Ruling 83 — a new session docks in Coding's Left zone, not maximized; Ruling 47 superseded, its oracle re-pointed; Coding default re-cut with Ruling 84; Shell lane.

---


## Archive entry 84 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1391-1406; block SHA-256 (base64url, no padding): bJN3aEuHBAbhxWYTELsYkWdp7-xsb7mNTPWFhAPxUgo.

## Ruling 84 — Coordination is a fourth Perspective (a docking host); the five Loomkeeper kinds move to it as a set; Coding stops admitting them

**RULING:** Operator: *"the ledger-leaderboard-sessions-board views should be tied to a different left bar icon — coordination."* **Coordination is a fourth Perspective**, not a full-window surface: row `("coordination", "Coordination", 4, DockHost, "perspective.coordination")`, Ctrl+4, a rail icon D1 names, host C via `DockHost.Create`, slot file `<layout>.coordination.zones.json`, a derived menu by construction. Allow-list: `sessions`, `board`, `leaderboard`, `ledger`, `daydreams` — **as a set**; **Coding admits none of them.** Default (Inferred; D1 may re-arrange with the operator): Left = Terminal sessions · Center = Ledger · Leaderboard · Message board · Right empty · Bottom collapsed · Daydreams via menu.

**BECAUSE:** Ruling 60's CONDITIONS said exactly this: *"Re-home the five as a set, in one ruling, if the operator names a fleet/observation use case (a UC5)."* The five are dock panes (`SurfaceContentFactory.cs:223-248`); a full-window composite would re-implement the zone layer for one body (ADR-0031's rejected alternative). ADR-0032 rule 1: *"A new host perspective is a new file, never a schema field"*; rule 2's drop-with-report on the pre-C Coding envelope is what removes the operator's centre tabs — reported, naming Coordination. AR3 is met: the item has content. Daydreams is the Owner's extension of the operator's four (same watcher; Ruling 60 binds the set).

**CONFIDENCE:** Verified; the default arrangement Inferred.

**SCOPE EFFECT:** Amends Ruling 50's closed set and Addendum C page one, §A7 (a fifth column), US-C1 (*"exactly three"* → four), §B4, §A7 *"Excluded by intent"*; ADR-0030 (+1 row), ADR-0031 (a third composition), ADR-0032 (a third file). Ruling 60 superseded for placement; Ruling 62's caption unchanged; Tests still reserved. **Lane: Shell — new slice SH-4.**

**CONDITIONS:** US-C2 identity over four bodies; P-4's `private_bytes_delta` measured for host C; ADR-0032 test 1 extended with the five kinds dropped from Coding.

**RECORD AS:** Ruling 84 — Coordination is a fourth perspective (host C, Ctrl+4, own slot); the five Loomkeeper kinds re-homed as a set, Coding stops admitting them; Ruling 50/60, C page one/§A7/US-C1/§B4, ADR-0030/31/32 amended; Shell lane SH-4.

---


## Archive entry 85 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1407-1422; block SHA-256 (base64url, no padding): dyN0ZZ2pBITz4Ik4kYi7erZveqoWI-SLuh3YS42hshc.

## Ruling 85 — `rev rev-1`: the product attaches a fixture revision; the status prints a recorded revision or nothing

**RULING:** The artifact revision the shell attaches is the workspace's **observed HEAD** (`GitFacts`, `WorkbenchShell.cs:2662-2664`) or *not recorded*; `"rev-1"` leaves the product path (`AttachWorkspace(… artifactRevision = "rev-1")`, `WorkbenchShell.cs:596`; `MainWindow.xaml.cs:183-185` passes none). The pane status prints `rev <value>` only for a recorded value, never a placeholder.

**BECAUSE:** `EvidencePaneViewModel.cs:172-173` formats `rev {SourceRevision}`, and `SourceRevision` is the attached revision — so the label doubles a value that already carries the prefix, and the value is a fixture default naming a revision of nothing (DC-110's shape: a door default read as a measurement). Not recorded: which surface hosted this status in a Coding layout that admits no `view` — the slice names the writer.

**CONFIDENCE:** Verified for the format and the default; the host surface not recorded.

**SCOPE EFFECT:** T0. **Lane: Shell** (`WorkbenchShell.cs`, `MainWindow.xaml.cs`; `EvidencePaneViewModel.cs` added to the Shell lane's §2 rows by the conductor).

**CONDITIONS:** Red-first: attaching with no revision renders *rev not recorded*; tests pass a revision explicitly.

**RECORD AS:** Ruling 85 — `rev rev-1` is a fixture default in the product path; attach the observed HEAD or *not recorded*; Shell lane, T0.

---


## Archive entry 86 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1423-1437; block SHA-256 (base64url, no padding): w0uLzgSpOExeFvLDxOLCps95WNkZ6dY-IGjelLL8zkg.

## Ruling 86 — a refusal status dwells until superseded or for a bounded time; it is not the record

**RULING:** A status announcement (the refusal form included) is **cleared** by the next announcement, by the next applied layout operation, or after a bounded dwell the design sets (Inferred first value: 10 s; a refusal may dwell longer than a confirmation). The live region already spoke it (SC 4.1.3 at speak-time); the record is `WorkbenchDiagnostics.LayoutMutation`, not the strip.

**BECAUSE:** `IWorkbenchAnnouncer.Clear`'s own remark: *"A status message has no natural end — it sits there until something else happens"* (`WorkbenchAnnouncer.cs:37-38`); its only caller is `workbench.clearStatus` (`WorkbenchController.cs:107-120`). Nothing else happened after the operator's refused drag, so the sentence outlived every screenshot.

**CONFIDENCE:** Verified for the mechanism; the screenshots as described.

**SCOPE EFFECT:** T0; no new control, no setting. **Lane: Shell** (`WorkbenchAnnouncer.cs`, the status strip).

**CONDITIONS:** The dwell never truncates the spoken announcement; `Status cleared.` behaviour unchanged.

**RECORD AS:** Ruling 86 — status announcements clear on supersession or after a bounded dwell; the log is the record; Shell lane, T0.
---


## Archive entry 87 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1438-1453; block SHA-256 (base64url, no padding): BKZrh2SHyw5KUqoepO1hSnP64Ue8Oj3k8LUEJ6kjJsk.

## Ruling 87 — mojibake on the reply: the engine process's streams are UTF-8; fix first, red-first

**RULING:** `AcpEngineProcess` sets `StandardInputEncoding`, `StandardOutputEncoding` and `StandardErrorEncoding` to UTF-8 (no BOM) at start; a red-first test round-trips a frame carrying `—` and `§` through the reader.

**BECAUSE:** `â€"` and `Â§` are the UTF-8 bytes of `—` (E2 80 94) and `§` (C2 A7) decoded as a single-byte code page. `ProcessStartInfo` at `AcpEngineProcess.cs:116-124` redirects all three streams and sets **no encoding** (Verified absent); `Output => _process.StandardOutput` (`:76`) reads with the platform default — the console code page on Windows (**Inferred**: not run by the Owner; the symptom matches exactly). ACP is newline-delimited UTF-8 JSON. A defect, not a floor trip: no byte is lost, and nothing durable holds replies (`RunChannelSessionThread` — *"nothing durable"*), so there is nothing to migrate.

**CONFIDENCE:** Verified for the absence; Inferred for the runtime code page.

**SCOPE EFFECT:** T0, lands before Rulings 81/82. **Lane: Conversation** (`AcpEngineProcess.cs` is its file).

**CONDITIONS:** The test fails on `main` before the change (record the red run). Register the class: *a redirected child stream read with the platform default encoding*.

**RECORD AS:** Ruling 87 — engine process streams are UTF-8, red-first with `—`/`§`; class registered; Conversation lane, T0.

---


## Archive entry 88 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1468-1483; block SHA-256 (base64url, no padding): f9O5s3J7Uz1KO2YukJtqjZQBfXobDiNz-L5PmFI6lFw.

## Ruling 88 — Coding's default Bottom is collapsed (the operator's `Bottom (1)`); the terminal is on demand; the "≥ 3 turns" row becomes a per-viewport measured threshold

**RULING:** Operator's evidence: all five screenshots (09:27–09:33) show *Bottom (1)* collapsed. **(c) adopted**: `CodingDefault` Bottom = one terminal, `Collapsed: true`. (b) not adopted — SH-4.3 struck; (a) stays deleted. Ruling 83's re-cut *"Left = session documents (empty until one opens) · Center = empty state · Bottom = one terminal"* becomes *"… · Bottom = one terminal, collapsed"*. `DESIGN.md:1107` *"≥ 3 at rest"* becomes: *"at 1440 × 900 (session at Left, Bottom collapsed, editor at 280): ≥ 1 at rest; at 2560 × 1600: ≥ 2; the row prints the viewport and threshold it applied"*; the ≥ 2/≥ 1 sub-cases hold at ≥ 1. D3's *"previous turn's outcome line pinned"* is cut — a new mechanism measured at +0 turns.

**BECAUSE:** Ruling 83's logic (the gesture is the decision) and §2c (120 px collapsed, 0 px with the terminal across). (b) is geometry for a terminal the operator does not keep open. But (c) is the shape the reconcile refuses: `WorkbenchShell.cs:1830-1834` *"a collapsed tool zone that still holds panes is not rendered … the surface-set guard … refuses the whole reconcile"*; `ZoneBackedLayoutService.cs:139` `Rendered(z) => !Collapsed && !IsEmpty`. The default would refuse every drag — finding 4 by another route.

**CONFIDENCE:** Verified (refusal path, `CodingDefault :193-208`); the turn counts are mockup measurements — Inferred until the WPF tree measures them.

**SCOPE EFFECT:** F-1 promoted from finding into SH-4.2: `ReconcileTests.ADragWhileAZoneIsCollapsedHoldingPanes_IsApplied`, red-first. L1 → `CodingDefault_IsLeftEmpty_CenterEmpty_BottomOneTerminalCollapsed`; new L6 `AtStartupSizeDockedLeftBottomCollapsed_TheThreadHoldsOneTurn_WithTheEditorAt280` (the IA lens's clear condition). Mockup Layout axis keeps *bottom-collapsed* only. A-9 (30 vs 24 px) stays should-fix-next. **Lane: Shell (SH-4.2)**; CV-5.4's R-oracles read the row's values.

**CONDITIONS:** (1) O-2 passes with the default Bottom collapsed-holding. (2) The terminal is one gesture away. (3) The row's numbers are replaced by measured ones at the join.

**RECORD AS:** Ruling 88 — Coding's default Bottom is collapsed (one terminal, on demand); Ruling 83's re-cut amended; (b) struck; DESIGN.md "≥ 3 turns" row becomes a per-viewport measured threshold; F-1 promoted into SH-4.2; Shell lane.

---


## Archive entry 89 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1484-1505; block SHA-256 (base64url, no padding): h74CuBie9v9fpOO-i4ndwm-5wpk9e6DSlaxIhwnFjFM.

## Ruling 89 — the Console split with the session at Left is a `Console — <session>` document in the Center zone; one per session; it closes with the session

**RULING:** The split is a **document** — kind `console`, identity `console:<sessionId>`, caption *Console — <session>* — opened on demand into the **Center** zone, never inside the Left pane. One per session: a second toggle focuses it. It closes when its session document closes. It is not re-homed when the session moves; if the session is itself in the Center, the Console opens as a sibling tab in that stack. Opening it while the session is maximized restores the tree (Inferred; D1 draws it).

**BECAUSE:** Ruling 74: *"the Console split is an on-demand view of the same stream opened at a turn"* — a view of a document's fold is a document, not a tool pane; a tool zone would outlive its session. The Left pane at 673 px yields a 224 px Console (IA-6, Verified CSS). D3 rendered this home (`session-conversation.html:1168`); the IA lens met it pending my word. The Left pane's geometry is untouched, so `DESIGN.md:1107` *"≥ 1 with the Console split"* holds at 1440 × 900 under Ruling 88.

**CONFIDENCE:** Verified for Ruling 74's text and the mockup; WPF close/move behaviour Inferred until C5.

**SCOPE EFFECT:** C5 asserts: opens in Center as a `console` document; `console:<id>` count ≤ 1; the Left stack never contains it; closing the session closes it. Rulings 21/74 extended, not amended. Lane by seam: the surface's content is CV-5.2 (Conversation); the kind's zone rule/factory row, if one is required, is SH-4.2's (Shell) — CV-5.2's must-not-touch stands.

**CONDITIONS:** No second store — the document reads the thread's `Coalesce` rows (Ruling 81). The Center's empty copy yields to the Console tab while open.

**RECORD AS:** Ruling 89 — the Console split is a `Console — <session>` document in the Center zone, one per session, closing with the session; Rulings 21/74 extended; C5's assertions fixed; content CV-5.2, zone rule SH-4.2.

---

**Filing note (Rulings 88–89).** The IA lens's Blocker (IA-1) clears on Ruling 88; its stated condition ("must measure ≥ 1 turn with the editor at 280") is L6.

**Filing note (SH-4.2, 2026-09-13 — for the conductor's ratification).** Ruling 89's *"a second toggle focuses it"* is honoured by the **verb** (`session.console`, the View menu, a turn's *Open the log*), not by the header's ToggleButton: hosted, the toggle's state is the Console document's open state and its second press **closes** it — the UX & Accessibility lens's Blocker on the slice (a ToggleButton that never releases lies to the UIA Toggle pattern, WCAG 4.1.2). The count of `console:<id>` stays ≤ 1 on every path. The call and its one-line reversal are `docs/notes/console-toggle-closes-on-second-press.md`; the evidence is `docs/proof/coding-recut-left-dock.md` Claim 8. Ruling 88's premise that the collapsed default *"would refuse every drag"* was measured wrong for the Bottom (never pre-seeded, so kept) and right for the Left/Right; the same oracle found a raw-count tie that moved the session — Claim 5 of the same pack.

---


## Archive entry 90 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1506-1523; block SHA-256 (base64url, no padding): uTOExzfJq0BBtNGTDvGqhASEDawRag-BKa1OfQuw1eI.

## Ruling 90 — the header's Console toggle closes the Console document on its second press; the verb focuses it (Ruling 89 amended); Ruling 88's premise corrected

Issued by the **Owner** (`fable`) at `main` `3e5b04f6` on SH-4.2's recorded deviation (`docs/notes/console-toggle-closes-on-second-press.md`).

**RULING:** Ratify the deviation. Ruling 89's *"One per session: a second toggle focuses it"* becomes *"One per session: the header toggle's state is the document's open state — a second press closes it; a second run of the verb `session.console` (View menu, palette, chord) or a turn's *Open the log* focuses the one open console."* Ruling 89's substance — count of `console:<id>` ≤ 1 on every path — is unchanged.

**BECAUSE:** The control is a `ToggleButton` (`SessionDocumentSurface.cs:999`), driven from `Checked`/`Unchecked` with `ReflectConsole` non-dispatching (`:1006-1019`, `:230`); a toggle whose second press never releases reports `ToggleState` On while `IToggleProvider.Toggle` changes nothing — a role/value lie under WCAG 4.1.2, the UX & Accessibility lens's Blocker, cleared in loop 2 with the deviation *"acceptable from the UX side, explicitly"* (proof pack §Reviews). The oracle presses through the UIA pattern itself (`ConsoleSplitPlacementTests.cs:39-40`), so the fix is measured, not asserted. The alternative — a plain Button — is a control-type change in a Conversation-lane file beyond SH-4.2's seam, and loses the honest open-state the toggle now carries. **Ruling 88's premise is corrected:** *"the default would refuse every drag"* was wrong for the Bottom (never pre-seeded, so kept — but mis-anchored on a raw-count tie, *Expected Left, Actual Center*) and right for Left/Right; 9 of 10 pre-fix reconcile rows were red (Claim 5, `red-run-core-reconcile.txt`). Ruling 88's outcome stands; its BECAUSE overstated the mechanism.

**CONFIDENCE:** Verified (note, filing note, Claim 5/8, §Reviews, the handlers, the oracle's pattern press).

**SCOPE EFFECT:** Ruling 89 amended as above; Rulings 21/74 unchanged. No plain-Button rework. Finding 5 (`CurrentRegion` reports `Split` for the hosted console) stays a CV-lane finding.

**CONDITIONS:** (1) C5 keeps asserting *unchecking closes* and *the verb focuses, count 1*. (2) The hosted help text stays state-neutral. (3) The decision note's status moves `draft` → accepted, citing this ruling.

**RECORD AS:** Ruling 90 — the Console toggle closes on its second press, the verb focuses (Ruling 89 amended, UIA Toggle honesty); Ruling 88's "refuses every drag" premise corrected (Bottom kept-but-tied, Left/Right refused, 9 of 10 rows red); SH-4.2 deviation ratified.

---


## Archive entry 91 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1524-1550; block SHA-256 (base64url, no padding): XAqx5ML0DOEhxh3jh5YC9KhDJSQMWKf9IB-1dKF64-s.

## Ruling 91 — the operator's decision filed: F5 merges to `main` before its exit run; the gesture is performed on the current build (Ruling 79's "run on the frozen tree" superseded)

**RULING (the operator's words, 2026-09-14: "merge F5 and proceed"):** `feature/exit-evidence`
(frozen at `135e05e1`, 21 commits) merges to `main` now — the session-origin stamp, the nine-clause
exit oracle and its CI gate, the front-door Proof Pack with its `RUN-PENDING` clauses intact. The
exit run's gesture (Ruling 49: the operator's own File → New Session; no headless entry) is performed
on the **current** build, so the front-door evidence is about the product the operator uses. The
Proof Pack's clauses 2, 3, 5, 6 and 9 stay `RUN-PENDING` until that gesture; the pack's own words
hold: nothing in it is evidence the front door works until a row says a gesture happened.

**BECAUSE:** The frozen build predates every Addenda C/D slice — the six-field composer, no
perspectives, the pre-Ruling-73 lease. A gesture on it would prove a front door that no longer
exists as shipped. Ruling 79 froze the tree so the run could happen without the join's churn; the
churn is over. Merging first costs one join; running frozen costs an obsolete proof.

**CONFIDENCE:** Verified for the tree's state (`git rev-list --count main..feature/exit-evidence` =
21); the merge's conflicts are the join's to measure.

**SCOPE EFFECT:** Ruling 79's second clause superseded; Ruling 49 unchanged (the gesture remains the
trigger). F5's oracle (`tools/verify-front-door-exit.py` or its equivalent) must run green on the
merged tree in its self-test form and `RUN-PENDING` form.

**RECORD AS:** Ruling 91 — F5 merges to `main` unrun; the exit run's gesture is performed on the
current build; Ruling 79's "run on the frozen tree" superseded; Ruling 49 stands.

---


## Archive entry 92 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1557-1572; block SHA-256 (base64url, no padding): WokUuzEx_7QxcBQOD9rFXPffCX5sWUjUjoFty_ocUKA.

## Ruling 92 — F-A: the edge row is a left-aligned grid with one baseline

**RULING:** Operator: *"need to fixt the layout of the metadata view."* `EdgeRow` becomes a three-column `Grid` (predicate `Auto` min 104 · target `*` · status `Auto`), all three `TextBlock`s at 12 px on one baseline (`VerticalAlignment=Center`, status in the muted brush, not a smaller size), the `Button` template overridden so its content presenter stretches (`HorizontalContentAlignment=Stretch` is being ignored by the App's centred style — the row must not depend on the style).

**BECAUSE:** `NodeReaderView.cs:233-253` (Verified): a `DockPanel` measures to content and a centred presenter floats it; `Muted(status, 11)` beside `Text(target, 13)` is the superscript the screenshot shows. The `MetaRow`s above are correct because they are not inside a `Button`.

**CONFIDENCE:** Verified.

**SCOPE EFFECT:** T0. **Lane: Explore** (`NodeReaderView.cs`). No new control.

**CONDITIONS:** A rendered-surface test asserts every row's predicate `TranslatePoint` X equals the metadata rows' label X (left edge shared), and the three blocks share one `FontSize`.

**RECORD AS:** Ruling 92 — Explore's typed-edge rows are a left-aligned three-column grid on one baseline; Explore lane, T0.

---


## Archive entry 93 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1573-1588; block SHA-256 (base64url, no padding): Szhdi5AJvm2JdryXTbG52_Mihz3f_hly5IDhEit9yg0.

## Ruling 93 — F-B: "View source" in Explore renders in the reader pane through `NodeContentAsync`; ADR-0018 is accepted by the slice that builds it

**RULING:** Operator: *"right click on a node … choose view source and see the source in the right viewer eg code or rendered markdown or html."* In Explore the canvas context menu gains **View source** (first item), which renders the node's content **inside `NodeReaderView`'s content area** (replacing the placeholder sentence, which is deleted) — never a routed `codeviewer` pane. Rendering by `RenderKind`: `Code` → syntax-highlighted, reusing the CodeMirror host already in `composer.html` (one WebView2, read-only mode); `Text` whose language is markdown → `ProseMarkdown` (the existing WPF renderer, no link activation); `Html` (new `RenderKind` value, Owner extension of the enum, admitted because ADR-0018's text names it) → rendered in a WebView2 with **script disabled, no navigation, no network** (`NavigateToString`, `IsScriptEnabled=false`), falling back to `Code`/html when that sandbox cannot be asserted; `None` → the shortfall sentence, verbatim. The reader keeps its metadata and edges above the content. ADR-0018 moves to *accepted* in the same slice, with the erratum that its consumer is Explore's reader.

**BECAUSE:** Core already ships the query (`NodeContent`, `ProjectionService.cs:1126`, per the conductor, bounded and honest); the App's `Open as…` routes to Architecture's `codeviewer`, which is US-C3's rule for *structural* views (Ruling 58/59) — the operator wants the content *in the right viewer* of Explore, which is a reading act on the current pane, not a kind-open. The pane's own placeholder promises exactly this. Rendering repository HTML with script enabled would be executing workspace code in the product process; that is a Security floor, so the sandbox is a condition, not a preference.

**CONFIDENCE:** Verified for `NodeReaderView`, the catalog of renderers as the conductor listed them, ADR-0018's status; **Inferred** that the CodeMirror host can be re-used read-only without a second WebView2 (the conductor measures).

**SCOPE EFFECT:** T1 (one `/design-slice`; surface list: `NodeContent` model → `NodeReaderView` → context menu → rendered surface). Cuts: a second, separate viewer pane in Explore; any Explore route to `codeviewer`; `Html` rendering with script. Freezes: `Open as…`'s structural entries unchanged. **Lane: Explore** (Core seam: `NodeContent.RenderKind` +`Html`, one row).

**CONDITIONS:** (1) Red-first rendered-surface test per `RenderKind` including `None`/shortfall. (2) Measure WebView2 private-bytes delta for the reader host (P-4 pattern); if a second WebView2 costs more than the composer's, share one. (3) Explore's menu in the RAISING host is unchanged. (4) The HTML sandbox flags are asserted by a test that navigates a page with `<script>` and observes no execution.

**RECORD AS:** Ruling 93 — Explore's View source renders code / markdown / sandboxed html / shortfall in the reader pane via `NodeContentAsync`; `RenderKind.Html` added; ADR-0018 accepted; Explore lane, T1.

---


## Archive entry 94 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1589-1606; block SHA-256 (base64url, no padding): PtVNNJ1tqCX1fIZHOBP4VuhqpABTmD8zWLTYi1tXAmA.

## Ruling 94 — F-C: Architecture default = Left Graph · Center Contexts, Domain · Right empty; the `inspector` kind retires and its three fields fold into the Evidence row

**RULING:** Operator: *"this is the default layout i want … AND we should eliminate the provenance tab."* `ArchitectureDefault()` becomes: **Left** = `[Graph]` at the extent in the operator's saved slot; **Center** = `[Contexts (active), Domain]`; **Right** = empty, collapsed; **Bottom** = empty, collapsed. Evidence (`view`) leaves the default, stays admitted (View menu). The **`inspector` kind is retired from the product** — removed from every allow-list, the descriptor row and `SurfaceContentFactory`; its three fields (origin · extractor · rev, `EvidencePaneViewModel.cs:234`) render as a second muted line under the selected Evidence row (a detail-on-select inside the master; no second pane). Ruling 61's "renders the selected row's detail, never a second list" is satisfied by the row; its owed "two kinds render different content" test is withdrawn with the second kind.

**BECAUSE:** The screenshot (Verified) shows exactly Left Graph ~20 % · Center Contexts/Domain · no Right strip · Bottom collapsed, and current `ZoneLayout.cs:251-259` differs on all four zones. "Eliminate" applied to a kind that is only ever a detail half of one pair (Ruling 61 BECAUSE) leaves it with no host — a kind no host admits is dead code (HYG-A), so retirement, not removal from one allow-list. Evidence not in the operator's layout: their words are "default layout", so it leaves the default and nothing more.

**CONFIDENCE:** Verified.

**SCOPE EFFECT:** Amends Rulings 59 (default) and 61 (pair → master with inline detail); ADR-0032 test 1 extended with `inspector` dropped-with-report from saved envelopes. **Lane: Shell** (`ZoneLayout.cs`, `SurfaceContentFactory.cs`, `EvidencePaneViewModel.cs`). T1 only because of the envelope drop; the layout change itself is T0.

**CONDITIONS:** (1) Left's `DefaultExtent` is **read from the operator's `<layout>.architecture.zones.json`** and recorded in the note — never guessed from the screenshot. (2) A pre-existing saved envelope carrying `inspector` reconciles with a report naming this ruling, not a crash. (3) The Graph pane at that extent shows no horizontal scrollbar in its own header row (the screenshot shows one at y≈1118; if it is the canvas's own control strip, that is a finding for Explore, not a blocker).

**RECORD AS:** Ruling 94 — Architecture default re-cut to the operator's layout (Left Graph · Center Contexts, Domain · Right empty); `inspector` retired product-wide, Provenance fields fold into the Evidence row; Rulings 59/61 amended; Shell lane.

*Conductor's note: the operator's saved slot (`%LOCALAPPDATA%\AiDe\workspaces\aide.31abcd…\layout.architecture.zones.json`, saved 2026-09-14T16:13:09Z) reads Left `graph` extent **0.22**, Center `[contexts (active), domain]`, Right empty extent 0.22 not collapsed, Bottom collapsed — read by the conductor before dispatch; the lane records it again from the file.*

---


## Archive entry 95 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1607-1625; block SHA-256 (base64url, no padding): 9d-V2XBOmIJV-46uAVEvOE4qZ-u69v5kuafVMeiUmjA.

## Ruling 95 — F-D: a Send while a turn runs offers Wait (one queued turn) or Parallel (a derived sibling session); Ruling 77(b) reversed as its own condition 2 foresaw

**RULING:** Operator: *"if i submit a second prompt i should be able to have it wait or start a second task-session in parallel."* On Send while a turn is running or waiting, the composer's status line (where the refusal already lives, `ComposerSurface.cs:847-860`) becomes a two-action line: **"b1 is running. [Wait — send after b1] [Start a parallel session]"**; no modifier key, no dialog. Rules:

- **Wait:** the envelope is prepared/compiled *now* (same gate, same bytes, sha recorded) and appears in the thread as a turn row with state **`queued`** ("b2 queued — sends after b1"); the editor clears. **Exactly one** queued turn per session; a further Send while one is queued is refused: "b2 is queued; cancel it or wait." A queued row has two actions: **Cancel** (drops it; `UseAsNextDraft` returns its text to the editor) and nothing else — editing is cancel-and-redraft, never in place. It **sends automatically only when b1 ends Completed/Answered**; on Stop, Failed or cap-ask it stays queued and the status reads "b1 stopped; b2 is waiting — Send it or cancel it", with **Send now** enabled on the row for that case only. It waits through `Waiting` (permission).
- **Parallel:** `SessionConfigStore.Create` with the same workspace, backends and config copied, `origin = "parallel:<parent session id>"`, name per Ruling 99's rule (`"<parent name> (2)"`); opens docked beside the parent (Left stack, Ruling 83); the prompt is its first turn, sent through the new session's own gate (lease derivation and prepare apply unchanged). The parent's draft is consumed; attachments follow the prompt.

**BECAUSE:** Ruling 77(b) was marked "an Owner extension, reversible", and its condition 2 pre-wrote the reversal: *"re-read as queued after b1 with a queued outcome and nothing else moves"*. The operator has now asked. ACP takes one `session/prompt` per session, so Wait is the only in-session shape and Parallel is necessarily a second `session/new` on a second lane. Compiling at queue time keeps "exactly the bytes that will be sent" true for a queued row; compiling at drain time would send bytes the operator never saw.

**CONFIDENCE:** Verified for the refusal path and Ruling 77; **Inferred** that two engine processes for one workspace run concurrently in the App (two sessions were open in the 09:03 screenshot; that both ran turns at once is not recorded).

**SCOPE EFFECT:** T1, one slice, **Lane: Composer** (status line, queued row, drain) with **Sessions/AgentPlane** seam (parallel create). Cuts: a multi-item queue; in-place editing of a queued turn; a modal. Amends Ruling 77(b), §B5's STA rows (+`queued`, +`queued after stop`), DESIGN.md's refusal copy.

**CONDITIONS:** (1) **Measure first:** two sessions on the same workspace each complete a turn concurrently against the real adapter; record process count and both outcome lines. If the run host serialises them, Parallel is refused with that reason until it does not — Wait still ships. (2) Red-first STA rows for queued · drained · stopped-with-queued · cancel. (3) The drain never sends after Stop/Failed (test). (4) Spend for the queued turn's compile is reported on its own outcome line (Ruling 78).

**RECORD AS:** Ruling 95 — Send-while-running offers Wait (one queued, compiled-now turn that drains only on Completed/Answered) or Parallel (derived sibling session, origin `parallel:<id>`); Ruling 77(b) reversed per its condition 2; Composer lane with Sessions seam, T1.

---


## Archive entry 96 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1626-1643; block SHA-256 (base64url, no padding): 2ttcLwF7z1jUI5osVmKXINFcD4pBjwbMScAc0QM9Eko.

## Ruling 96 — F-E: the expanded disclosure must show the compiled text; collapsed at rest stands, but the open state is sticky per session

**RULING:** Operator: *"the compiled prompt thing … is expanded but shows no compiled prompt i expected it there."* Defect: when `IsExpanded` is true the `_compiled` box renders its text at ≥ `CompiledPromptMinHeight`. Ruling 57's collapsed-at-rest is kept (the operator did not ask for open-by-default), but **the disclosure's open state persists for the session document** — opened once, it stays open across turns and reopen, so "expected it there" holds the second time.

**BECAUSE:** `_compiled.Text` is set on every draft change (`ComposerSurface.cs:957-958`, `RenderView` returns `Projection.Compiled`, `ComposerSendGate.cs:227-229`) and a one-line message compiles to non-empty bytes (the gate refuses only whitespace, `:318`), so the text is almost certainly present; `MinimumHeight` adds `CompiledPromptMinHeight` only when open (`:1493`), and the screenshot shows the editor still at its rest height with 37 px under the header — consistent with the belt not re-measuring on expand, so the reader gets 0 px. That is **Inferred**; the measurement is a condition.

**CONFIDENCE:** Verified for the wiring; Inferred for the cause.

**SCOPE EFFECT:** T0. **Lane: Composer.** Ruling 57 unchanged in substance; "on demand" now means "until you close it".

**CONDITIONS:** (1) Before the fix: toggle the disclosure on a one-line message draft and record `_compiled.Text.Length` and `_compiled.ActualHeight` — the note states which was zero. (2) The existing on-screen test extends to the **content**: after expand, `_compiled.ActualHeight ≥ CompiledPromptMinHeight` and `Text == RenderView(draft).Text`. (3) The editor floor (`EditorFloor`) is not violated by the reopened box — INV-0007 stays green.

**RECORD AS:** Ruling 96 — the compiled prompt renders when expanded (content oracle, not header-only); open state is sticky per session; collapsed at rest stands; Composer lane, T0.

*Conductor's note: the operator's run ledger (`workbench-20260914.log`, `composer.layout` rows for `composer:20260914T160128Z-c9c0e19a`) reads composer 489.5 × 517.13, editor 280 at rest, `"compiled": {"width": null, "height": null}` at 248 inputs — `EmitLayout` writes null when `_compiled.IsArrangeValid` is false. The lane reproduces that belt for condition 1.*

---


## Archive entry 97 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1644-1659; block SHA-256 (base64url, no padding): G_oO8JZsAiHOnVGUey2r-NrooNLPDYtEA9On___RSWM.

## Ruling 97 — F-F: the sheet lists every catalog engine with its state; codex → copilot (incl. enterprise host) → gemini → grok, each behind its own Spike; no engine launches on an unobserved path

**RULING:** Operator: *"support enterprise github copilot … and codex"*; *"choose what agent … GHCP Claude Code Codex Grok Gemini."* Split into: **(i)** the New Session sheet lists **every `EngineCatalog` row** with a state — *ready* (account recorded + launch resolvable) · *needs sign-in* (row + adapter observed, no account) · *not configured* (no observed launch path; the refusal reason as the sub-line) — each with a per-engine **Configure…** action that opens the provider's sign-in instruction (copy, not an embedded browser). Nothing is hidden. **(ii)** Catalog rows `gemini` (provider `google`) and `grok` (provider `xai`), both `AcpMode.Deferred` with the refusal "not spiked" until observed. **(iii)** Spikes, **in this order**: **codex** (install `@agentclientprotocol/codex-acp@1.10.0`, observe the entry module, record it — unlocks the *existing* adapter path, smallest win), **copilot** native (`copilot --acp` handshake observed; the `simplify:` trigger has fired, so `ResolveLaunch` gains the Native path and `ANonAdapterModeIsRefusedWithANamedReason` is re-pointed on purpose), **enterprise copilot** = the `copilot` row plus a per-account `host` in `providers.json` (§14.2 erratum note; auth via `gh auth login --hostname <host>` / copilot's own login — **Inferred until spiked**), **gemini**, **grok**. Each spike is a domain-researcher run whose record names the observed command line, handshake, and auth gesture; no launch code lands before its record.

**BECAUSE:** `EngineCatalog.cs:67-71` names this exact upgrade trigger; `:35-38` states the rule that an unobserved entry module is a refusal, never a guess — the spike obligation is the catalog's own doctrine. Hiding unconfigured engines is the sheet asserting a smaller catalog than the product carries; listing them with the refusal reason as their state is the honest form and is the operator's ask.

**CONFIDENCE:** Verified for the catalog and its refusals; Inferred for every engine's native/enterprise auth surface.

**SCOPE EFFECT:** (i) T1, **Lane: Sessions** — lands first, no spike. (ii)+(iii) **Lane: Sessions/AgentPlane**, T2 as a programme, one T1 slice per engine, in the order given. Cuts: an embedded sign-in browser; a fifth `AcpMode`; any engine row without a provider. **Not ruled:** the operator's "acp-mcp" — MCP servers are a per-session config item, not an engine; the conductor asks the operator whether they meant MCP servers in the sheet, and files it separately.

**CONDITIONS:** (1) Per engine, a red-first `ResolveLaunch` test that passes only with the observed path recorded. (2) The sheet's state column is derived from the catalog + `providers.json` at open time, never stored. (3) The enterprise host is a field on the provider account, never on the engine row.

**RECORD AS:** Ruling 97 — the sheet lists every catalog engine with a derived state and a configure action; gemini/grok rows added as Deferred; Spike-then-launch in the order codex → copilot (+enterprise host) → gemini → grok; Sessions/AgentPlane lanes; "acp-mcp" referred back to the operator.

---


## Archive entry 98 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1660-1675; block SHA-256 (base64url, no padding): XTowJAqaYwDbIYosCeDqAOcTSkYxWLip7lkJnW2RKx8.

## Ruling 98 — R-1: a snapshot stamped with the retired fixture literal is not reusable; one re-extraction, then the observed HEAD

**RULING:** Option (a): `Reusable(probe, scopeId)` returns false when the snapshot's `artifact_revision` base equals the retired literal `"rev-1"`, so the next index re-extracts once and stamps the observed HEAD; the literal is named as a constant with the comment that it is a retired fixture, not a revision. Meanwhile the conductor tells the operator that **Re-index all** clears it today (option c). Option (b) is refused: printing "not recorded" for a value the store does hold is masking.

**BECAUSE:** `StoreReader.cs:493-502` (Verified) reads the stored value; `WorkspaceCore.cs:433-441` (Verified) reuses on an unchanged fingerprint without opening the snapshot's revision, so Ruling 85's fix cannot reach a pre-85 store — the finding is real and bounded to stores written by the fixture-default build.

**CONFIDENCE:** Verified.

**SCOPE EFFECT:** T0. **Lane: Store** (`WorkspaceCore.Reusable`). Ruling 85 unchanged.

**CONDITIONS:** Red-first: a store whose latest committed snapshot carries `"rev-1"` indexes as *re-extracted*, not *reused*, exactly once, and `CurrentSourceRevision()` then equals the passed revision. A store with a real revision stays reused.

**RECORD AS:** Ruling 98 — a snapshot stamped with the retired `rev-1` literal is not reusable; one automatic re-extraction; Store lane, T0.

---


## Archive entry 99 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1676-1691; block SHA-256 (base64url, no padding): LgCCekfGvGd48jiah4rVgmDeMjXquOWt4fMmOMx0eyU.

## Ruling 99 — R-2: session names are unique within a workspace by a counter suffix; Create never refuses

**RULING:** The default name `yyyy-MM-dd session` (`NewSessionSheetViewModel.cs:144`) gets ` (2)`, ` (3)`, … when a session of that name already exists in the workspace (all sessions in `SessionConfigStore`, not only open tabs); an operator-typed duplicate gets the same suffix on Create, announced. No refusal; no time-of-day — a name is what the operator reads across tabs, and "09:08" reads as a timestamp, not a name. Ruling 95's parallel session uses the same rule on its parent's name.

**BECAUSE:** The screenshot shows two identical tabs and two identical Console tabs (as described); the cause is the format alone. A refusal on Create is friction for a default the operator did not type.

**CONFIDENCE:** Verified for the cause (the conductor opened it); the rule is the Owner's choice.

**SCOPE EFFECT:** T0. **Lane: Sessions.**

**CONDITIONS:** The Console tab's caption derives from the session name, so it disambiguates for free — test both captions.

**RECORD AS:** Ruling 99 — session names unique per workspace by counter suffix, Create never refuses; Sessions lane, T0.

---


## Archive entry 100 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1692-1707; block SHA-256 (base64url, no padding): vBdJpWYN6v2YLcps-D9BgPOxr5MNUs2An8IL7rQLSZE.

## Ruling 100 — R-3: bookkeeping frames are Console-only; the thread's fold counts the rest

**RULING:** `acp.session.update.usage_update` and `available_commands_update` are bookkeeping: they stay Console rows and feed Spend (Ruling 78) but **do not count in, or render inside, the thread's "N events" fold**. Owner extension of Ruling 82, marked; the list is a named constant of two kinds, not a pattern.

**BECAUSE:** Ruling 82 already classes `acp.*` as Console evidence, not conversation; a fold that reads "14 events" with 4 usage rows is a count that misleads about what the agent did. The operator did not flag it, so this rides with Ruling 101's T0 slice and costs one filter.

**CONFIDENCE:** Verified for Ruling 82; the extension is the Owner's.

**SCOPE EFFECT:** T0, same commit as Ruling 101. **Lane: Conversation.** Ruling 74's identity oracle (M1) is over the Console, which is unchanged.

**CONDITIONS:** The Console still shows every frame (M1 green); the fold's count equals events minus the two named kinds (test).

**RECORD AS:** Ruling 100 — `usage_update` / `available_commands_update` are Console-only bookkeeping, excluded from the thread's fold; Conversation lane, T0.

---


## Archive entry 101 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1708-1723; block SHA-256 (base64url, no padding): gjTEZFrROTjKYd5poygaUV6AK5Bi1vrW1Ogp-9E315I.

## Ruling 101 — R-4: a tool-result row renders its content's first text line and byte count, never its own kind twice

**RULING:** `ConsoleStreamModel.TextOf` reads `content[]` of `ToolCallContent`: the first `text` item's first line plus ` · <n> bytes` (total text bytes); when no item carries text, the body reads `no text content (<n> item(s): <types>)`. The kind is never the body.

**BECAUSE:** `ConsoleStreamModel.cs:269-285` per the conductor (Verified by them): the fallback to the kind is the row saying nothing, which is a plausible-looking non-value (IO: never a plausible wrong number).

**CONFIDENCE:** Verified as reported; the Owner did not open the file.

**SCOPE EFFECT:** T0. **Lane: Conversation** (`ConsoleStreamModel.cs`).

**CONDITIONS:** Red-first against a frame from the 88-frame corpus whose `content` is an array; a frame with only non-text items renders the "no text content" form.

**RECORD AS:** Ruling 101 — tool.result Console rows read `content[]` text (first line · byte count) or say "no text content"; Conversation lane, T0.

---


## Archive entry 102 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1724-1739; block SHA-256 (base64url, no padding): uZ4HnHoJfldfacB-ImJ06X1a_1K1MG8Nzj3rYr3N3Ds.

## Ruling 102 — R-5: the task-class list wraps; no horizontal scrollbar

**RULING:** The sheet's task-class descriptions wrap to the list's width; horizontal scrolling is disabled on that list.

**BECAUSE:** As described (a clipped description is copy the operator cannot read); cosmetic, T0.

**CONFIDENCE:** Flagged — screenshot not opened by the Owner.

**SCOPE EFFECT:** T0. **Lane: Sessions.**

**CONDITIONS:** A rendered test at the sheet's default width finds no description with `IsTextTrimmed` and no horizontal scrollbar visible.

**RECORD AS:** Ruling 102 — task-class descriptions wrap in the New Session sheet; Sessions lane, T0.

---


## Archive entry 103 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1740-1757; block SHA-256 (base64url, no padding): gNMfHGMdqYjFAqUqQ6elARM_0Ej6-ZdhLqIkEQhVlVc.

## Ruling 103 — F5 closed on the operator's word; the record says so and carries no frames

**RULING:** Land `spikes/conductor-front-door-exit-run/exit-evidence.json` with `attended_by: "operator"`, `observed: "the operator's report, 2026-09-14"`, `operator_words: "consider F5 done"` verbatim, `frames: "not recorded"`, `gesture: "File → New Session with @hello.txt"`. `verify-front-door-exit-evidence.py` accepts a frameless record **only** when `attended_by == "operator"` and `operator_words` is non-empty; the `--self-test` is removed from the gate's invocation so it runs bare.

**BECAUSE:** The operator's word is the decision; the record must not dress it as a measurement. Claims and evidence stay in separate columns: the claim column is the operator's sentence, the evidence column is *not recorded*.

**CONFIDENCE:** Verified for the operator's words as quoted; the verifier's current acceptance rule not opened by the Owner.

**SCOPE EFFECT:** Closes F5. No frames are owed.

**CONDITIONS:** The verifier's frameless branch is red-first: a record with `attended_by: "conductor"` and no frames fails.

**RECORD AS:** Ruling 103 — F5 closed on the operator's word; exit-evidence record carries `attended_by: operator`, the words verbatim, frames not recorded; gate runs bare.

*Conductor's reconciliation (2026-09-14, after the ruling): the Owner ruled on the conductor's brief, which said the record's fields were measurements nobody took. After dispatching that brief the conductor found the run's own artefacts: the operator's 09:01 session's `session-events.jsonl` carries `session.open` with `origin: main-menu.new-session` on build `1.0.0+51e806f8`; the 06:01 session carries none (the companion, direct); the envelope's `submitted` row carries `text_sha256` and `projection_sha`; the `consumed` row reads `run-9a0cff77 · Completed · episode_id "not recorded"`; the app ledger shows zero `terminal.start` rows in the run's window and an active `console` mode; the workspace store's `scored_episode_cell` holds no row for the run. The record therefore carries the operator's words verbatim exactly as ruled, AND every clause field a file can answer, each naming its source file, with `"not recorded"` only where no artefact exists (clause 3's scored cell, clause 6's latencies) — the same principle ("claims and evidence in separate columns") applied to better evidence, not a different decision. The gesture is recorded as performed — File → New Session and a prompt beginning "review the last specification we built…" — not as the plan's `@hello.txt` wording. The verifier's attended branch accepts the record on the operator's word and reports each clause's status from the fields present, so the pack's headline reads what happened rather than "passed".*

---


## Archive entry 104 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1773-1808; block SHA-256 (base64url, no padding): -9uKdlNArcpYPvNuVa8Nj3RuWhe2g200voWHHzJ1Yw8.

## Ruling 104 — first use: the sheet's Configure… installs the pinned adapter on gesture, `adapterInstallRoot` defaults to `~/.aide/adapters`, Create stays enabled with a truthful footer

*Filed by the conductor verbatim from the Owner's return (2026-09-14). The operator's words: "also - consistent with my points on the agent backend needing to be configurable · i tried building and testing the AI-DE app from a different machine and it has no configured agent back end · seems like we missed the 'first use' scenario". Evidence the Owner opened: Ruling 20 (`docs/notes/front-door-council-rulings.md:59-69`); `ProviderConfiguration.cs:116-120` (null when absent), `:150` (`adapterInstallRoot` is `RequiredString`), `:34-39`; `SessionComposerBinder.cs:90-96` (the refusal names no action); `EngineCatalog.cs:78-82, :130`. The Owner read the primary checkout, where Rulings 92–103 were not yet on disk (they were in the conductor's worktree, filed above in this same commit — condition 1 below is met by that order); it ruled on the conductor's summary of 97(i), which matches the filed text.*

**RULING:** Build first use as one T1 slice, "first use", in the Sessions/AgentPlane lane, landing with 97(i) in morning 2: the per-engine Configure… on the New Session sheet is the only first-use surface (no first-run page), the product may run the pinned npm install itself on an explicit gesture, `adapterInstallRoot` becomes optional with the product default `~/.aide/adapters`, and Create stays enabled with a truthful sentence when nothing is ready.

(1) Where and what, for claude-code, in this order:
  a. Prerequisite checks, all before any network, each a row with a result line: `node` on PATH + version, `npm` on PATH + version, `claude` on PATH + version. Missing → the row shows the exact install instruction (URL/command) and the version the spike observed as known-good (node v24.18.0), never a modeled floor.
  b. Adapter root: shown, defaulting to `~/.aide/adapters`; editable; a path inside a git checkout is refused with the reason (this machine's spike path is the defect class).
  c. Install: the product runs `npm install --prefix <root> <package>@<version>` where package and version come ONLY from `EngineCatalog` (never from the file, never from input), on the operator's button press, never at start, never elevated, with stdout/stderr streamed to a visible log and the exit code read; result line names the resolved `<root>/node_modules/<package>/<entry>` that `ResolveLaunch` will look for, and `ResolveLaunch` is what decides "installed". Bounded by a timeout that reports "not recorded", not a guessed state.
  d. Sign in: Ruling 20's engine-native flow, unchanged; re-probe on return.
  e. Write `providers.json`: provider `anthropic` (auth per the erratum), one account with the label the operator typed and `health` = what was observed — `ready` after a returned sign-in, `needs-login` otherwise (no new health value is invented; a "not probed" literal is not in the vocabulary and is not admitted). `engines.claude-code.model` written from the catalog's default model. The file is written when (c) succeeds, so a skipped (d) leaves a valid file whose sheet row reads "needs sign-in" and offers Sign in.
  The shell's existing absence state ("no agent backend is configured") gains one action: open New Session at Configure. That is the entry point on a fresh machine.
(2) `adapterInstallRoot`: optional; absent ⇒ `~/.aide/adapters`; present ⇒ override. The product writes the key only when the operator chose a non-default root. `ProviderConfiguration.cs:34-39` and the §14.2 erratum note are amended to say so (marked as extending the spec, not reading it).
(3) Sheet before configuration: every catalog engine listed with ready / needs sign-in / not configured (97(i)). Create stays enabled; with zero ready engines the sheet's footer reads: "No backend is ready. The session will open; a run will not start until one is configured." The binder's refusal at `SessionComposerBinder.cs:94-95` is amended to name the action: "... Configure a backend from New Session."
(4) Measurement: see CONDITIONS. (5) Lane/tier/order: as proposed. (6) Nothing ruled on "acp-mcp" — the conductor asks the operator directly.

**BECAUSE:** Ruling 20 fixed the doctrine — remediation is an action launched from the sheet, "one screen, not a wizard" — and a first-run page is a second surface for the same three states the sheet already has to render under 97(i); the code shows the product today hard-requires a hand-written file (`:150`) and a hand-installed module (`ResolveLaunch`) and the only refusal (`:90-96`) names no action, which is exactly the operator's fresh-machine failure. A default install root is a derivation (DM: derive, don't store), and it also removes the class the current machine exhibits: product config pointing into the repository's spike tree.

**CONFIDENCE:** Verified for the code and Ruling 20; Inferred for 97(i)'s content (not on disk when the Owner read; it matches); Inferred for the `claude` CLI prerequisite and its install command (adapter README, not spiked).

**SCOPE EFFECT:** Admits one slice "first use" (T1, Sessions/AgentPlane, morning 2, with 97(i)). Cuts: a first-run/onboarding page; any engine other than claude-code in the flow (codex etc. show "not configured" with no Configure action until their own launch is observed); auto-install at start; a health prober; `--ignore-scripts` as a rule (see condition 5). Freezes: package name/version source = `EngineCatalog` only. Defers: nothing.

**CONDITIONS:**
1. Rulings 92–103 are filed on disk before 104 is filed; if the filed 97(i) differs from the conductor's summary, 97 wins and the conductor returns for a one-line reconciliation.
2. Fresh-machine oracle, red-first: a test with USERPROFILE/HOME pointed at an empty temp dir observes (a)–(e) end to end with npm pointed at a recorded/local registry or a pre-packed tarball — no live network in the gate; the assertion is `ResolveLaunch` succeeds against the produced root and `ReadIfPresent` round-trips the written file.
3. Binder refusal names Configure — a red-first string test on `SessionComposerBinder`.
4. One live acceptance on the operator's second machine, recorded in the proof pack with the observed `node`/`npm`/`claude` versions and the install's exit code and duration; not-recorded fields stay "not recorded".
5. The conductor spikes the adapter install once and records whether it works under `--ignore-scripts`; if yes, the product passes it (lifecycle scripts are the residual supply-chain risk and it is named in the slice's risk list either way). Package and version remain pinned literals in `EngineCatalog`.
6. The install instruction text for missing `node` and missing `claude` is copied from the observed upstream source at spike time and cited in the note, not written from memory.
7. The refusal for a root inside a git checkout is tested against this machine's current value (`[REDACTED:checkout]`).

**RECORD AS:** Ruling 104 — first use is the sheet's Configure… (no first-run page); the product runs the pinned adapter install on gesture; `adapterInstallRoot` defaults to `~/.aide/adapters`; Create stays enabled with "no backend is ready"; one T1 slice with 97(i), morning 2.

---


## Archive entry 105 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1809-1847; block SHA-256 (base64url, no padding): boYVoExFnoaSkxKhf_N5adNe0SgI_oejd7Is0fYO0ag.

## Ruling 105 — the account is the operator-facing unit: session config holds account selections and a default; a per-turn account picker on the composer; Higgsfield out pending a spike; spike order copilot → codex → gemini → grok

*Filed by the conductor verbatim from the Owner's return (2026-09-14). The operator's words, answering the conductor's "acp-mcp" question: "acp=mcp: For the tool backend i need to be able to use: - my claude subscription (my max account in my case) - my Microsoft work account with GCHP (so i can let some of my colleagues try it who may not have a claude account) - My OpenAI, Grok and Gemini subscriptions. For any given session in the tool... I should be able to switch between any of the accounts i listed above as well as Higgsfield". Evidence the Owner opened: Rulings 97 and 104; `ProviderRegistry.cs:48-73, 158-187`; `GovernedRunRequest.cs:37-51`; `SessionConfig.cs:16-27`; `ProviderConfiguration.cs:245-279` — which shows a fact the conductor's brief understated: today the account is chosen only by the file's `engines.<id>.account` key or by being the provider's sole account, and an ambiguous case is refused; the operator has no account control at all.*

**RULING:** Make the **account** the operator-facing unit: a session's config becomes a list of account selections plus one default account (engine derived from the provider via the catalog, never stored twice), the composer's decoration line gains a per-turn account picker whose override is an operator row at Send, the New Session sheet lists accounts (not engines) with derived states and a per-provider Configure…, the per-turn binding the run already carries is the fact row and is written to the ledger's `lane.session-new` — one T1 slice "accounts", Sessions/AgentPlane lane, wave 2 with 97(i)+104; Higgsfield is out pending a named spike; spike order becomes **copilot (+enterprise host) → codex → gemini → grok**.

(1) **Model.** *Dimension* `Account` = (provider, label, health, host?) — `host` per 97 condition 3, on the account, never the engine. Identity is (provider, label); the file already holds this shape (`ProviderRow.Accounts`). *Derived:* an account's engine = the catalog row whose `Provider` matches; if a provider ever carries two catalog engines that is a ruling, not a config knob. *Session config:* `EnabledBackends: string[]` (engine ids) is replaced by `Accounts: [{provider, label}]` and `DefaultAccount: {provider, label}`; engine ids are not stored on the session. *Fact grain:* one row is **one turn's binding** (engine, model, account) — `GovernedRunRequest` already carries it; the ledger's `lane.session-new` row must carry all three so the switch is observable, not inferred. *History rule:* Type-2 by construction — a default change is a `SessionConfig` config-changed event applying to new turns only (the clause-3 rule the file already states); no past turn's binding is ever rewritten. *Migration* expand-migrate-contract: an existing `enabledBackends` engine id maps to its provider's account only when the provider has exactly one; otherwise the session opens with "no default account — choose one", never a guessed label. `ProviderConfiguration.Account` (:245-279) becomes the fallback default only; its "never picks one from many" rule stands. *Cut:* per-turn **model** choice — not asked for; model stays the catalog/file default.

(2) **Surfaces.** Sheet row = account, grouped under provider, engine as the sub-line; a provider with zero accounts still shows one row "no account — Configure…" (97's nothing-hidden doctrine). Row state = the weaker of (launch path, account health): *not configured* when the engine's launch is unobserved regardless of health; *needs sign-in* when launch observed and health is needs-login or no account; *ready* otherwise. Configure… per provider = 104's (a)–(e) generalised, each provider's own prerequisite/install/sign-in rows, engine-native only, no embedded browser. Composer decoration: "This turn · account: max ▾" listing the session's accounts, non-ready ones shown disabled with their state (not hidden), defaulting to `DefaultAccount`; an override is an operator row at Send (the Ruling 63/72 shape), no modal. Session settings sheet changes `DefaultAccount` and the account list; new turns only.

(3) **Higgsfield.** Option (b): out of this ruling, **no catalog row, no account row**, until a spike "higgsfield-surface" records what is observed: whether it exposes an API or an MCP server, its auth gesture, and whether a media turn exists at all. Provisional category, marked **Inferred**: a *tool provider* the session offers to whichever engine runs the turn — not an engine, so the operator's "acp=mcp" I read as "the acp-mcp question is the accounts question", which this ruling answers; MCP servers as a session config item stay unruled (Ruling 19 cut them from the Phase-1 sheet; 97 referred it back; the operator's reply did not reinstate it).

(4) **Order.** Copilot first: the operator stated a purpose ("colleagues who may not have a claude account") and a purpose beats a smallest-win. The copilot spike has two acceptance questions, not one: the `copilot --acp` handshake, **and** a run under an identity holding only the Microsoft work account with no Anthropic login on the machine. Then codex, gemini, grok. A grok spike ending "no agent path observed" is a valid end state; the row stays Deferred with that reason.

(5) **Lane, tier, landing.** As proposed: one T1 slice "accounts" (model + store migration + binder + ledger row + sheet + composer picker + settings sheet), Sessions/AgentPlane, wave 2, with 97(i)+104 — the sheet is built once, as account rows. Each engine's spike-then-launch is its own T1 slice after, in the order above. E7 surface list the slice must reach: `providers.json` reader → `SessionConfig`/`SessionConfigStore` (write, read, migration) → `SessionComposerBinder` → `GovernedRunRequest` (unchanged) → ledger `lane.session-new` → sheet VM → composer decoration → session settings sheet → Console reader of the operator row.

(6) **97(i) superseded.** Yes: 97(i)'s row is now an account and its three states apply per account by the rule in (2); 97's engine states survive only as the launch-path input to that rule. 104(1)(e), which writes one account, is unchanged.

**BECAUSE:** The operator named accounts, not engines, and wants per-session switching; `ProviderConfiguration.cs:245-279` shows the product today gives the operator no account choice at all (file key or singleton, else refusal), while `GovernedRunRequest.cs:41-43` and `ProviderRegistry.cs:73,158` show the per-turn triple already exists on the wire — so this is control over a fact the run already carries, not a new fact. `ProviderRegistry.cs:53-57` already refuses a stored engine→provider duplicate (DM7), which forbids storing engine ids beside account refs. Every turn opening its own ACP session (conductor's verified claim, `GovernedRunHost.cs:405, 430`) means per-turn switching adds no continuity cost the product does not already pay.

**CONFIDENCE:** Verified for the model, the wire, the binder's current behaviour, and Rulings 97/104; Inferred for every non-Anthropic engine's auth surface and for Higgsfield's category.

**SCOPE EFFECT:** Admits: slice "accounts" (T1, wave 2, with 97(i)+104); one T1 slice per engine after; spike "higgsfield-surface". Cuts: per-turn model picker; a health prober; an embedded sign-in browser; any Higgsfield row; storing engine ids on the session; a fifth `AcpMode`. Defers: MCP servers as session config (stays with Ruling 19's cut until the operator asks for it by name); Higgsfield's entry. Freezes: (provider, label) as account identity; `providers.json` as the only account store; labels only, never credentials. Reorders 97(iii): copilot → codex → gemini → grok.

**CONDITIONS:**
1. Red-first, `SessionComposerBinder`: a Send with a picker override produces a `GovernedRunRequest` whose `AccountLabel` is the override and an operator row recording the switch; a Send with no override uses `DefaultAccount`.
2. Red-first, `SessionConfigStore`: changing `DefaultAccount` mid-session leaves every prior turn's recorded binding unchanged and applies to the next turn only; the migration from `enabledBackends` maps a singleton-account provider and refuses to guess otherwise (test both).
3. Red-first: the ledger's `lane.session-new` row carries engine, model, and account label; a Console reader test observes them.
4. Red-first: the sheet's state rule — an account with `ready` health under an engine whose launch is unobserved renders *not configured*; a provider with no accounts renders one Configure row.
5. Copilot spike record names: the observed command line, handshake, the enterprise sign-in gesture actually used, and the outcome of a run under a work-account-only identity — "not recorded" for anything not observed. The same shape for codex (ChatGPT login vs API key), gemini (the `--experimental-acp` flag is Inferred until seen), grok (an honest "no agent path observed" is acceptable).
6. Higgsfield spike record names what was observed (API / MCP / neither) before any category is written into the catalog or the sheet.
7. The conductor records, as a measured gap and not a blocker, what context a compiled turn carries across a same-session engine switch; the number is "not recorded" until measured.
8. `ProviderConfiguration`'s `engines.<id>.account` key is documented as fallback default only; the erratum note is amended and marked as extending the spec.

**RECORD AS:** Ruling 105 — the account is the operator-facing unit: session config holds account selections + a default, engine derived from provider; per-turn account picker on the composer's decoration line, override as an operator row at Send; sheet lists accounts with derived states and per-provider Configure…; binding written per turn to the ledger, Type-2 by construction; Higgsfield out pending spike "higgsfield-surface"; spike order copilot → codex → gemini → grok; one T1 slice "accounts", Sessions/AgentPlane, wave 2 with 97(i)+104; 97(i)'s engine states subsumed.


---


## Archive entry 106 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1848-1865; block SHA-256 (base64url, no padding): 0RiBYXqp9EZ_kc1HV1K-w2lDXbDt3z1qR23l8jdEtQg.

## Ruling 106 — Atlas main integration lands as a fast-forward of a gated, both-histories-preserved candidate

*Filed by the conductor verbatim from the Owner's return (2026-09-15, post-reboot). The operator's words, logged verbatim in the GHCP recovery session's audit log (`al-01M2JP02E3EZSKXFNRAK2QBSYA`, 14:02Z): "1: Lets merge and get main up to date with this work 2: Resume the existing native E1 worktree from its passing 26-test checkpoint and finish candidate qualification. make sure we are actively coordinating across sessions I am going to stress test our coordination by running sessions across GHCP, Grok, Claude Code and Codex". The live request: `req-01M2JP0X9RW2CK2E9N0CRS6MSX` (copilot-astra-atlas-recovery → claude-conductor). Rulings 106–111 were returned together; each is filed in its own section.*

**RULING:** Admit the conductor's conditions (a)–(g) and add (h)–(j); the Atlas candidate lands on `main` only when all ten hold.

**BECAUSE:** The operator's grant is verified (`ai-de-conductor-atlas-recovery/docs/audit/audit-log.jsonl:647`) and it authorizes *integration*, not a rewrite; the live request (`.agents/requests.jsonl:15`) itself forbids force, stash, cleanup and an understanding-views merge, and the recovery liveness already binds delegates not to push. The two audit-log copies diverge at line 647, which proves any "ours/theirs" resolution of a ledger would lose an operator prompt.

**CONFIDENCE:** Verified (grant, request, liveness, ledger divergence); Inferred (candidate contents — branch not yet visible).

**SCOPE EFFECT:** Freezes the landing shape. (a) restated as an invariant: at push, `main`'s tip is an ancestor of the candidate and the push is a fast-forward or a merge commit whose first parent is `main`'s tip — direction of the merge is the delegate's choice. (b) `session-contracts.md` resolved by append — §4ac and §9 both survive. (c) append-only ledgers unioned, derived views regenerated, in that order. (d) *[amended in place by the Owner the same hour, on the conductor's finding that `main` is red — Ruling 112]* `tools/run-verify-gates.py` green in the candidate tree **is necessary, not sufficient**; the candidate's Linux portable, Windows App and nonportable suites are run on the same runner shape as CI, and the receipt pasted per (j) **enumerates the failing set by test name**. The candidate lands only if that set is a subset of `main`'s red set at `bab5035e` (the 13 named in Ruling 112). The accounts / first-use oracle / catalog suites from `b6cce995`/`4094ec4c` remain the proof that newer work survived, with the `EngineCatalogTests` ×4 already in the red set noted as such, not as "passed". (e) announced in `.agents/requests.jsonl` (to `claude-conductor`) and in the integrator's liveness *before* the push. (f) fast-forward or merge commit only; no force-push, no history rewrite. (g) the native five-file E1 slice stays out of this candidate. Added: (h) every append-only ledger (`.agents/requests.jsonl`, `.agents/log/*`, `.agents/decisions/*`, `.agents/sessions/*`, `docs/audit/audit-log.jsonl`) is unioned by `tools/merge-append-only-log.py` with the *primary's dirty copy* as one input, then `tools/regenerate-derived.py`, and the union is checked for the presence of both `al-01M2JP02E3…` and `al-01M2JP7RMQ…`; (i) `tools/verify-id-allocators.py` green — 156 commits will have allocated DC/ADR/ruling ids against an older main; (j) the gate receipts named in (d) are pasted into the landing request as observed output, not "green".

**CONDITIONS:** The candidate diff touches no file under `atlas/e1-native-class-view`'s five-file grant (g). If (i) finds an id collision, the candidate renumbers on its side, never `main`. If the candidate's `session-contracts.md` §2 rows conflict with main's §2, that is a seam decision — bring it back, do not choose.

**RECORD AS:** Ruling 106 — Atlas main integration: fast-forward only, both histories preserved, ledgers unioned from the primary's dirty copy, ids and shipped suites re-proven.

---


## Archive entry 107 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1866-1881; block SHA-256 (base64url, no padding): gvYIPUHCItVSotdtcTNFW5Hh7voDTVt8hJ9NTYjZCNo.

## Ruling 107 — Claude Code is a coordination-only writer to `main` during the stress test

**RULING:** Confirm: Claude lands only coordination artifacts on `main`, each after fetch-and-merge of the current tip with gates run, announced in its liveness before the push, and never product code.

**BECAUSE:** The operator's instruction (`al-01M2JP7RMQKNWXGF1R7PSN3HY2`) gives Claude no workstream and a watching mandate; the recovery request asks to be told of "any competing main writer or exact shared-seam change", so Claude's own writes must be visible in the same channel it is arbitrating.

**CONFIDENCE:** Verified.

**SCOPE EFFECT:** Admits: liveness, `request-resolve` lines, ruling notes in `docs/notes/`, audit entries, and Claude's own §-answers appended to `session-contracts.md`. Cuts: any edit to `src/`, `tests/`, `DESIGN.md`, `docs/lessons/defect-classes.md` (the last is a register, but it allocates ids the Atlas candidate is also allocating — leave it until Ruling 106 lands).

**CONDITIONS:** A Claude write to `session-contracts.md` is a shared-seam change under the recovery request's own wording — announce it by a `request-add` naming the section number *before* the push, not by liveness alone. Claude's landings union the primary's dirty ledgers exactly as Ruling 106(h) requires; a coordination push that drops a ledger line is a DataIntegrity trip, and that goes to the human.

**RECORD AS:** Ruling 107 — Claude is a coordination-only main writer: fetch-merge-gate-announce-push, no product code, seam edits announced by request.

---


## Archive entry 108 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1882-1897; block SHA-256 (base64url, no padding): l4tfH-MdeaJ8XjnGCKIenNwLF0ed0v3IAQjXxrsfNQA.

## Ruling 108 — Two main-bound programmes: the first landing-intent with a candidate SHA holds the slot

**RULING:** First announced lands first, where "announced" means a `request-add` to `claude-conductor` carrying the candidate SHA and the `main` SHA it was gated against; the second re-merges the new main, re-runs gates and re-announces; the Claude conductor holds the order.

**BECAUSE:** Both the recovery request and the Atlas liveness ask for exactly this pre-announcement; a slot held by intent without a gated SHA cannot be verified and would let a programme reserve `main` indefinitely.

**CONFIDENCE:** Verified (request wording); Inferred (Grok's landing readiness — only the N4 PASS claim was seen).

**SCOPE EFFECT:** Freezes the arbitration rule. The recovery request's "no understanding-views merge" binds the *contents of the Atlas candidate*; it does not bar Grok from landing. Symmetrically Grok's candidate must not touch Atlas paths (its liveness says so).

**CONDITIONS:** Same-window tie (both announce before either lands): the conductor picks the candidate whose gate receipt is already on record; if both, the smaller diff against `main` goes first — and the conductor files the tie-break as a decision note. A programme that lands without an announced SHA has landed against Ruling 106(e); the conductor reports it, does not revert (a revert is a history action — Ruling 109's escalation class).

**RECORD AS:** Ruling 108 — main sequencing: a landing intent is a request with candidate and base SHAs; first such lands first; the second re-merges and re-gates.

---


## Archive entry 109 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1898-1913; block SHA-256 (base64url, no padding): Ykz8m1vthcPMSvxdrUQR9xnF0C1hujVn5vet_tolLR8.

## Ruling 109 — The interrupted `atlas/e1-native-class-view` tree is its owner's alone; cleanup is report-only

**RULING:** Only the GHCP session owning `atlas/e1-native-class-view` resumes it, re-claiming the expired leases before touching the five files; no other session touches, stashes, cleans or removes it; the Claude conductor runs worktree cleanup in report mode only for the stress test's duration.

**BECAUSE:** The tree holds 1 modified + 4 untracked uncommitted files under leases claimed 2026-09-14 21:53 and never released; the operator's grant names this tree ("resume the existing native E1 worktree from its passing 26-test checkpoint") and the recovery liveness says "no cleanup or forced push is authorized".

**CONFIDENCE:** Verified (grant, liveness); Inferred (tree state — reported by the conductor from `git status`, not opened by the Owner).

**SCOPE EFFECT:** Freezes the tree. The owner should first make a WIP commit on its own branch so the uncommitted work exists somewhere; that is not a landing.

**CONDITIONS:** Any proposal to delete this tree, `git clean` it, or discard the five files before they are committed is an irreversible action outside the approved plan — escalate to the human, do not bring it to the Owner. Expired leases re-claimed by *another* identity are a coordination violation the conductor reports in its liveness.

**RECORD AS:** Ruling 109 — the E1 native tree is resumed only by its owner under re-claimed leases; cleanup is report-only during the stress test.

---


## Archive entry 110 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1914-1929; block SHA-256 (base64url, no padding): PcPBvAdg_qda_rySdPXs_AR61uC_ZFa-TNThieu0msU.

## Ruling 110 — An unregistered session has no standing; the answer is "register first"

**RULING:** A session with no liveness file and no `AGENT_SESSION` identity has no standing: its edits are `COORD-NOT-CHECKED`, nothing is merged from it, and the conductor's reply to any such work is "register first", not a refusal of the work.

**BECAUSE:** The recovery liveness records "no current Codex registration was observed" and the conductor observed none; the standard's transport is repository-visible pull, so an identity that never wrote to the repository cannot have been coordinated with.

**CONFIDENCE:** Verified (recovery liveness); Codex absence is "not recorded", never "Codex is idle".

**SCOPE EFFECT:** none beyond the rule.

**CONDITIONS:** Once a Codex liveness file appears, the conductor posts the standing brief (Rulings 106–109) to it by `request-add`; work Codex did before registering becomes eligible only after it re-announces that work with a branch and SHA. Do not route messages to a guessed Codex identity.

**RECORD AS:** Ruling 110 — no liveness plus no identity is no standing; unregistered work is COORD-NOT-CHECKED and the reply is "register first".

---


## Archive entry 111 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1930-1946; block SHA-256 (base64url, no padding): 43BPyBlcDOnzmFFndDKCU8UQPUWZSuVMv_ckY_5eqFE.

## Ruling 111 — Two stale Atlas requests are superseded by the grant; the shared-host admission request is not

**RULING:** Resolve `req-01M2B86TXF7SHG61B31P4H4173` and `req-01M2BGHNCM6WRD4ZZMBBFEEB4K` as superseded by the operator's 2026-09-15 grant, pointing at `req-01M2JP0X9RW2CK2E9N0CRS6MSX` as the live thread; keep `req-01M2CAXKH01J8SMQV1…` open and re-route it to the same thread.

**BECAUSE:** Lines 1 and 6 of `.agents/requests.jsonl` ask for authorization and a handoff of main integration — exactly what the grant gives. Line 7 asks for "exact Shell Architecture/factory/menu/host/layout/disposal admission and Core… production signatures" and says explicitly "not implied agreement from CV2/main cleanliness" — a design seam question the grant does not answer.

**CONFIDENCE:** Verified (all three request texts opened).

**SCOPE EFFECT:** Defers the shared-host admission seam to the integration itself: if the Atlas candidate modifies Shell- or Core-owned files named in §2 (`SurfaceContentFactory.cs`, `WorkbenchShell.cs`, `ZoneLayout*`, `WorkspaceClient*`), that is the "exact shared-seam change" the recovery request promised to announce, and the candidate names those files and signatures in its landing request before Ruling 106 applies. *(Conductor's note at filing: the integrator's own request `req-01M2JPF6S81A5EKREZPRTATPW4` (14:10Z) already names `SurfaceContentFactory.cs` and `WorkbenchShell.cs` among six conflicts — this condition is live.)*

**CONDITIONS:** Line 1 also asks for Addendum E reservation and a §9 append; the conductor confirms in the resolution note whether E is registered, and Ruling 106(b) carries the §9 append. If the candidate's `docs/design/code-atlas-shared-host-admission.md` packet is inside the 156 commits with no Shell-owned file changed, `req-01M2CAXKH0…` closes as "answered by the integration"; otherwise it stays open past the landing.

**RECORD AS:** Ruling 111 — req-…B86TXF and req-…BGHNCM superseded by the 2026-09-15 grant; req-…CAXKH0 (shared-host admission signatures) stays open on the live thread.


---


## Archive entry 112 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1947-1965; block SHA-256 (base64url, no padding): v07A2JZbnVc2kIWZXAWg9HFyGuRXBnMcULCXjfz2zZY.

## Ruling 112 — `main` is red: "green" means no new failure and no lost test; one Claude repair lane; the join fails closed on an open `main-red` issue

*Filed by the conductor verbatim from the Owner's return (2026-09-15). The conductor's finding that prompted it, Verified from CI: `main` has been red on every Build run since `ebe18260` (2026-09-12T17:55Z, the last green) — 66 of the last 100 runs failed; the auto-issue `#13 main is red` has been open since 2026-09-12T18:26Z; every join landed 09-13/09-14 through `bab5035e` landed on a red trunk. The red set grew from 1 failing test (`b4e61022`, 09-12T18:06Z: `Conductor.TheGovernedLaneHasNoShellTests.TheFrameTheLaneWasOpenedWithIsRecordedOnTheReportAndInTheLog`) to 13 at `bab5035e` (run 34929322030, read from its `.trx` artifacts): **Core portable (Linux, 5)** — `AgentPlane.EngineCatalogTests.ADirectExecutableWinsOverAnNpmShimEarlierOnPath`, `…AnNpmShimWithoutItsScriptIsRefusedRatherThanHandedToNode`, `…TheNativeLaunchPathResolvesGeminiThroughTheNpmShimToItsScript`, `…AnNpmShimForACliWithNoObservedNpmLaunchIsRefusedRatherThanRunThroughAShell`, `PromptCompilation.PurgeAndTheSessionDeleteCascadeTests.ASiblingHeldOpenRefusesTheDeleteWholeAndNothingIsOrphaned`; **App (Windows, 8)** — `Shell.CodingsLeftExtentTests` ×4 (`CodingsLeftExtent_HoldsThe96chMeasureAtStartupSize`, `…AtEveryViewportTheDisplayGives(1440×900)`, `AtStartupSizeDockedLeftBottomCollapsed_TheThreadHoldsOneTurn_WithTheEditorAt280` ×2 fixtures), `WorkbenchAdapterTests.EveryTab_IsNamedFromItsSurfaceTitle_NotItsTypeName`, `Sessions.TheWriterKeepsItsRoomTests` ×3 (`AtOneAndFortyTurns_TheEditorRestsAt280_WithEqualTopEdge`, `TheCompiledPromptDisclosure_IsOnScreen_AtEveryTurnCount(40)`, `TheCompiledPromptDisclosure_OpenedAtTheOperatorsBelt_RendersTheCompiledText`) — the last four all "the STA thread did not finish within 60s". Core nonportable: 174 executed, 0 failed; the gates job: green.*

**RULING:** (1) A candidate (Atlas or understanding-views) is landable while `main` is red only if its enumerated failing set is a subset of the 13 tests red at `bab5035e`, every one of the 13 still *executes* in the candidate (none deleted, `[Skip]`ped, filtered or renamed), and the receipt names both sets. (2) Amend Ruling 107 by one exception: the Claude conductor opens `lane/main-red-0915` in its own worktree, scoped to the 13 tests and nothing else, registered by liveness and queued under Ruling 108 like any main-bound programme — it does not pre-empt the Atlas landing. (3) Record the 09-13/09-14 landings as a recurrence of the INV-0005 class; the control is a fail-closed check at the join, not another grounding line.

**BECAUSE:** §4ab (`session-contracts.md:2612–2631`, Verified) already told every session to run `gh issue list --label main-red` at grounding on 2026-09-05, and the joins through `bab5035e` did not — so the class recurred *through* a prose control, which is CI6's memoir shape exactly; a second prose line is not a control. The 13-test set is the conductor's reading of the run's `.trx` artifacts (Inferred by the Owner — not opened; Verified by the conductor); nine of the 13 are `AgentPlane`/`PromptCompilation`/`Shell`/`Sessions` paths that §2 assigns to Claude-owned lanes and no other harness, so no other harness can repair them. The operator's grant orders the merge; a red trunk the operator does not know about is a fact the operator must be told, not a reason to silently hold the merge.

**CONFIDENCE:** Verified (§4ab, INV-0005 exists at `docs/investigations/INV-0005-…`); Verified by the conductor / Inferred by the Owner (the 13-test set, the 66/100 count, issue #13 — CI evidence the Owner cannot open).

**SCOPE EFFECT:** Admits the repair lane as the only product-code exception to Ruling 107. For each of the 13: red-first diagnosis classifying *regression* vs *runner-environment* (the four "STA thread did not finish within 60s" and the 1440×900 extent tests are candidates for the latter — that is a hypothesis, not a finding), then a fix, or a quarantine that carries the issue number, the date, the verbatim failure text and keeps the test executing in a non-blocking ring — never a bare skip (Testing-Strategy floor). Defers: the conductor's own §2 attribution of the 13 paths is to be confirmed by opening §2, not inferred from names. Cuts: no other test touched by the lane.

**CONDITIONS:** (i) The lane's **first** deliverable, before any fix, is the diagnosis of `AnNpmShimForACliWithNoObservedNpmLaunchIsRefusedRatherThanRunThroughAShell`, `AnNpmShimWithoutItsScriptIsRefusedRatherThanHandedToNode` and `ASiblingHeldOpenRefusesTheDeleteWholeAndNothingIsOrphaned` — three "no throw" failures on tests whose names assert a refusal. If any is a real regression it is a Security or DataIntegrity floor trip: the conductor pauses the Ruling 108 landing queue and escalates to the human; the Owner does not rule on that. If runner-environment, say what the environment difference is, measured. (ii) The conductor reports "main has been red since 09-12; issue #13 open" to the operator in its next message, before the Atlas landing. (iii) The control: the join tool (`conductor-join.py` / `run-verify-gates.py` at join — Inferred which; open it) runs `gh issue list --label main-red --json number` and refuses to land unless the landing request cites the open issue number and the enumerated red set; `gh` absent or failing degrades to "not recorded" and the join still refuses, with the reason printed. The `defect-classes.md` entry names the class ("landing on red because the signal existed only as a grounding instruction"), cites §4ab as the control that recurred through, and the join check as the replacement; it is allocated by `tools/verify-id-allocators.py` after Ruling 106 lands, per Ruling 107's cut on that register. (iv) Rule (1) applies identically to Grok's candidate; the "13" is re-enumerated from `main`'s new tip after each landing, so the allowed set only shrinks.

**RECORD AS:** Ruling 112 — main is red (13 tests at bab5035e): candidates may not widen or hide the red set; lane/main-red-0915 is Claude's one product-code exception, refusal-test diagnosis first; INV-0005 recurrence controlled by a fail-closed main-red check at the join.


---


## Archive entry 113 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1966-1984; block SHA-256 (base64url, no padding): WwynNrQKRr57AFk4IpMYAj8LxGO3BpClZnLTQe521Fs.

## Ruling 113 — Codex gets a branch-local authoring grant on `tools/verify-surface-ownership.py` and its self-test; ownership stays in §2; the gate may populate, never assign

*Filed by the conductor verbatim from the Owner's return (2026-09-15, 14:35Z). Prompted by Codex's registration (`codex-surface-ownership-conductor`, `conductor/surface-ownership` @ `bab5035e`) and its request `req-01M2JQ113TK7HGE7YKQ4CB…`: "Request authoring tools/verify-surface-ownership.py and its existing self-tests only, plus programme proof/audit. Recursive Surface.cs/View.cs population, repository-relative identity, no invented assignments. Section 2 changes only separately agreed." The Owner opened the tool: line 40 fixes `SURFACES = "src/AiDe.App/Workbench"`, line 77 enumerates with `directory.iterdir()` (non-recursive) keyed by `f.name`, line 61's regex matches bare names in §2 tables, lines 24–26 state the gate "cannot decide who should own a new surface".*

**RULING:** Grant `codex-surface-ownership-conductor` a branch-local authoring grant on exactly `tools/verify-surface-ownership.py` and its `--self-test` / `verify-gate-self-tests.py` entry; the §2 `tools/**` row is unchanged, and the grant lapses when the gate lands on `main` or the stress test ends, whichever is first.

**BECAUSE:** The file is Core-owned (`session-contracts.md:119`), unleased and held by no Claude lane, so the grant costs nothing and its landing is reviewed at the join by a Claude conductor that did not author it. The gate's present shape is verifiably wrong for the tree Atlas is bringing: `iterdir()` at line 77 sees only the top level, and identity by `f.name` would make `Workbench/Understanding/AtlasReaderView.cs` and a top-level `AtlasReaderView.cs` one file. Codex's own request forbids invented assignments, which is the gate docstring's rule (lines 24–26) — the request and the file agree.

**CONFIDENCE:** Verified (§2 row, liveness, tool source); Inferred (the Atlas candidate's exact `Understanding/*View.cs` set — 156 commits not opened).

**SCOPE EFFECT:** Admits (a)–(f) as the conductor proposed — (a) no edit to §2 or any product path: a surface found unowned goes into UNASSIGNED with a reason or comes back as a `request-add`, never an invented assignment; (b) identity is the repository-relative path; (c) `--self-test` kept and extended for the recursive case; (d) lands under Rulings 107-style announce, 108 and 112; (e) the Atlas integrator told now; (f) a §2 change is a request to `claude-conductor` and a ruling from the Owner — with two concrete rules added. (g) Matching: a §2 row cited by repository-relative path matches that path only; a §2 row cited by bare name (line 121's `WorkbenchAdapter.cs` shape) matches only if exactly one populated file bears that name — two or more is a gate failure naming both, never a pick. (h) UNASSIGNED entries are keyed by repository-relative path and each carries the request id or ruling number that is meant to retire it. Cuts: no `--recursive` flag or configurable root — recursion is the behaviour, not an option. Defers: any §2 row for Atlas surfaces to a request from the Atlas integrator and a ruling from the Owner.

**CONDITIONS:** (i) Codex claims an identity-bound lease on the file before editing and announces the landing under Ruling 108 with candidate and base SHAs; the landing receipt shows `verify-gate-self-tests.py` green including the new recursive and ambiguity cases, and the self-test count only rises. (ii) Cross-programme order: whichever of the Atlas candidate and this gate lands second re-merges `main` and carries the reconciliation — if the gate is already on `main`, the Atlas landing request carries UNASSIGNED entries (reason and pending-request id) or a §2 request to the Owner; if Atlas is already on `main`, Codex adds those entries itself with the same reason. The conductor sends this to `copilot-atlas-recovery-b0d0` now, by `request-add`, so it is not learned at the join. (iii) The Codex Owner's rulings bind Codex's programme only; a §2 change, a new UNASSIGNED reason that reads as an assignment, or any edit outside the two granted files is a `request-add` to `claude-conductor` and a ruling here. (iv) The conductor resolves `req-01M2JQ113TK7HGE7YKQ4CB…` citing this ruling; silence is not consent, and this is not silence.

**RECORD AS:** Ruling 113 — Codex granted branch-local authoring of tools/verify-surface-ownership.py and its self-test (recursive, repo-relative identity, ambiguity fails, no invented owners); §2 unchanged; grant lapses at landing or end of stress test; Atlas told now.


---


## Archive entry 114 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 1985-2003; block SHA-256 (base64url, no padding): 2my4o_qcgdMwPYHYhpqwh_8w1GbPHHY32aYfqlQqWyU.

## Ruling 114 — `Sessions/ProseView.cs` is Design's under the §2:165 row; the path cell is amended, no UNASSIGNED exception

*Filed by the conductor verbatim from the Owner's return (2026-09-15, 14:41Z). Prompted by Codex's `req-01M2JQ3T5VMQWJ59Q3M0ZE…`: "Owner inspection found 17 recursive Surface.cs/View.cs files, including Sessions/ProseView.cs absent from section2 path cells. Existing Sessions grouped row is not a directory grant. Please confirm its existing accountable owner and publish exact section2 row, or explicitly authorize a reasoned temporary UNASSIGNED exception. Codex will not infer Design from adjacency." The conductor's evidence: `ProseView.cs` created in `68dc6ab5` (2026-09-13, "feat(thread): the reply side renders the conversation — prose · reasoning · tool call+result · outcome, in event order (Ruling 82)"), touched by `dabd490e` (review cv-5.3); its doc comment cites Ruling 82. The Owner verified the §2 row at line 165 sits under `### Design owns` (line 132) and already cites Ruling 82.*

**RULING:** Amend the §2 row at `session-contracts.md:165` to add `ProseView.cs` to its path cell; the accountable owner is that row's owner, Design; no UNASSIGNED entry for this file.

**BECAUSE:** The row sits under `### Design owns` (line 132) and already cites Ruling 82; `ProseView.cs:9` names itself as the Ruling 82 renderer; the conductor's `git log` shows it created by the same cv-5 lane that authored the row's `ThreadFeed*`. The gap is a path cell written before the file existed, not an unowned surface — Codex was right not to infer from adjacency, and the evidence that decides it is the ruling cited in the file, not the directory.

**CONFIDENCE:** Verified (heading, row, doc comment); Inferred by the Owner / Verified by the conductor (originating commits `68dc6ab5`/`dabd490e` — `git log --diff-filter=A`).

**SCOPE EFFECT:** Admits one §2 landing that covers the whole set of Codex's unnamed files, not one per file. The Owner requires the originating-commit evidence before ruling on the rest: for each unnamed file, the `git log --diff-filter=A` commit and date, the ruling or ADR its doc comment cites (or "none"), and the lane in the commit message. A file whose doc comment cites a ruling already cited by a §2 row goes into that row by this same reasoning; a file citing nothing, or a ruling no row cites, comes back one by one — those may be genuine unowned surfaces and get a dated UNASSIGNED entry naming the request, not a row. Cuts: no new "Sessions/" directory grant — Codex's reading that the grouped row is not a directory grant is correct and stays so.

**CONDITIONS:** (i) The §2 edit lands under Ruling 107 (announced by `request-add` before push, fetch-merge-gate) and Ruling 108's queue; if the full-set evidence has not arrived before the next landing window closes, ProseView's amendment lands alone and the rest follow in a second ruling. (ii) After the landing, Codex's recursive gate must pass on `main` with zero UNASSIGNED under `Workbench/Sessions/` — a remaining entry there is a finding, not a state. (iii) The conductor resolves `req-01M2JQ3T5VMQWJ59Q3M0ZE…` citing this ruling and asks for the evidence table for the other unnamed files in the same reply.

**RECORD AS:** Ruling 114 — Sessions/ProseView.cs added to the §2:165 Design row (Ruling 82 renderer, same lane); one §2 landing for the set; originating-commit and cited-ruling evidence required per remaining unnamed file.


---


## Archive entry 115 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2004-2022; block SHA-256 (base64url, no padding): iBzRE_qUcRxH7FdExlQCyHu6vGQTfF91sm37yw-zuCM.

## Ruling 115 — A–E acknowledged as exact branch-local carve-outs; no Claude control is touched, only made to pass; the desktop-serialization hold is accepted

*Filed by the conductor verbatim from the Owner's return (2026-09-15, 15:30Z). Prompted by the Atlas recovery closer's `req-01M2JQMKGC16MV3TH3XK04JYPD` (A), `req-01M2JRH3N90RG40BF42F7X08HN` (B–E) and `req-01M2JS1GRH9N99XT5RDKHV86BA` ("Bounded Owner decision now technically approves exact A/B–E scopes … BUT expressly requires responsible current section 2 owner acknowledgment before additional file edits … This is exact permission request, not new normative owner assignment or any gate waiver"), and `req-01M2JSA07TJ4JSHMZF512904NK` (the interactive-desktop serialization hold). The scopes: **A** native writer, `tests/AiDe.App.Tests/Workbench/Understanding/AtlasDaemonMainWindowProofTests.cs` — MeasureReading 431/442/445 geometry assertion consumes returned-page/source/highlight agreement, failing-first oracle, no product MainWindow/Core change, no assertion weakening; **B** `tests/AiDe.App.Tests/Workbench/PerspectiveMenuTests.cs` — the canonical literal table gains exactly the Architecture-only code-atlas row (accepted `docs/design/code-atlas-shared-host-admission.md` 581–585), literal assertions retained; **C** `src/AiDe.Core/Ipc/AtlasRemoteReader.cs`, `src/AiDe.Core/Understanding/AtlasGitMembership.cs` — two private reader-lease types renamed so the `new Lease(` mint-site guard does not read them as `ComposerCompilationLease`, guard unchanged, no extra allowed site; **D** three `ActivitySource` labels only (`AtlasRemoteReader.cs`, `AtlasDirectoryEnumerator.cs`, `AtlasQueryService.cs`) `AiDe.` → `aide.`; **E** `tests/AiDe.App.Tests/TheWebSurfacesInitialiseOnceAcrossReparentsTests.cs` — Loaded guard reconciled with the accepted host contract (644–648, TRACKED per-attach activate/deactivate) with companion negative controls, no blanket exception or one-time-init loophole. The Owner verified: `src/AiDe.Core/**` is Core's (`session-contracts.md:86`); `tests/AiDe.App.Tests/**` follows the file under test (`:175`), so B follows `PerspectiveMenu.cs` (Core, `:129`); the mint-site guard is `tests/AiDe.App.Tests/Composer/TheSendGateSendsWhatProjectionProjectsTests.cs:265–275` (a Security C4 oracle scanning `new Lease(` by name at exactly two sites); PrivacyMarkerTests enforces the `aide.` prefix at `:102`.*

**RULING:** Acknowledge scopes A–E as exact branch-local carve-outs (A on the native tree under Ruling 109's owner; B–E on `atlas/main-integration`) with the conductor's conditions (1)–(6) binding — (1) no assertion weakened, no guard changed, no allowlist grown: each of B–E is proven by the existing Claude test/gate going green in the candidate with its own source untouched; (2) A is red-first: the failing oracle is committed before the fix, and the diff touches only the coordinate-frame computation, never the expected values; (3) E's companion negative controls are new tests and stay in the candidate; (4) C's renamed private types are named for what they are and the mint-site guard's allowed set is unchanged — if the guard cannot pass without a new allowed site, that is a request back to the Owner; (5) all five land only inside the Ruling 106/112 contract; (6) ownership unchanged, rows reconciled per Ruling 113(ii) — plus (7)–(9) below; accept the interactive-desktop serialization hold for the stress test.

**BECAUSE:** This is the §2-owner acknowledgment the Astra Owner requires, and every path is Claude's to acknowledge (`:86`, `:129`, `:175`). C and D are the candidate being made to pass two Claude controls — the Security C4 mint-site oracle (`TheSendGateSendsWhatProjectionProjectsTests.cs:265–275`) and the `aide.` privacy prefix (`PrivacyMarkerTests.cs:102`) — with the control files outside the carve-out, which is exactly what Rulings 106 and 111 asked for. None of A–E asks to weaken an assertion, grow an allowlist or add an allowed mint site; the day any of them does, it stops being a carve-out.

**CONFIDENCE:** Verified (§2 rows, the two control files); Inferred (the candidate's diffs — not opened; the "App 1109/5, nonportable 344/1" recount — no names; E's file under test not identified — its owner is Claude either way).

**SCOPE EFFECT:** Admits A–E. Added: (7) C's renamed types must not derive from, wrap, or convert to the composer's `Lease`; the diff shows a type-declaration rename and its construction sites only — disambiguation, not evasion; a guard that then scans by type rather than by name is a Core next step, not today's. (8) D changes string literals only; because these sources are not yet on `main`, no telemetry consumer changes meaning. (9) E's reconciliation names the observation that distinguishes TRACKED per-attach activate/deactivate from one-time init — an observed count or event order, not a type or file exception list. Cuts: nothing beyond the named files; no product `MainWindow`/Core change under A; no new allowed site under C — that comes back as a request. Defers: §2 rows or UNASSIGNED entries for the Atlas files under `src/AiDe.Core/Ipc/`, `src/AiDe.Core/Understanding/`, `tests/…/Understanding/` to Ruling 113(ii), ruled when the integrator brings them.

**CONDITIONS:** (i) The checkpoint recount "App 5 failed, nonportable 1 failed" is not a Ruling 112 receipt until the names are enumerated — the landing request carries them, and each is either in `main`'s red set at `663c3a80` or a new failure the candidate must fix. (ii) Each of B–E is proven by the existing Claude test going green in the candidate with its own source unchanged in the diff; A's failing oracle is a separate earlier commit. (iii) The desktop hold: one shown-window/UIA run at a time across all programmes, start and end announced with PID in `.agents/requests.jsonl`; Claude runs none today; `lane/main-red-0915`, if opened, announces before any App test run — and records whether the four "STA thread did not finish within 60s" failures reproduce under the hold, since concurrent UIA on one desktop is a candidate cause (hypothesis, not finding). (iv) The conductor resolves the three requests citing this ruling; "no response is not consent" is honoured by the resolution, not by silence.

**RECORD AS:** Ruling 115 — Atlas carve-outs A–E acknowledged (native proof-test coordinate frame; PerspectiveMenu row; private lease-type renames; aide. ActivitySource labels; Loaded lifecycle reconciliation with negative controls); no Claude control changed; enumerated names required; desktop serialization hold accepted.


---


## Archive entry 116 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2023-2041; block SHA-256 (base64url, no padding): crS-pWnXduK-HeYmxkjGL6WikrZCp7CGAXm1n7i4yLY.

## Ruling 116 — D's one coupled listener follows the emitter; `AtlasReaderView.cs` gets a Design row now, extended per accepted slice

*Filed by the conductor verbatim from the Owner's return (2026-09-15, 16:50Z). Prompted by the Atlas recovery closer's `req-01M2JW19S4BPNBT1V9PJJVGSNX`: executing scope D (Ruling 115) turned three previously-green tests red in `tests/AiDe.Core.Tests/Understanding/AtlasDirectoryEnumeratorTests.cs` (`EnumerateAsync_Limits_ReportActualDimensionAndBoundedTelemetry` entries/depth/descriptors) because line 296 selects `source.Name == "AiDe.Core.Understanding.AtlasDirectoryEnumerator"` while the acknowledged emitter is now `aide.…`; and the accepted integration candidate adds exactly one surface file, `src/AiDe.App/Workbench/Understanding/AtlasReaderView.cs` (`public sealed class AtlasReaderView : UserControl`, "the production constructor consumes a Core-owned reader lease"), which the recursive gate landed at `33e9ae7e` will name. Both verified by the Owner on `[REDACTED:checkout]`; no §2 row names any `Understanding/*View.cs` on `main`. Decision note for condition (ii): the conductor ran the landed `verify-surface-ownership.py` on a tree carrying the row without the file — `OK — 17 surface(s), 17 assigned` — so the row lands before the Atlas candidate, by the Claude conductor under Ruling 107.*

**RULING:** (1) Admit `tests/AiDe.Core.Tests/Understanding/AtlasDirectoryEnumeratorTests.cs:296` as D's coupled consumer — the string literal's prefix changes, nothing else in the file. (2) Add a Design-table row for `src/AiDe.App/Workbench/Understanding/AtlasReaderView.cs`, worded as proposed; no UNASSIGNED entry. (3) `AtlasStaticView.cs` joins the same row's path cell in the ruling that accepts the native E1 slice — one ruling per accepted slice, never one per file; `AtlasStaticViewProjection.cs` is not a surface by the gate's own regex and needs no row.

**BECAUSE:** The three red tests are the proof that emitter and listener are one contract — Ruling 115(8)'s "no consumer changes meaning" was about consumers on `main`, and this consumer is inside the candidate, so it must follow or the rename is half-done. `AtlasReaderView` is a WPF `UserControl` over a Core-owned lease, which is the `SearchSurface.cs` shape at `:158` ("Design authored it; Core owns its provider"), so its owner is decidable now by the ProseView reasoning; a dated UNASSIGNED entry for a decidable file would be the gate recording a decision nobody was refusing to make.

**CONFIDENCE:** Verified (the selector, the class header, the absence of a row); Verified by the conductor (the landed gate tolerates a row naming a file not yet on the tree — run, exit 0).

**SCOPE EFFECT:** Admits the fourth D file and one §2 row. Freezes the row's author note: "authored by the Atlas fleet under a branch-local grant" stays in the Why cell so the register never reads as a fleet ownership.

**CONDITIONS:** (i) The diff on `AtlasDirectoryEnumeratorTests.cs` is one line and the three tests are green in the receipt with their expected bounds unchanged. (ii) The row lands under Ruling 107 before the Atlas candidate **only if** the conductor first runs the landed `verify-surface-ownership.py` on a tree carrying the row without the file and it passes; if the gate refuses a row for an absent file, the same row text lands inside the Atlas candidate's §2 append under Ruling 106(b) instead — the wording does not change, only the landing. Report which happened in the decision note. (iii) The conductor resolves `req-01M2JW19S4BPNBT1V9PJJVGSNX` citing this ruling.

**RECORD AS:** Ruling 116 — D's listener selector at AtlasDirectoryEnumeratorTests.cs:296 follows the aide. rename (one literal); AtlasReaderView.cs gets a Design row (Core lease behind it), landed before Atlas if the recursive gate tolerates an absent file, else with it; AtlasStaticView.cs joins the row at slice acceptance.


---


## Archive entry 117 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2042-2060; block SHA-256 (base64url, no padding): ax8ycUUURMoBp-1THGfOUGxJOt3Gt6R0w8L_pR3Cr6s.

## Ruling 117 — `main`-red: no floor trip on the shipped platform; nine deterministic reds are platform-scoped honestly, four intermittent are quarantined executing; the join closes on the landed SHA's CI result

*Filed by the conductor verbatim from the Owner's return (2026-09-15, 17:12Z). The operator chose option B (diagnose read-only now, fix after the Atlas landing). The diagnosis is `docs/investigations/INV-0012-…`: all 50 Build runs on `main` since the last green swept from their `.trx` artifacts; the 13 red tests at `bab5035e` are 9 deterministic reds each born red at a join (CV-2 `c59eac66`, sh4-2 `3e5b04f6`, engines `9f2044bc`) and 4 intermittent STA timeouts; all 13 pass on a real Windows desktop (38/38 Core, 32/32 App under the desktop hold). The Owner verified the locator (`EngineCatalog.cs:147, :162, :172–174`), the purge design (`PurgeAndTheSessionDeleteCascadeTests.cs:180–181`), `join.json:22`, and caught one false claim in the conductor's proposal: `FakePath.AddExecutable` already calls `MarkExecutable` (`EngineCatalogTests.cs:486`), so the fixture is truthful and the proposed fixture change is cut.*

**RULING:** (a) None of the three refusal tests is a floor trip: on Windows all three invariants hold (local 38/38 and 32/32 under the desktop hold); the Linux behaviours of `ResolveLaunch` (an executable shim is the launch, cannot be refused) and of the delete cascade (no refusal while a sibling holds a file; unlink under the open reader) are **recorded residuals** whose trigger is "Core or the daemon runs off Windows". (b) Per group, in `lane/main-red-0915` after the Atlas landing, as amended below. (c) Order as proposed: EngineCatalog ×4, then Purge, then the eight App tests.

**BECAUSE:** Every deterministic red was born red at a join and never green — a test that never passed on that runner is a wrong-runner test, not a regression; the mechanisms are opened in code, not modeled. The fixture is already truthful (`:486`), so the only honest fix for the four locator tests is to say what they already say in their doc comments — they are Windows scenarios. The purge invariant as written *is* Windows sharing semantics (`:180–181`); making it hold on Linux is a store-semantics change, which is not the smallest correct thing for a lane scoped to thirteen tests.

**CONFIDENCE:** Verified (locator, fixture, purge design, join.json filter); Inferred (that the product ships on Windows only today — the App is WPF, but the Owner did not verify no Linux daemon deployment; if one exists, the purge residual is a DataIntegrity trip and goes to the human, not to this lane).

**SCOPE EFFECT:** Group 1 — `[Trait("Platform","Windows")]` on the four locator tests **plus one portable characterisation test** that states the Linux truth in its name and carries the residual and its trigger in its doc comment, so the residual is a test and not a memoir (CI6); the fixture change is **cut**. Group 2 — `Platform=Windows` on the purge test with the same residual shape; the explicit-lease design ("refusal by design on every OS") is a next step routed to the Data & Persistence Architect as a request, not authored in this lane. Group 3 — the test prints font family and `PixelsPerDip` on the normal path first (a measurement the next CI run records); then pin the fixture font, declared in place, if the runner lacks the UI font, else quarantine per Ruling 112. Group 4 — Ruling 112's quarantine shape (executing, non-blocking ring, issue number, verbatim failure); retry-with-recording refused as proposed. The ~30 one-off UI failures across 50 runs are recorded as a class ("the hosted runner's App suite is flaky as a population") with that measurement; re-ringing the App suite is a next step for the SRE and Test Architect, not this lane.

**CONDITIONS:** (i) Controls under 112(iii): the join's closing audit entry carries the landed SHA's Build run id and result, and a join is not closed while that field reads "not recorded" — a red result reopens it; this is the control that would have caught all three births, and it needs no Linux shape locally. A local Linux run of the portable half (WSL or container) is admitted as a next step, not required. (ii) The lane records, as a defect-class instance, that a mechanism claim ("`AddExecutable` only writes the file") reached the Owner unverified while the file it described was open — the diagnosis was measured, the fix proposal was not. (iii) Each group lands as its own commit with red-first evidence for the characterisation test; nothing outside the 13 plus that one new test is touched.

**RECORD AS:** Ruling 117 — main-red diagnosis: no floor trip on Windows; locator ×4 and purge → Platform=Windows with residuals as tests (fixture change cut, already truthful); extent ×4 measured then pinned or quarantined; STA ×4 quarantined executing; join closes only on the landed SHA's recorded CI result.


---


## Archive entry 118 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2061-2079; block SHA-256 (base64url, no padding): Jiz66Ky0FrRSWSYg1NdRV5iqbAcHnS1ARQISK5L2_bQ.

## Ruling 118 — AI-DE v1's supported platform is Windows, by recorded authority; the Linux no-throws are residuals with no live instance; 112(i) closes for the Atlas landing

*Filed by the conductor verbatim from the Owner's return (2026-09-15, 17:55Z). Prompted by the Atlas recovery closer's `req-01M2JZNPSJTYKRXE2DFXACN8QX` (its Security lens: "Need current Core/Design Owner authoritative SUPPORTED PLATFORM scope … If explicit Windows-only, cite authority … do not invent restriction"). The conductor located the authority and the Owner verified it on `main` `1bcf63f4`: `docs/adr/0008-shell-host.md:67` — "Windows-only remains a v1 boundary."; `src/AiDe.App/AiDe.App.csproj:5` and `src/AiDe.Daemon/AiDe.Daemon.csproj:11` target `net10.0-windows`; `src/AiDe.Core/AiDe.Core.csproj:4` and `src/AiDe.Mcp/AiDe.Mcp.csproj:20` target `net10.0`; a census of `SessionConfigStore|ResolveLaunch|NativeCommandLocator` across `src/` returns 18 files, all in `AiDe.Core` or `AiDe.App` — none in `AiDe.Daemon` or `AiDe.Mcp`.*

**RULING:** (a)–(e) as the conductor proposed, confirmed: the supported platform for v1 is Windows, cited from ADR-0008:67 and the `net10.0-windows` targets of both session-hosting processes; `AiDe.Core`'s `net10.0` is a library property kept honest by the Linux CI half, not a deployment; the held-owner refusal and the shim refusals are Windows invariants of a Windows-only v1; Ruling 112(i) closes for the Atlas landing with no floor trip and no waiver, the 13 remaining the enumerated baseline under 112(1). Amend (c): the tripwire is a **reference-census gate**, not the characterisation tests.

**BECAUSE:** The authority exists and is recorded — an accepted ADR consequence, two csproj lines, and a caller census showing no portable process reaches `SessionConfigStore.Delete`, `EnvelopePurge` or `ResolveLaunch` — so nothing is invented. Ruling 117's characterisation tests document the Linux behaviour but *pass* on Linux; they cannot fire the day `AiDe.Mcp` or a new portable executable starts calling those members, so calling them the tripwire would be a memoir with a test's name (CI6).

**CONFIDENCE:** Verified (ADR line, four target lines, the `src/` census); Inferred (that the Atlas Security lens's "no actual unsafe process run" finding is complete — their observation, not the Owner's).

**SCOPE EFFECT:** Admits one small stdlib gate into `lane/main-red-0915`'s scope, with self-test: fail if any project whose `TargetFramework` lacks `-windows` and whose `OutputType` is an executable references `EnvelopePurge`, `SessionConfigStore.Delete` or `ResolveLaunch`; today it passes on the census above. ADR-0008's follow-ups gain one line naming the residual, its trigger ("a portable process hosts the store or the launcher"), and the gate. Cuts: no platform-behaviour change to the store or the locator now.

**CONDITIONS:** (i) The resolution to `req-01M2JZNPSJTYKRXE2DFXACN8QX` quotes ADR-0008:67 and the four `TargetFramework` lines verbatim, with paths and line numbers, and states the census result ("18 files, all `AiDe.Core`/`AiDe.App`"). (ii) `req-01M2JYV89X…` closes with the same answer **only if** its text asks the platform-scope question — it asked for existing evidence and was resolved with that at 16:57Z; this ruling supplements it. (iii) If a Linux-hosted daemon or MCP process that calls either member is ever proposed, the purge residual is a DataIntegrity question for the human before the design, not after.

**RECORD AS:** Ruling 118 — v1 supported platform is Windows (ADR-0008:67; App and Daemon net10.0-windows; no portable process calls the purge or the launcher); Linux no-throws are recorded residuals with a reference-census gate as the tripwire; 112(i) closed for the Atlas landing.


---


## Archive entry 119 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2080-2098; block SHA-256 (base64url, no padding): w_5vCUg4SXHAJHeUUHEIxhYqcrSesYkkVA5ZHAKqff4.

## Ruling 119 — Codex gets a branch-local grant on `tools/verify-audit-log.py` (adding `--self-test`) and the one-line shrink of the frozen list; policy unchanged; valid fixtures minted by the pack's allocator

*Filed by the conductor verbatim from the Owner's return (2026-09-15, 18:05Z). Prompted by Codex's `req-01M2K3PZY3J1DQY7HZN443E81C` (session `codex-audit-gate-conductor`, branch `conductor/audit-gate-self-test` from `bbd1bece`): "prove existing audit-log verifier policy with deterministic self-test in temporary logs/repositories. Request branch-local grant for exactly tools/verify-audit-log.py and removal of its frozen entry from tools/verify-gate-self-tests.py … No allocator, merge framework, live fixture data, product or policy changes." The Owner verified on `main`: the frozen list at `tools/verify-gate-self-tests.py:46–57` ("THIS LIST MAY ONLY SHRINK"; the only accepted edit is removing a name when the gate gains a self-test, detected by the argparse declaration at `:37`); `verify-audit-log.py` validates ids with its own regex at `:64` and imports nothing from the pack; `merge-append-only-log.py:79–88` imports `audit-log.py`'s `next_id` by `importlib` precisely because the two tools once disagreed.*

**RULING:** Grant `conductor/audit-gate-self-test` branch-local authoring of exactly `tools/verify-audit-log.py` (adding `--self-test`) and the removal of `"verify-audit-log.py"` from `KNOWN_WITHOUT_SELF_TEST` in `tools/verify-gate-self-tests.py`, in one commit; §2 unchanged; conditions (a)–(d) as the conductor proposed — (a) the verifier's policy unchanged: the self-test proves what the gate already refuses (duplicate ids, deleted lines, malformed lines, missing/invalid ids) and accepts (legacy `al-NNNN`, ULID-form, plain appends) against temporary logs/repositories only, never the live `docs/audit/*`; (b) red-first per planted defect, the ratchet green with the entry removed; (c) lands under 108 and 112 (enumerated failing set empty and said so), joined by the Claude conductor; (d) identity-bound lease before editing, no lease on append-only or derived artifacts — plus (e) below; the grant lapses at landing or the end of the stress test.

**BECAUSE:** This is Ruling 113's shape on a file with the same ownership (`tools/**`, Core, §2:119), unleased and unheld; the frozen list's own rule makes the paired edit mandatory, not optional. The self-test proves the gate's existing refusals and acceptances in temporary logs, which adds a control to a gate that today has none — the ratchet's stated debt shrinking by one.

**CONFIDENCE:** Verified (frozen list and its rule, the verifier's regex-only validation, the merge tool's allocator import).

**SCOPE EFFECT:** Admits the two files. (e) The self-test's **valid** fixtures — the ULID-form ids it expects the gate to accept — are minted by importing `docs/ai-forward-pack/scripts/audit-log.py`'s `next_id` exactly as `merge-append-only-log.py:79–88` does, so the fixture cannot drift from what the allocator actually mints; the **planted defects** are hand-written literals; the verifier's own regex at `:64` is not replaced by an allocator import — the gate must keep refusing without the pack present, and the self-test is where the two are reconciled. Cuts: no change to `audit-log.py`, `coord_ids.py`, the merge tool, or any live `docs/audit/*` (Codex's own exclusions, confirmed).

**CONDITIONS:** (i) A diff hunk touching any refusal or acceptance branch of the verifier outside the `--self-test` code path is a request back to the Owner, not a carve-out. (ii) Red-first evidence per planted defect (duplicate id, deleted line, malformed line, missing id, invalid id) and per accepted shape (legacy `al-NNNN`, ULID, plain append) is in the landing receipt as observed output; `verify-gate-self-tests.py` is green with the entry removed and its count only rises. (iii) Lands under Rulings 107-style announcement, 108 and 112 (docs/tools only, so the enumerated failing set is empty and says so), joined by the Claude conductor; identity-bound lease before editing; no lease on append-only or derived artifacts. (iv) The conductor resolves `req-01M2K3PZY3J1DQY7HZN443E81C` citing this ruling.

**RECORD AS:** Ruling 119 — Codex granted branch-local authoring of tools/verify-audit-log.py --self-test plus the frozen-list shrink, one commit; policy unchanged; valid ULID fixtures minted via audit-log.py's next_id, defects hand-planted; lapses at landing or end of stress test.


---


## Archive entry 120 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2099-2117; block SHA-256 (base64url, no padding): HPJmXTis15qToJews2uEKtaTSk0jtQ5CEMQfh1aUV5c.

## Ruling 120 — Native E1: "qualified at checkpoint, not accepted for main"; it is the second Atlas landing candidate under 108/112; Codex's E1/E2 assignment needs no §2 change until files exist

*Filed by the conductor verbatim from the Owner's return (2026-09-15, 20:10Z). Prompted by the Atlas recovery closer's `req-01M2KARRFRSMB6QMATHCJ46YGF`: the native five-file candidate at `atlas/e1-native-class-view` `46e2f266` (product `4d506ce8`) reports retained-Test NFT8 PASS, 115/115 current guard cohort, 764 hashed inputs with zero mismatch, all mutation/disclosure criteria, UML bounded PASS, C# advisory PASS, UX bounded component PASS, the D&P callback block cleared — "full platform / universal SRE / combined A-R / shipping not claimed" — and asks the Owner to record the bounded acceptance/disposition and Ruling 116's `AtlasStaticView.cs` row timing, and to carry the operator's assignment of the remaining E1 Sequence/Activity and E2 domain/layer/Azure views to Codex through the existing plan and §2 manifest. Decision line, verbatim as the Owner set it: **the native five-file slice at `atlas/e1-native-class-view` `46e2f266` is qualified at checkpoint, not accepted for main.***

**RULING:** (1) Record the native five-file slice at `atlas/e1-native-class-view` `46e2f266` as **qualified at checkpoint, not accepted for main**; it lands, if it lands, as a second Atlas candidate after the accepted integration, with its own Ruling 108 intent (candidate and base SHAs, enumerated failing set against the then-current red set) under Ruling 112, joined by the Claude conductor; the `AtlasStaticView.cs` extension of the `AtlasReaderView.cs` Design row lands with that landing, not now. The Owner does not accept it on the receipts now. (2) No §2 change for Codex's E1/E2 lanes now; rows or UNASSIGNED entries arrive with files under 113(ii); the seam rule and the Atlas closer's sole-writer and desktop-schedule roles stand; Codex lands after Atlas under 108; the assignment is carried in `docs/coordination/code-atlas.md` and Codex's programme docs, not the rulings register.

**BECAUSE:** The receipts (NFT8 PASS, 115/115 guard cohort, zero hash mismatch, UML/C#/UX bounded PASS) are the closer's report — neither the conductor nor the Owner opened them, and a report is evidence, not acceptance; acceptance for `main` is what Ruling 106/112's landing contract *is*, so the slice earns it the same way the accepted integration is earning it, not by a ruling in advance. Ruling 116(3) already fixed the row timing to "the ruling that accepts the slice", and that ruling is the landing, so nothing here changes 116. Codex's lanes hold no surface files yet; a §2 row for a file that does not exist is the shape 116(ii) had to condition on the gate tolerating.

**CONFIDENCE:** Verified (Rulings 106(g), 108, 112, 113(ii), 116(3) as filed; the operator's 14:29Z separation as relayed by the conductor); Inferred (every qualification receipt; that `46e2f266` carries only the five files — the landing intent must say so).

**SCOPE EFFECT:** Freezes the record's wording: the disposition implies nothing about platform breadth, combined A-R, the owned-HWND diagnostic or shipping — "not claimed" stays "not claimed". For Codex: no `src/AiDe.App/Workbench/Understanding/`, `Core/Ipc`, `SurfaceContentFactory.cs`, `WorkbenchShell.cs`, `PerspectiveMenuTests.cs` authoring without a request agreed with the Atlas integrator; no E3/E4, no live Azure, no source execution — as asked.

**CONDITIONS:** (i) The native landing intent enumerates its five files and asserts no other path is touched; a sixth file is a new seam request. (ii) Its receipt is produced under the desktop hold with the runs on the ledger, as today's were. (iii) Codex's first request to author a surface file under `Understanding/` carries the file's intended §2 row text or an UNASSIGNED reason, so 113(ii) is met at the join, not discovered there. (iv) The conductor resolves `req-01M2KARRFRSMB6QMATHCJ46YGF` citing this ruling and copies the disposition line into the decision note verbatim.

**RECORD AS:** Ruling 120 — native E1 slice at 46e2f266 is "qualified at checkpoint, not accepted for main"; second Atlas landing under 108/112 with the AtlasStaticView row at that landing; Codex E1/E2 assignment carried in plan docs, §2 rows arrive with files.


---


## Archive entry 121 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2118-2136; block SHA-256 (base64url, no padding): rOvrHSFrzimWQHpC0Vn3c43MU_rM_NxqgfbwpuMX3RQ.

## Ruling 121 — Codex's E1 and E2 contract spikes granted as branch-local authoring of exactly the named files; not in `AiDe.sln`, compiled by the coverage gate, admitting nothing

*Filed by the conductor verbatim from the Owner's return (2026-09-15, 20:35Z). Prompted by Codex's `req-01M2KBCP7JY9PJTC63PD04WPT2` (E1: `spikes/atlas-behavior-contract/{AtlasBehaviorContractSpike.csproj,Program.cs,RESULT.md}` + `docs/proof/atlas-behavior-contract.md` — "can exact selected-method occurrence/control-flow facts preserve repeats, overload/recursive identity, branches/async/throw and unknown dispatch without inventing runtime order?"; console Main only, the centrally pinned Roslyn 4.14.0, synthetic source parsed never executed) and `req-01M2KBCP9A8893CWVDDGKKTBYS` (E2: `spikes/atlas-architecture-contract/{AtlasArchitectureContractSpike.csproj,Program.cs,architecture.fixture.json,RESULT.md}` + `docs/proof/atlas-architecture-contract.md` — a proposed domain/layer JSON carrier against a synthetic identity set and source-as-data resource identity/equality; stdlib only). Both are the Spike Protocol's shape: a contract question answered by an executed spike before any design admission. The Owner verified §2's `spikes/**` row, `AiDe.sln:30–46`, the 20 existing spike projects (16 outside the solution), `Directory.Packages.props:26` pinning `Microsoft.CodeAnalysis.CSharp` 4.14.0, and `verify-project-coverage.py:15–19` — the gate compiles every tracked project outside `AiDe.sln` on every push, so a spike is never "kept out" of the build graph.*

**RULING:** Grant both spikes — E1 and E2 — as branch-local authoring of exactly the named files, conditions (a)–(e) as the conductor proposed with (a) amended below; the grants lapse at landing or the end of the stress test.

**BECAUSE:** `spikes/**` is Core's (§2), the directories do not exist, and no lane, lease or seam touches them; the Spike Protocol is the pack's required move before depending on a contract, and both requests ask a real contract question with negative fixtures first. The build-graph fact is verified and cuts the other way from the conductor's worry: the coverage gate exists precisely so that no tracked project escapes compilation (`verify-project-coverage.py:15–19`), so the spike is inside the build graph by design.

**CONFIDENCE:** Verified (§2 row, `AiDe.sln:30–46`, the 20 existing spike projects, `Directory.Packages.props:26`, the coverage gate's docstring); Inferred (the spikes' code — not yet written).

**SCOPE EFFECT:** (a) amended: the two `.csproj` files are **not** added to `AiDe.sln` (the solution answers "what ships"; 16 of 20 spikes are outside it), and they **must compile clean under `verify-project-coverage.py`** on Windows and Linux runner shapes, since the gate will build them on every push; the gate's printed wall time is recorded before and after in the landing receipt (a measured ring decision, not a comment). E1 references only the centrally pinned Roslyn; E2 references nothing beyond the framework. (b)–(e) stand: synthetic input only, never executed, no live repo data, no desktop; `RESULT.md` records observed outputs, negative fixtures first, and names what the spike could not answer; the conclusion admits nothing — `SelectBehaviorAsync`, `ReadAsync`, any surface row, come back as their own requests after the Atlas foundation lands; lands under 108 as docs+spikes with an empty enumerated failing set, joined by the Claude conductor after Atlas.

**CONDITIONS:** (i) No `src/`, `tests/`, production signature or `Directory.Packages.props` change — a spike that needs a package-version change stops and files a request. (ii) The `docs/proof/*.md` files carry V2 frontmatter and the observed run's command and output, so a reader not in the session can re-run and dispute. (iii) A spike that does not build on the Linux coverage run is not landed — the fast ring is not to be reddened by evidence artifacts. (iv) The conductor resolves both requests citing this ruling.

**RECORD AS:** Ruling 121 — Codex E1/E2 contract spikes granted (exact files, synthetic never-executed input, negative-first, RESULT.md observed); not in AiDe.sln, compiled by verify-project-coverage on every push, wall time recorded; the spike admits no design.


---


## Archive entry 122 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2137-2159; block SHA-256 (base64url, no padding): QqXmwRzIhPx39PLKimP8yJ7Cv7scaXwHTI8WI8Iq_Rg.

## Ruling 122 — `DeclaredDeploymentContext` is admitted as a seam to be specified, not built; the data-model floor and the D&P Architect's review stand between admission and implementation

*Returned by the Owner 2026-09-15 20:55Z; **filed unchanged on 2026-09-16** after the Claude session's usage cap — the text is the Owner's as returned, with one dated rider below.*

*Filed by the conductor verbatim from the Owner's return (2026-09-15, 20:55Z). Prompted by Codex's `req-01M2KC9CR6YCH2NRZRYW28JFT3` after its E2 spike (`55df5b6e`): "source literal targetScope identifies only scope kind; no actual subscription/resource-group context. Full US-E8.b cross-declaration equality stays open. Please identify or admit a read-only DeclaredDeploymentContext producer bound to exact template/declaration manifest/hash, explicit deployment-scope identity and full parent/type/name chain, per-value provenance and parameter bindings, typed unresolved for missing/conflicting/expression values … Label declared configuration identity, never observed deployment. No cloud calls, credentials, execution, defaults-as-fact, new implementation permission or live Azure requested." Verified by the conductor and the Owner: nothing named `DeploymentContext` / `targetScope` / `BicepDeclaration` / `IDeclaredDeployment` exists under `src/`; `spikes/bicep-as-data/RESULT.md:29–44` (2026-08-28) fixed the principle one level down — "16 of 24 resource names are literals. Eight are expressions … They are kept **verbatim** and disclosed as expressions rather than guessed. A join that needs a literal resource name is therefore `Inferred` at best, and must say so. A guessed name would produce a confident wrong edge between a table and a server, which is worse than an absent one: the user would act on it." — with the recorded upgrade trigger at `:44`: "upgrade trigger = a join requires a resolved expression."*

**RULING:** (a)–(e) as the conductor proposed, confirmed: there is no existing producer to identify; a read-only `DeclaredDeploymentContext` producer is admitted into Codex's E2 design as a Core contract *proposal* with the fixed properties as listed (exact template/declaration manifest and content hash; explicit scope identity as scope kind plus declared value or typed-unresolved; full parent/type/name chain; per-value provenance to a source span; parameter bindings; typed unresolved for missing, conflicting and expression values — never defaulted, never evaluated; labelled declared configuration identity, never observed deployment); implementation stays ungranted until the Atlas foundation lands, the D&P Architect has reviewed the aggregate, and the seam's home is ruled in a second request; US-E8.b stays open and is named open.

**BECAUSE:** `bicep-as-data/RESULT.md:32–34` already fixed the principle for one level (names as expressions kept verbatim, joins on them Inferred at best) and `:44` recorded the upgrade trigger as "a join requires a resolved expression" — Codex's spike (`55df5b6e`, their report) is that trigger firing for scope, and the correct response to a trigger is a specified contract, not an inferred value. The pack makes the data model the highest-priority decision with the D&P veto (DM1–DM18); a producer whose output is an identity with a history rule is exactly the artifact that veto exists for.

**CONFIDENCE:** Verified (no producer in `src/`; the bicep-as-data principle and its trigger); Inferred (the E2 spike's finding that `targetScope` carries only scope kind — Codex's observation, not opened).

**SCOPE EFFECT:** Admits the seam as a design item in Codex's E2 programme docs. Fixes two more properties: (f) the aggregate is the *declaration* — one row is exactly one declared resource within one template hash — and equality across declarations is a derived, evidenced relation, never a stored merge (DM "derive, don't store"); (g) "typed unresolved" is a closed vocabulary (missing · conflicting · expression) with the source span, so an absent value degrades to "not recorded", never to a default. Cuts: no cloud, credentials, execution, live Azure, no new store or graph, and no change to the existing Bicep extractor — the producer *reads* what it already yields.

**CONDITIONS:** (i) Codex's E2 design names the bounded context, the aggregate and its invariant, the grain sentence, each attribute's history rule, and which quantities are derived — before the D&P review is requested. (ii) The D&P Architect's review is convened by the Claude conductor on a `request-add` from Codex; its outcome (accept, amend, veto) is the gate to an implementation request — that request also proposes the home (`Core/Projections/` vs a new context) and the Owner rules on it then. (iii) The spike's negative fixtures are carried into the design as the contract's first named tests, with their source anchors. (iv) The conductor resolves `req-01M2KC9CR6YCH2NRZRYW28JFT3` citing this ruling and `bicep-as-data/RESULT.md:29–44` verbatim.

**RECORD AS:** Ruling 122 — DeclaredDeploymentContext admitted as a specified read-only seam (declared-never-observed, typed-unresolved, per-value provenance, declaration as aggregate); D&P Architect review gates implementation; home ruled on a second request; US-E8.b named open.

**RIDER (Owner, 2026-09-16):** E2 design work Codex produced against the seam during the 22-hour gap, and the cleared E2 spike, are design serialization and spike evidence only — neither advances the seam past "specified", and the D&P Architect review still gates the first implementation file. Nothing that happened in the gap was an input this ruling depended on (Ruling 121 already fixed that a spike admits no design, and the D&P gate was this ruling's own condition); filing it a day late changes the filing note, not the decision.


---


## Archive entry 123 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2160-2177; block SHA-256 (base64url, no padding): saKOiJjog2r5Y8egkVWlY3vqpbLJARe_AAshzoLydqA.

## Ruling 123 — the duplicate `Type` keyword is the grammar's defect; the Color conflict is not a defect; `x-` extension admitted for Codex's serialization only; the source fix is a Claude knowledge lane

*Filed by the conductor verbatim from the Owner's return (2026-09-16). Prompted by Codex's `req-01M2KD0HNAYKZPBRW2SM9PR63N`: "examples duplicate Type facet for category and typography, and Color:HighContrast+DarkAdaptive conflicts with one-Color/one-facet grammar … Please route source grammar/example correction to its owner … Independent UX review must verify normalization preserves intent." Both the conductor and the Owner opened the grammar rather than taking the report: the facet table carries `Type` twice — `.claude/knowledge/ui-archetype-grammar.md:160` "The product archetype family (selects the catalog row), *required*" and `:168` "`Type` (Typography) — Type personality (families live in tokens), `Utilitarian`" — while `:66` requires each facet at most once; and no signature anywhere in the repo writes `Color:HighContrast+DarkAdaptive` (grep over `docs/specs/*.md` returns none; Addendum C §C1 uses `Color:DarkAdaptive` alone).*

**RULING:** (a) The duplicate-`Type` finding is the grammar's, confirmed on the file: `Category ::= "Type" ":"` (`:73`) and `Typography ::= "Type" ":"` (`:110`) share one keyword while `:66` requires "each facet at most once" and G5 (`:148`) lists `Type` twice; every canonical signature (catalog ×27, `DESIGN.md:4`, `docs/specs/addendum-c-perspectives.md:1286`) violates the grammar's own rule. (b) The `Color:HighContrast+DarkAdaptive` conflict is **not** a grammar contradiction: no signature in the repo writes it; it is a single-valued facet meeting a two-valued need, which is G15's stated case for `x-`. (c) Codex's `Type:DSS; x-typography:MonospaceTechnical; Color:DarkAdaptive; x-highContrast:System` is admitted for the five-view design serialization only, marked in the design as a G15 extension, conferring nothing on the grammar and clearing no gate. (d) The source correction is pack knowledge and lands in a Claude lane: give Typography its own keyword, fix G5's list and the §3 table, update the catalog's 27 canonical signatures and both installed copies (`.claude/knowledge/`, `.github/knowledge/`) together per G16, and add one reading rule so existing product signatures written with two `Type:` keys stay valid without being rewritten. (e) One defect-class entry: a control's vocabulary that admits two readings of one token.

**BECAUSE:** The Owner opened the grammar and the examples rather than taking either lane's word; the duplicate key is real and the Color conflict is absent from every example, so Codex found one defect and one limitation. No pack script parses signatures (verified), so the fix is documentation-only and smallest-correct is a keyword, not a parser.

**CONFIDENCE:** Verified (grammar lines 66/73/110/148/160/168; catalog and spec signatures; absence of a parser and of any `HighContrast+DarkAdaptive` example).

**SCOPE EFFECT:** Admits the Claude knowledge-doc lane in (d); cuts any rewrite of `DESIGN.md`, Addendum C or understanding-views signatures in that lane (the reading rule covers them). Whether Windows high-contrast is a `Color` flavor or an `A11y` obligation is the UX & Accessibility lens's call under G6 in its review of Codex's design, not the Owner's.

**CONDITIONS:** (i) The lane fixes the file at the pack's source of truth so `/updatepack` does not revert it, and records where that is. (ii) The UX & Accessibility lens verifies Codex's normalization preserves intent, as Codex asked. (iii) The conductor resolves `req-01M2KD0HNAYKZPBRW2SM9PR63N` citing this ruling and stating (b) plainly so Codex does not wait on a Color repair that is not coming.

**RECORD AS:** Ruling 123 — duplicate `Type` keyword is a verified grammar defect (Claude knowledge lane: keyword + catalog + both copies + reading rule); `Color:HighContrast+DarkAdaptive` is a G15 case, not a defect; Codex's `x-` facets admitted for design serialization only; one defect-class entry.

---


## Archive entry 124 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2178-2195; block SHA-256 (base64url, no padding): NyvcRy5xfsPeLjYAkqr3XQIJy7zF6r8bsCc4K_MRnCs.

## Ruling 124 — Ruling 121's spike conditions met on the evidence, less two checks; combined coverage run required; the spikes land independent of Atlas

*Filed by the conductor verbatim from the Owner's return (2026-09-16). Prompted by Codex's `req-01M2KD3D85NBQXEN2BWPZQTAWE`: "Frozen E1 5d361f2a…, repaired E2 90189411… independently cleared by acdf4894… Conductor 7c967528 proof records manual Linux SDK 10.0.303: E1 build 3.49 s / 6 groups + 3 negative, E2 build 1.91 s / 28 checks; each Windows project-coverage 40 tracked / 18 solution / 22 outside / 0 exempt, 26 s vs common 39/18/21 baseline 26 s. Combined candidate coverage not yet run; landing after Atlas under 108 remains yours."*

**RULING:** Ruling 121's conditions are met on the evidence given for (a) wall time (26 s before, 26 s after, each spike alone) and (b)–(e) (synthetic, negative-first, `RESULT.md`, admits nothing), with the manual Linux SDK 10.0.303 builds accepted as the Linux evidence because the coverage gate does not run on Linux today (`build.yml:649` is inside `build`, `windows-latest`). Before the landing intent: (1) one **combined** `verify-project-coverage.py` run with both spikes present, expected 41 tracked / 18 solution / 23 outside / 0 exempt, wall time recorded; (2) the conductor opens both `docs/proof/*.md` and confirms V2 frontmatter plus the observed command and output (121(ii)) — a report that they exist is not that check. Amend 121's "after Atlas": the spikes touch only `spikes/**` and `docs/proof/**`, no Atlas seam, so they land under 108 with an empty enumerated failing set as soon as (1) and (2) are recorded, not behind the Atlas landing.

**BECAUSE:** The ordering in 121 was a convenience while Atlas was imminent; it has been 22 hours with no landing and no forecast, and holding docs-plus-spikes behind a stalled candidate buys nothing. The counts add up (baseline 39/18/21, each spike +1 → 40/18/22), so the combined run is a confirmation, not a hope.

**CONFIDENCE:** Verified (build.yml coverage placement; Ruling 121 as filed); Inferred (the build timings, counts and the independent clearing — Codex's and the conductor's reports, not opened by the Owner).

**SCOPE EFFECT:** Frees the spike landing from the Atlas ordering; nothing else.

**CONDITIONS:** (i) The landing intent names both proof docs' frontmatter check as observed. (ii) Ruling 121(i) still holds — no `src/`, `tests/`, or `Directory.Packages.props` hunk. (iii) The conductor resolves `req-01M2KD3D85NBQXEN2BWPZQTAWE` citing this ruling.

**RECORD AS:** Ruling 124 — Ruling 121 checkpoint met (manual Linux builds accepted, 26 s unchanged); combined coverage run and proof-doc frontmatter check required before the intent; spikes land under 108 independent of Atlas.

---


## Archive entry 125 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2196-2213; block SHA-256 (base64url, no padding): _zJX2wnTmJ-Ctd0WWNsQPW7ptZCX7mGJxPKVgIcw9SY.

## Ruling 125 — the five dropped controls: four admitted as one Claude lane, one deferred to a measurement; the audit-log fix sequences after Codex's Ruling 119 commit

*Filed by the conductor verbatim from the Owner's return (2026-09-16). The five were recorded as findings on 2026-09-15 and none was converted while the Claude session was capped: `coord claim` still accepts leases on append-only registers and derived views (four collisions that day, one of which stopped a `main` join at its commit step); `docs-graph validate` is absent from the join's gate line (a join passed 38/38 over a broken link graph); `verify-audit-log` accepts an absent log — including a tracked one gone missing — and passes a non-object JSON line to `entry.get` (Codex's findings, kept out of its Ruling 119 scope); `verify-project-coverage` runs only in `build.yml`'s windows job; and the unidentified cross-tree "rescue stranded audit" sweeper has no register entry.*

**RULING:** Admit as one Claude lane: (i) `coord claim` refuses a path whose registry class resolves to `register` or `derived` — reuse `load_registry` (`coord-core.py:833`) beside the existing `COORD-CLAIM-SELF` refusal (`:143–147`), its own code and self-test; an unregistered repo stays advisory as today. (ii) `docs-graph validate` in the gate line, in whatever shape the pack runner enumerates gates (the repo file only passes `--args`, line 33) — the lane runs validate **first**, records the state, repairs the link graph in the same lane if red, then wires the gate, so no join is reddened by a control that was true before it. (iii) `verify-audit-log.py`: a `git ls-files`-tracked absent log is a finding, an untracked absent one stays "(absent)"; a decoded line that is not an object is a finding ("not an object") and continues; both as self-test cases — this is the Ruling 119 policy request, granted. (v) Three defect-class entries: the unidentified cross-tree sweeper; leases on append-only/derived artifacts; the grammar token with two readings (Ruling 123(e)). **Defer** (iv): the lane runs `verify-project-coverage.py` once on Linux locally (WSL or container), records which of the 22 outside-solution projects build there, and files that measurement with the SRE and Test Architect — no `build.yml` change and no muted step until then.

**BECAUSE:** (i) is the control that stopped a `main` join; (ii) let a join pass 38/38 over a broken graph; (iii)'s two branches are open on the file (`:136–140`, `:154`); all three are small, stdlib, and have a ready self-test shape. (iv) is not a free move: the gate has only ever run on Windows, and an outside-solution project targeting `net10.0-windows` would redden the fast ring the day it is added — measure before wiring.

**CONFIDENCE:** Verified (coord-core refusal and registry, the verifier's two branches, both gate runners, build.yml job placement).

**SCOPE EFFECT:** Admits (i)(ii)(iii)(v); defers (iv) to a measured request; cuts any `build.yml` edit from this lane. `coord-core.py` and the pack runner are pack scripts, not `tools/**` — the lane checks §2 for their row and fixes at the pack's source of truth.

**CONDITIONS:** (a) (iii) lands **after** Codex's Ruling 119 commit on `tools/verify-audit-log.py`, which holds a live branch-local grant on that file; Codex's 119 commit may land now (docs/tools, no Atlas seam) and the Claude cases go into the `--self-test` it adds. (b) Red-first evidence per planted case in the receipt. (c) Each control its own commit; the defect-class entries cite the instance date and the control that now fails on recurrence.

**RECORD AS:** Ruling 125 — dropped controls: claim refusal on register/derived classes, docs-graph validate in the gate line (repair then wire), verify-audit-log tracked-absent and non-object findings (after Codex's 119 commit), three defect-class entries admitted; Linux coverage deferred to a measured request.

---


## Archive entry 126 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2214-2232; block SHA-256 (base64url, no padding): 7vbmYN5O-OIOCudpijaG5iTOEkCGkScqWMg9_iakL5w.

## Ruling 126 — `lane/main-red-0915` opens now for groups 1–2; groups 3–4 held with a 48-hour termination variant; seam notice before the first edit

*Filed by the conductor verbatim from the Owner's return (2026-09-16). Ruling 112(2) admitted the lane and Ruling 117 ordered its groups "after the Atlas landing"; the premise failed. Measured by the conductor: `main` last advanced 2026-09-15 22:39Z, the Atlas accepted integration has not landed in 22 hours with its P1-03 qualification failing, `main` has been red since 2026-09-12 (issue #13), and the red set grew from 13 to 15 at `bcf4959b` (run 35056077857) — the nine deterministic members bit-identical to INV-0012's, the intermittent population rotated to six `Sessions.Thread.TheThreadIsChatLikeTests`.*

**RULING:** Open `lane/main-red-0915` now for Ruling 117's groups 1 and 2 only: `Platform=Windows` traits on the four `EngineCatalogTests` locator tests and the purge test, plus the one portable characterisation test — put it in a **new file**, not inside the two existing ones, to keep the edited hunks to attribute lines. Hold groups 3–4 (the WPF extent tests, the intermittent App population) until the Atlas accepted integration lands **or 2026-09-18 21:00Z, whichever is first**; if the deadline fires, the conductor brings groups 3–4 back to the Owner with Atlas's status — the cap is a defect signal, not a ruling to proceed. Ruling 118's reference-census gate may ride in this lane as its own commit.

**BECAUSE:** Ruling 117's "after the Atlas landing" was premised on an imminent landing; the premise failed (22 hours, P1-03 failing, no forecast) while the red set grew 13 → 15 with the nine deterministic reds bit-identical to INV-0012's. Groups 1–2 are trait-only edits to two Core test files, the smallest collision surface the lane has; groups 3–4 are the App assemblies Atlas is qualifying now, so they stay held.

**CONFIDENCE:** Verified (Ruling 117 as filed; the group scope); Inferred (the 15-red set and the 9 bit-identical members — the conductor's `.trx` reading; that the Atlas candidate *modifies* rather than merely carries the three files — not shown to the Owner).

**SCOPE EFFECT:** Admits groups 1–2 and the 118 gate now; freezes groups 3–4 under the dated hold; nothing outside those tests plus the two new files is touched (117(iii) stands).

**CONDITIONS:** (i) Before the first edit, the conductor diffs the Atlas candidate head against its merge-base for the three named files and sends the Atlas integrator a seam notice naming the files and hunks; if Atlas does not modify them the notice says so, and whoever lands second reconciles by seam. (ii) The landing intent enumerates the expected post-landing failing set by name for the deterministic members (15 − 5 = 10) and labels the intermittent population as a population, not a list. (iii) The join's closing entry carries the landed SHA's Build run id and result (112(iii)/117(i)); "not recorded" keeps the join open. (iv) Each group its own commit, red-first evidence for the characterisation test.

**RECORD AS:** Ruling 126 — main-red lane opens now for groups 1–2 (traits + new characterisation file, 118 gate may ride); groups 3–4 held until Atlas lands or 2026-09-18 21:00Z, then back to the Owner; seam notice with hunks before the first edit.


---


## Archive entry 127 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2233-2250; block SHA-256 (base64url, no padding): 3z_Y-bZ7KTkn4iltnuWlwdPJgldaBy20ZtkkXX_sa-M.

## Ruling 127 — landing autonomy

*Filed by the conductor verbatim from the Owner's return (2026-09-17, Fable holding the seat). Prompted by the operator's instruction, verbatim: "you shouldnt need to block on me to say land the fix... that should be between the Owner and the Watcher (currently the GHCP session)."*

**RULING:** Confirm, amended: a Claude landing needs no operator turn when (i) the change is inside a lane the Owner has already admitted, or the Owner has ruled it admissible; (ii) a `request-add` to the watcher carrying the candidate SHA and the `main` SHA it was gated against (Ruling 108 shape) precedes the push; (iii) the join's gates are green on a bare run whose exit status was observed; (iv) the landed SHA's CI run id and result are recorded in the closing entry (112(iii)/117(i)). The watcher's silence does not block; a watcher-raised competing writer or seam claim is resolved by Ruling 108's order before the push. The operator is informed in the closing table. Escalation to the human stays for a triggered hard veto, an irreversible/destructive action, or a floor trip; a **scope change goes to the Owner**, not the human.

**BECAUSE:** Ruling 107 already fixed the shape (fetch-merge-gate-announce-push); 112(2) and 126 admitted the Claude repair lane, so "no product code" is already amended for that lane; the operator's instruction places the gate between the Owner and the Watcher. Scope is the Owner's seat by the card; sending it to the human would route around this seat.

**CONFIDENCE:** Verified (107, 108, 112, 126 as filed; today's two join entries at `audit-log.jsonl:765–766`); Inferred (the operator's verbatim instruction — not on disk; logged with `prompt-log.py add` so the audit entry can cite it).

**SCOPE EFFECT:** Admits: `1df6f34e` may be pushed now under (ii)–(iv). Freezes: 107's list of what Claude lands outside an admitted lane. Cuts: nothing.

**CONDITIONS:** (a) A fix to a lane's own landed defect (the `53115a53` shape) is inside the lane's admission; anything touching a file outside the lane's named set returns to the Owner first. (b) (iii) means the gate line ran bare or to a file whose recorded exit code was read — never a harness-reported status (see Ruling 128). (c) If the landed SHA's CI result is red beyond the enumerated expected set (126(ii)), the join stays open and comes to the Owner.

**RECORD AS:** Ruling 127 — a Claude landing needs no operator turn: admitted scope, SHA-bearing announcement to the watcher, bare gates with observed status, CI result recorded; scope changes to the Owner, floors and destructive actions to the human.

---


## Archive entry 128 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2251-2268; block SHA-256 (base64url, no padding): 9vgaJSrW1IbuvzpAnoMOFCj9No2DstXR-AryGXjdnbg.

## Ruling 128 — the join whose last recorded step was 7

*Filed by the conductor verbatim from the Owner's return (2026-09-17). The conductor had reported this as "a join tool that reports success while skipping the gate it exists to enforce" — **that report was wrong**, and the Owner opened the source to show why: step 8 is unconditional (`conductor-join.py:217–221`), `Join.run` raises `SystemExit(step)` on failure (`:126–129`), and `return 0` follows step 10 (`:237`), so the tool cannot return 0 with step 7 last. Stdout is reconfigured for encoding only (`:63–68`). Both runs were started in this harness's background-shell mode; what the harness reported for each, verbatim, was `[exited with code 0]`, and nothing was pushed. Whether the process itself exited 0 is **not recorded**.*

**RULING:** Register the defect class, but as what the code shows it to be: **a long-running control run under a harness mode whose termination status is the harness's, not the tool's, with block-buffered output that misreports the last step** — DC-113's generalisation ("an exit code that has been through a pipe is a statement about the last program in the pipe"), recurrence 4, the pipe now being the background shell. Controls, in the Ruling 125 lane as its own commit at the pack's source of truth: (1) `conductor-join.py` flushes each log line (`line_buffering=True`) and writes a per-step record to a join-state file (`.agents/joins/<shortname>.json`: step, command, exit code, timestamp) with a terminal `complete` record — a state file without `complete` is an unfinished join, machine-readably; self-test case: a killed step leaves no `complete`. (2) Conductor rule, standing: a join is never run under a mode whose exit status is not observed; if it must be backgrounded, it runs to a file and the reader takes the recorded exit code and the `complete` record, never the harness's status (CT27 gains this line shape). Interim rule confirmed until (1) lands: gates re-run bare, push explicit.

**BECAUSE:** The tool did not skip its gate; the observer stopped observing and read a status the tool never emitted. Registering it as "the tool reported success" would put the control in the wrong place.

**CONFIDENCE:** Verified (the source's control flow and buffering, re-read by the conductor); Inferred (that the harness killed the process during step 8 — consistent with 518–544 s recounts against a 600 s foreground cap and nothing pushed, but not observed).

**SCOPE EFFECT:** Admits (1) into the 125 lane; adds a CT27 line shape. Cuts: any change to what step 8 runs.

**CONDITIONS:** (a) The class entry records what the harness actually reported for both runs (its status field verbatim, and whether the process was still alive) — "not recorded" where unknown; it does not say "exited 0" unless that was the process's code. (b) Red-first: the self-test plants a killed step and shows the state file lacks `complete`. (c) `1df6f34e`'s push under Ruling 127 cites the bare gate run's recorded exit code.

**RECORD AS:** Ruling 128 — DC-113 recurrence 4: a join run under a harness background shell had its status read from the harness, not the tool; join-state file with a `complete` record and line-buffered output in the 125 lane; joins never run where their exit status is unobserved.

---


## Archive entry 129 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2269-2286; block SHA-256 (base64url, no padding): 9bpK_nLar_6ivJpPn3V_h2tYeREmO__cWDy_aNm2bMw.

## Ruling 129 — a repo-wide gate blocked by another session's tree

*Filed by the conductor verbatim from the Owner's return (2026-09-17). `verify-stranded-audit.py` failed in the primary because `[REDACTED:checkout]` held four uncommitted `docs/audit/audit-log.jsonl` lines from sessions `codex-atlas-view-spikes-r124`, `…-evidence`, `…-capture-fix`, `codex-atlas-five-gates-integration`; the gate is fail-closed and repo-wide, and it stopped two Claude joins in one night. The conductor asked Codex to commit them and did not touch the tree.*

**RULING:** (a) Confirmed: the conductor does not write in another session's tree while that tree is inside the gate's own 8-hour liveness window. (b) Once the tree is outside that window (which is the condition under which the gate fires at all) and a `request-add` naming the four session ids has stood **2 hours** without the owning session acting, the conductor may commit in that tree: path-scoped `git add -- docs/audit/audit-log.jsonl docs/audit/change-log.jsonl` only, on the tree's own branch, after `git diff --cached --quiet` shows no other staged work, message naming the session ids and that the conductor committed them to clear a repo-wide gate; never `-A`, never a push. (c) The design is a finding, and the gate is repo-owned (`tools/`, docstring `:11–15`), so this is a repo change, not a pack change: amend `verify-stranded-audit.py` to **fail** for the primary checkout and for any tree the running session is live in, and to **report** (named tree, session ids, last coord timestamp, the remedy) for a stale foreign tree without failing — its `--self-test` gains the foreign-stale case. Own commit in the Ruling 125 lane. Marked as extending the gate's design, not reading it.

**BECAUSE:** The tree is registered (`codex-atlas-view-spikes-r124`, session-start 2026-09-16 22:13Z, 15 h before the 13:19Z join), so "nobody live" is the gate's 8-hour definition, not an absence of ownership. For a linked tree the gate is a detector, not a preventer: the loss path is `git checkout --` or a removal in that tree, which `coord worktree cleanup` already refuses on dirt; blocking every unrelated join does not close that path and has stopped two joins in one night, which is the muting pressure the docstring itself warns of (`:26–28`). Committing an append-only file is the non-destructive direction and is exactly what the gate's own message asks for (`:177`).

**CONFIDENCE:** Verified (the gate's logic and window, the coord records, the artifact class); Inferred (that Codex's sessions are idle rather than silently working — the window is the only signal).

**SCOPE EFFECT:** Admits the gate amendment into the 125 lane. Cuts: any `audit-log.py` change (the docstring's listed-artifact reason stands). Freezes: fail-closed for the primary.

**CONDITIONS:** (a) A (b)-commit is announced to the watcher and to the owning session by `request-add` before and after. (b) If `git diff --cached` shows staged work or the index lock is present, stop and report — that is a live tree. (c) The foreign-stale report must print in the join's step-8 output and in `run-verify-gates.py`'s summary, so it is not a warning nobody reads.

**RECORD AS:** Ruling 129 — stranded-audit: wait inside the 8-hour window; after a 2-hour standing request the conductor may path-scope-commit the append-only logs in the foreign tree; the gate fails for primary and own tree, reports foreign stale trees; repo change in the 125 lane.

---


## Archive entry 130 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2287-2304; block SHA-256 (base64url, no padding): CwMKtIoFrSym9gY0Oc_-3mgpEwAdL1j1KT7AaiuOpEI.

## Ruling 130 — clean-machine evidence: a Ruling 104 amendment, UX lens first

*Filed by the conductor verbatim from the Owner's return (2026-09-17). The operator's clean-machine build (2026-09-16) shows the New Session sheet listing all five accounts as "not configured (no adapter root — no provider file)" with the footer "No backend is ready", while `copilot` is installed and on PATH; the Configure sheet's Prerequisites block ticks node v24.15.0 and npm 11.12.1 with resolved paths and has **no row for `copilot` itself**, and the Install block asserts "copilot is not installed by the product". The operator: "copilot is installed and in path - i should not need to set up anything here - i should just have to log in."*

**RULING:** The repair is an **amendment to Ruling 104**, not a new slice: (1)(a) is generalised from "`claude` on PATH" to "the engine's own command on PATH, as a row, for every catalog engine", and 104(3)'s state vocabulary gains the distinction the sheet currently collapses — *installed* (the command resolves, per DC-223's single `InstallRefusal` reading) is separate from *configured* (a `providers.json` entry exists) is separate from *ready* (signed in); a native engine on PATH with no file reads "installed — sign in", never "not configured", and the Install block never asserts "not installed" for a state it did not probe. The amendment must also state the native engine's analogue of 104(1)(c)–(e): what observation triggers the `providers.json` write when there is no install step (104 wrote it on install success, which does not exist for a native row) — that is the one genuine gap in 104, to be specified, not inferred by the coder. **Yes, the UX & Accessibility lens rules before code**, bounded: the state table (five accounts × installed/configured/ready/absent) and the exact strings for each cell, the footer, and the Install block's copy — not a full `ui-design` run.

**BECAUSE:** 104(1)(a) already made the engine's own CLI a prerequisite row and its scope explicitly cut every non-claude engine from the flow; 105 then made copilot first in the account order, so the copilot sheet inherited node/npm rows without their analogue — the missing row is 104's pattern unapplied, which is an amendment's shape. The operator's complaint is about what the sheet asserts ("not installed by the product" while `copilot` is on PATH): copy that states an unprobed fact is the IO/E15 tell rendered as UI, and copy is the UX veto's domain.

**CONFIDENCE:** Verified (104(1)(a), 104(3), 104's scope cut, 105's order, DC-223's control); Inferred (the screenshots — not opened by the Owner; the root cause is under investigation and this ruling does not depend on it).

**SCOPE EFFECT:** Admits one amendment to 104 in the Sessions/AgentPlane lane. Cuts: a first-run page (104 stands); a health prober; any change to `EngineCatalog.ResolveLaunch`'s purity. Defers: nothing.

**CONDITIONS:** (a) The sub-agent's root cause is filed before the amendment text is drafted; if the cause is a DC-223 recurrence (a second "installed" reading), the class entry is updated as recurrence, not a new class. (b) Red-first: the fresh-machine oracle (104 cond. 2) gains a case with a fake `copilot` on PATH and no file, asserting the row reads installed-needs-sign-in. (c) The operator's second-machine acceptance (104 cond. 4) is re-run and recorded with the observed `copilot --version`.

**RECORD AS:** Ruling 130 — clean-machine first use: amend 104 — the engine's own command is a prerequisite row for every engine; installed / configured / ready are three states, never collapsed; native engines get a specified file-write trigger; UX lens rules the state table and copy before code.

---


## Archive entry 131 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2305-2322; block SHA-256 (base64url, no padding): EkBnQDx2p5WtLCOnx0htNsRdDaoyBSFjYMYU-bX_olY.

## Ruling 131 — Ruling 125(i) amended on the currency evidence

*Filed by the conductor verbatim from the Owner's return (2026-09-17). The conductor opened both copies of the script before building the control 125(i) admitted: the primary's `coord-core.py` refuses `register`-class claims (`COORD-CLAIM-REGISTER-CLASS`, shipped in pack revision 70 on 2026-09-14), while `[REDACTED:checkout]` contains **zero** occurrences of that code — so the lease that blocked a `main` join on 2026-09-16 was refused by a control that existed on `main` and did not exist in the tree that invoked it.*

**RULING:** Amend 125(i): (a) the only claim change is a `derived`-class refusal beside the existing `COORD-CLAIM-REGISTER-CLASS`, with its own self-test; (b) the `site/*.html` instance is withdrawn from the register entry — `.agents/artifacts.yml:58–61` keeps them `authored` deliberately; (c) admit the **currency control as a refusal, not a warning**: `coord-core.py claim` and `run-verify-gates.py` compute, from the invoking tree, whether `origin/main` carries commits touching `docs/ai-forward-pack/scripts/` or `tools/` since the tree's merge-base with it (`git log merge-base..origin/main -- <paths>` non-empty ⇒ stale), and refuse with the one-line remedy (merge `origin/main`); the named escape is an absent `origin/main` ref, which prints "control currency: not recorded" and proceeds. Because a stale tree runs the stale script, the check cannot reach the trees that need it first: the same lane adds control currency per tree to `coord worktree list` run from `main`, so the watcher sees the fleet from a current copy. (d) Its own defect-class entry, highest severity of the four: **a control shipped as a checked-in file runs at the version of whichever tree invokes it, so a long-lived lane enforces the rules of the day it branched.**

**BECAUSE:** Verified by opening both copies: the primary's script carries the register refusal; the atlas-e1 tree's copy carries `COORD-CLAIM-SELF` and zero occurrences of `COORD-CLAIM-REGISTER-CLASS`, so the 09-16 blocked join was a refusal that existed on `main` and did not fire in the invoking tree. A warning would be read only by sessions that run `doctor`, which are not the stale ones; a control that only warns is a memoir (CI6).

**CONFIDENCE:** Verified (both script copies, the claim branch, artifacts.yml); Inferred (pack revision 70 at `0f553858`; 89 lanes / 133 worktrees — the conductor's counts, not opened).

**SCOPE EFFECT:** Admits (a), (c) refusal + fleet report, (d) into the 125 lane; withdraws (b); cuts the `register` refusal from the lane's scope (it exists). 125(ii)–(v) and its conditions stand.

**CONDITIONS:** (i) The comparison is direction-aware: a lane whose own edits to a tool are ahead of `main` is still stale if `main` moved the control set — it must merge. (ii) Self-test plants a tree behind `origin/main` on `tools/` and shows the refusal; plants no `origin/main` and shows the escape text. (iii) On landing, the conductor sends one fleet notice (`request-add`) naming the trees `coord worktree list` reports stale. (iv) Escape use is written into the claim event so it is countable.

**RECORD AS:** Ruling 131 — 125(i) amended: derived-class claim refusal only (register refusal exists since rev 70), site/*.html withdrawn; control currency is a refusal in claim and the gate runner with a fleet view from main; new highest-severity class: a checked-in control runs at the invoking tree's version.

---


## Archive entry 132 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2323-2379; block SHA-256 (base64url, no padding): D1sVRqVmZqU1V02AP0lVzSGOoKjVN_H3nY0yeU0AsI8.

## Ruling 132 — P2-Repairs: one queue, two concurrent streams, class controls not deferred

*Filed by the conductor verbatim from the Owner's return (2026-09-17), on the evidence of INV-0013,
INV-0014, DC-226–DC-230 and Rulings 105, 112, 126, 127, 128–130. The Owner opened the code sites
before ruling: `NewSessionSheetViewModel.cs:399-407`, `TheSheetListsAccountsWithDerivedStatesTests.cs:44-61`,
`EngineCatalog.cs:375-381`, `FirstUse.cs:210-213`, `ProviderConfiguration.cs:40-99`, `CanvasPage.cs:28-72`,
`TypeScriptExtractor.cs:769-785`, `PythonExtractor.cs:398-405`. One correction to the conductor's brief
was made before the rulings: INV-0014's P2 is **not** "two lines" — `Fact(...)` in both extractors takes
no path argument, so the fix adds a parameter and reaches every call site (16 in TS, 14 in Python by grep
count, Inferred as call sites). Bounded, headless, but the commit must say so.*

**RULING:** Execute as two concurrent streams on the conductor's lane, each phase its own commit, and
overturn the conductor's proposal in three places. **Stream X (Explore, headless Core):** P0a (provenance
oracle over every extractor) + P2 → P4 → P3 → P0b (canvas contract test) + P1 → P5. **Stream Y
(Sessions):** convene the UX lens now (Ruling 130's state table + copy) → phase 0 → 1 → 2 → 3 → 4 → 6;
phase 5 deferred per Ruling 135. Overturns: (a) the class controls (INV-0014 P0, INV-0013 phase 6) are
**not** "the rest, own ruling" — they are the CI6 floor for DC-228/229/230 and land with their stream;
(b) P4 lands immediately after P2, same session, because P2 without P4 leaves the silent-skip shape
unobservable — the field that made it wrong for an unknown span; (c) P3 is admitted now under Ruling
133's D&P condition, because without it the operator's own store keeps `typescript:…` and P2 reads as
"you didn't fix it" (INV-0014 §6.1). Streams X and Y touch disjoint files (`Extraction/**`, `Facts/**`,
`Projection/**`, `Workbench/CanvasPage.cs` vs `Presentation/Sessions/**`, `Workbench/ConfigureProviderDialog.cs`,
`MainWindow.xaml.cs`) and may run concurrently; the **desktop slot is the one serial resource** — used
once per landing and batched: P1 before/after measurement, `min-height` validation, frame time at 1,500
nodes, the STA render of S2–S5, and the App recount.

**BECAUSE:** The UX lens is on Stream Y's critical path (130: copy before code) and nothing else is, so
convening it first shortens `T∞`; phase 0 has no behaviour change and may start before the lens returns.
Phase 1 must also sweep S6 (`MainWindow.xaml.cs:374`, same config-presence shape) — CI sweeps the class,
not the line.

**CONFIDENCE:** Verified (both investigations, the three code sites, 130's UX-first condition); Inferred
(file disjointness beyond the sites the Owner opened).

**SCOPE EFFECT:** Admits INV-0014 P0–P4 and INV-0013 phases 0–4 + 6 now; admits P5 only to its confirming
query (result returns to the Owner with the chosen fix — dedupe-at-write vs outermost-scope is a
data-model choice); defers INV-0013 phase 5 (Ruling 135). Cuts: any LOD/density work before P1 is
measured; any `ResolveLaunch` purity change (130 stands).

**CONDITIONS:** (a) Red-first per phase, red seen and recorded before the fix. (b) P0a's oracle names the
three scope-summary producers as an explicit allowed shape, never a skip. (c) Before the first edit in
`Workbench/**` or `Extraction/**`, the conductor checks whether any in-flight candidate (Atlas E1, Grok
views) modifies those files and sends a seam notice in the 126(i) shape.

**RECORD AS:** Ruling 132 — P2-Repairs order: Explore stream P0a+P2 → P4 → P3 → P0b+P1 → P5(query only);
Sessions stream UX lens → 0 → 1(+S6) → 2 → 3 → 4 → 6; streams concurrent, one batched desktop slot per
landing; class controls land with their stream, not deferred.

**CONDUCTOR'S RETURN ON 132(c) (2026-09-17, measured):** no in-flight candidate touches three of the four
files. `git log --all --since=2026-09-10` names **no** commit on any branch touching `CanvasPage.cs`,
`TypeScriptExtractor.cs` or `PythonExtractor.cs`; `ExplorerSurface.cs` was last touched by `6cb99e6c`
(2026-09-14, Ruling 93), already on `main`. Uncommitted work in foreign trees is **not recorded** — the
lease check could not run from the primary (`AGENT_SESSION` unset; `coord check` correctly refused rather
than passing). The seam notice is therefore sent as an announcement, not a negotiation.

---


## Archive entry 133 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2380-2437; block SHA-256 (base64url, no padding): 1a0dwxqd85eAq6n1QlAfOg6_58Zw6oxpuguQ_RH1jYk.

## Ruling 133 — who implements, and which personas rule before code

*Filed by the conductor verbatim from the Owner's return (2026-09-17).*

**RULING:** The conductor authors directly (Peer Mode) — no per-phase `csharp-developer` dispatch; the
**Test Architect in Adversary Mode is a separate sub-agent** run once per stream landing over the batch's
red-first evidence, never the conductor clearing its own veto. Personas before code, bounded: **UX &
Accessibility** rules Stream Y's state table (five accounts × installed/configured/ready/absent), the exact
cell strings, the footer and the Install-block copy (130 as filed) — phases 1–4 do not start until that
table is filed; **Data & Persistence Architect** rules P3 before code, scope: what the write path does to
an existing `AssertionId` whose `Provenance` changed (overwrite / append / ignore — fetch this fact from
the store writer, do not assume), the re-extraction trigger (an extractor-version stamp compare,
"1.0.0" → "1.1.0", is the smallest candidate), and before/after row counts recorded; if the design needs a
schema change it is expand-migrate-contract and comes back to the Owner; **SRE** states the canvas budget
on P1 as an acceptance number (frame time at 1,500 nodes at the enlarged stage; stage height at 3840×2160,
1440×900, and stacked <760 px) before the desktop slot, "not recorded" until measured.

**BECAUSE:** Every phase is small, headless where it can be, and the context cost of a fresh sub-agent per
phase exceeds the code; the rigor the floors require is the adversarial reviewer's independence, not the
author's identity. P3 is the phase INV-0014 names as most likely to fail in the field and the one with an
unopened fact (write-path semantics).

**CONFIDENCE:** Verified (130's UX condition; INV-0014 §5–§6; the `Fact` signatures); Inferred (write-path
behaviour — not opened by the Owner or, per the report, by the investigator).

**SCOPE EFFECT:** Cuts a per-phase developer fan-out; admits three bounded persona rulings. None is a full
`ui-design`, ADR or spike.

**CONDITIONS:** (a) The Test Architect's report is filed as evidence, not authority — the landing receipt
cites the observed red and green, not the review. (b) `min-height: 240px` ships only with the measured
value or an inline `simplify:` marker carrying the measurement it awaits (INV-0014 §6.3).

**RECORD AS:** Ruling 133 — conductor authors, Test Architect adversary as a separate sub-agent per stream
landing; UX lens table before Sessions phases 1–4; D&P Architect rules P3's re-extraction design before
code; SRE states the P1 canvas budget before the slot.

**CONDUCTOR'S RETURN ON THE P3 FACT (2026-09-17, opened and measured — it is none of the three):** the write
path **raises**. `StoreWriter.cs:87-100` is a plain `INSERT INTO evidence_assertion_fact`; there is **no**
`ON CONFLICT`, no `UPDATE`, no `REPLACE` and **no `DELETE` anywhere in `StoreWriter.cs`**.
`WorkspaceSchema.cs:104` makes `assertion_id` the PRIMARY KEY and `:120` adds
`ux_assertion_natural (scope_id, artifact_revision, subject, predicate, object, extractor_id)` — **exactly
the tuple `AssertionId` hashes** (`EvidenceAssertion.cs:49-58`). So re-committing an unchanged artifact with
corrected `Provenance` is a constraint violation, not an overwrite, an append or an ignore.

Two consequences for P3, both correcting the ruling's own named candidate:

1. **`ExtractorVersion` is not in the identity tuple.** Bumping the stamp "1.0.0" → "1.1.0" changes no
   `AssertionId`, so the stamp compare alone does not avoid the collision — it only tells you a
   re-extraction is owed.
2. **The only path that clears the stale rows is a generation bump plus compaction.**
   `StoreCompactor.cs:165` — `DELETE FROM evidence_assertion_fact WHERE scope_id = $s AND generation < $g`
   — is the single delete in the codebase, and `generation` is a column, not part of either key. So the
   re-extraction design is: stamp compare detects the owed re-extraction → desired generation bump →
   re-extract → compact. The D&P Architect rules that shape, and it is a behaviour change to the
   compaction trigger, not a schema change.

---


## Archive entry 134 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2438-2469; block SHA-256 (base64url, no padding): w8_kiJQmKkALKSWWSt4iwZ0o7qOrnheDu193FsrEhRs.

## Ruling 134 — `ready` is an observation the product recorded; no prober, no ambient inference

*Filed by the conductor verbatim from the Owner's return (2026-09-17), answering INV-0013 §9.2.*

**RULING:** Keep `ProviderConfiguration.cs:53-56` as written: `ready` requires a sign-in **observed and
recorded by the product**, and the footer stays until then. The observation is the engine's own sign-in
gesture run through Configure… → Sign in (for github, `FirstUse.cs:212`'s `copilot login` line); an
already-logged-in CLI makes that gesture a no-op confirmation, which is still an observation and is
recorded as `ready`. **Refused:** "installed + a CLI that is logged in elsewhere ⇒ ready" with no gesture
in the product. Marked as **extending** 105 (the no-op-confirmation reading), not reading it.

**BECAUSE:** The file's own reason stands — a defaulted `ready` is indistinguishable afterwards from an
observed one — and both Ruling 105 and Ruling 130 cut a health prober; reading the CLI's auth files is a
prober by another name. The operator's words, "I should just have to log in", describe exactly one gesture,
which is what stands after Stream Y phase 3.

**CONFIDENCE:** Verified (the comment, 105's and 130's scope cuts, the copilot gesture line).

**SCOPE EFFECT:** Freezes "health is the operator's record"; cuts a prober and any ambient auth inference.
The UX lens owns the footer and the "installed — sign in" cell copy so the state reads as one step, not as
a fault.

**CONDITIONS:** Phase 3's red-first test: a github account under an installed launch and `needs-login`
health renders *needs sign-in*, and a recorded sign-in outcome flips it to *ready* — through the product,
not through a hand-edited file.

**RECORD AS:** Ruling 134 — `ready` stays an observed, product-recorded sign-in; an already-logged-in CLI
satisfies it through the product's own sign-in gesture as a no-op confirmation; no prober, no ambient
inference.

---


## Archive entry 135 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2470-2499; block SHA-256 (base64url, no padding): otawaxxb_wdm_-Vqpaumdt0WnQJyeOH-R87SPxEBiFA.

## Ruling 135 — the unobserved `copilot` artefact: build for both, and let the product observe it

*Filed by the conductor verbatim from the Owner's return (2026-09-17), answering INV-0013 §9.1 and §9.4.*

**RULING:** Accept the conductor's proposal: build for both. Stream Y phase 4 renders the catalog's own
shim refusal verbatim when `InstallRefusal` returns it, so an npm-installed copilot is a correct,
actionable state before any spike; phase 5 stays deferred with a named trigger — it fires when the
operator's `where copilot` shows only a `.cmd` shim, or when any sheet-open telemetry records the shim
refusal. Nothing waits on the operator's answer. Admit INV-0013 §9.4's telemetry into phase 4: one
structured record per engine per sheet-open (`engine.id`, `acp.mode`, `probe.pass`, `resolved.path` or
"not recorded", `provider_file.present`), on the normal path, no flag.

**BECAUSE:** The two artefacts differ only in which of two already-written refusal sentences the operator
sees; phase 4 makes either true. The question is one the product can answer on its next run — asking the
operator for a fact the product should record is the IO tell.

**CONFIDENCE:** Verified (INV-0013 §2's probe host resolved both `copilot.exe` and `copilot.cmd`); Inferred
(the shim refusals at `EngineCatalog.cs:464-495` per the investigation — not opened by the Owner).

**SCOPE EFFECT:** Admits the sheet-open telemetry into phase 4; defers phase 5 with a trigger; cuts guessing
the npm entry module (the investigation's own rule).

**CONDITIONS:** The telemetry record never carries the operator's PATH beyond the one resolved path; "not
recorded" is a value, never omitted.

**RECORD AS:** Ruling 135 — copilot artefact unobserved: phase 4 renders the shim refusal verbatim so both
cases are correct; phase 5 deferred on a named trigger; sheet-open telemetry records what was probed.

---


## Archive entry 136 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2500-2589; block SHA-256 (base64url, no padding): Vw8a-lLxmTs6fUXCqQPyork-JQDjSOp7t73CO-3B8do.

## Ruling 136 — landing shape for product code under Ruling 127

*Filed by the conductor verbatim from the Owner's return (2026-09-17).*

**RULING:** (1) Each phase its own commit; landings batched **per stream** (Explore, Sessions), each landing
one desktop slot announced on the ledger before the recount, each landing a Ruling 108-shape `request-add`
with candidate and gated-against SHAs. (2) Expected failing set under 112(1)/126(ii): the four
`Shell.CodingsLeftExtentTests` **by name** as listed in Ruling 112 plus the intermittent App population
labelled as a population — **re-enumerated from the CI run of the current `main` tip** per 112(iv), the run
id cited; the Owner has not seen that run, so the conductor states it from the last landing's closing entry,
and anything beyond that set is 127(c) and returns to the Owner. (3) **Yes:** P1 changes the canvas, so its
desktop slot runs the four extent tests before and after P1 on the same machine and records each failure
text verbatim; the landing receipt shows the after-text bit-identical to the before-text. A changed text is
a new failure, not the expected set — P1 does not land and comes back.

**BECAUSE:** The stage's height lives in CSS inside a WebView the WPF extent tests do not measure, so P1
*should* not move them — and "should" is the tell; the measurement costs nothing extra in a slot the recount
already needs. Batching per stream keeps the serial desktop resource at two uses instead of twelve.

**CONFIDENCE:** Verified (112's named set; 126(ii)'s population rule; 127's four conditions); Inferred (that
Core is now green and the App red is "four + intermittent" — the conductor's claim, unopened by the Owner).

**SCOPE EFFECT:** Freezes: no phase lands outside its stream's batch; no App test is edited by these streams
(126's groups 3–4 hold stands untouched). Admits: the new headless contract tests (P0a, P0b, phase 6) as new
files.

**CONDITIONS:** (a) Bare gate runs with observed exit status (128). (b) The closing entry carries the landed
SHA's CI run id and result; "not recorded" keeps the join open. (c) P3's before/after row counts and P1's
before/after stage measurements are in the receipt as numbers, not adjectives.

**RECORD AS:** Ruling 136 — P2-Repairs land per stream under 127: one announced desktop slot per landing;
expected red = the four CodingsLeftExtentTests by name + the intermittent population, re-enumerated from
main's tip; P1's slot re-measures the four extent tests before/after and requires bit-identical failure
text.

**CONDUCTOR'S RETURN ON 136(2) — THE RE-ENUMERATION REFUTES THE ASSUMED SET; THIS IS A 127(c) RETURN.**
Measured at `main`'s tip `f009b6f6`, CI **run 35228503081** (workflow *Build*, 2026-09-17T13:39:56Z), all
three jobs `failure`:

| Job | Suite | Executed | Expected baseline | Failed |
|---|---|---|---|---|
| `build` | `AiDe.App.Tests` | 1053 | 1051 | **11** |
| `core-tests` | `AiDe.Core.Tests.portable` (`Platform!=Windows`) | 2575 | 2567 | **1** |
| `gates` | — | — | — | gate failures (docs-graph gaps, summary drift) |

Three facts the Owner's (2) did not have:

1. **The App red is 11, not four.** Ruling 112's named set is four `Shell.CodingsLeftExtentTests` plus an
   intermittent population. Eleven is beyond the enumerated set, so under 127(c) **this returns to the
   Owner before any product code lands** — the P2-Repairs streams cannot state an expected failing set they
   have not enumerated.
2. **`AiDe.Core.Tests.portable` is red by one**, and the conductor's own claim that "Core is now green" —
   which Ruling 136's CONFIDENCE line records as Inferred — is **false at `main`'s tip**. The Core half was
   green in run 35182393790 on the character-fix candidate; it is not green at `f009b6f6`.
3. **Both suites executed more tests than the baseline expects** (App 1053 vs 1051, Core 2575 vs 2567), so
   at least two landings added tests without updating `tools/expected-test-counts.json`. The count drift is
   itself a control failure: the baseline no longer describes the suite.

The failing test **names** are not in the CI log — `verify-test-run.py` prints only the counts and the
outcome, so the run that fails the gate does not say what failed. That is a control gap in its own right
(DC-227's neighbour: a gate that reports a verdict without the evidence).

**The Core name, enumerated locally at `f009b6f6` and reproducing CI exactly** (2,575 executed, 1 failed,
2,573 passed, 1 skipped, 44 s — the same arithmetic as run 35228503081):

```
AiDe.Core.Tests.EveryOperationFitsTheFrameTests.NoOperationCanBuildAResponseTheTransportWouldRefuse
  these responses cannot cross the 1,048,576-byte frame: EntryPointsAsync = 2,191,570 bytes
  at tests/AiDe.Core.Tests/EveryOperationFitsTheFrameTests.cs:172
```

**This is a product defect, not a platform-trait artefact, and it is not in any expected set.** An MCP
operation now builds a response **2.09× the transport's 1 MiB frame**, so `EntryPointsAsync` cannot be
answered at all over the wire; the test is the contract that says so and it is doing its job. `f009b6f6`
is `merge(understanding-views-d1): D-1 listing onto main`, so the candidate that turned it red is the D-1
listing landing — the same bound INV-0003 was written about. Announced to the watcher and to the owning
session; it is theirs to repair, and Ruling 112(1) makes it the block on every join until it is green.

The **App names** (11) still need the desktop slot Ruling 136(1) batches; they are **not recorded** until
that slot runs.

*Method note — DC-227, fourth instance, observed while enumerating this very set:* the harness reported
`[exited with code 0]` for the `dotnet test` run whose own last line reads `Failed! - Failed: 1, Passed:
2573`. The counts were read from the tool's output, never from the harness's status, which is the standing
rule 128 records — and the rule earned its keep inside the measurement that was checking a different rule.

---

---


## Archive entry 137 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2590-2668; block SHA-256 (base64url, no padding): XNMrfKkbpPRMGOYFF5IQM_C6j22LlU1L0pEGJYL-KEo.

## Ruling 137 — 112(1) does not block; the expected set is one named Core test plus an App set that is "not recorded" until the slot names it

*Filed by the conductor verbatim from the Owner's return (2026-09-17), answering the 127(c) return
appended under Ruling 136. **The Owner corrected the conductor's premise before ruling:** the return
under 136 said "Ruling 112(1) makes it the block on every join until it is green." That is a
misreading. 112(1) was written so candidates can land on a red trunk **without widening or hiding the
red set**; it never required `main` green. The block is the unnamed App 11, not the named Core 1.*

**RULING:** Land P0a+P2 (and the rest of the Stream X batch) under 112(1) once the expected set is
enumerated at `main`'s tip: **Core** = exactly
`AiDe.Core.Tests.EveryOperationFitsTheFrameTests.NoOperationCanBuildAResponseTheTransportWouldRefuse`,
cited by name **and** by its failure text (`EntryPointsAsync = 2,191,570 bytes`); **App** = the 11
named from the `.trx` of the desktop slot 136(1) already requires — deterministic members by name, the
intermittent population labelled as a population. No product code lands until that slot has run, and
the same enumeration serves every landing until `main` moves.

**BECAUSE:** 112(1) as filed is a subset-and-still-executes rule with a receipt naming both sets,
re-enumerated per 112(iv); the frame test is named, deterministic, reproduced with CI's arithmetic, and
the candidate reproduces it untouched, so it satisfies the rule. The App 11 cannot be *cited* because
nothing has named them, and 126(ii) requires names for deterministic members. The slot is not a new
cost — 136(1) already batches it for the Explore landing.

**CONFIDENCE:** Verified (112(1)/(iv), 126(ii), 136(1)–(3); the test at `EveryOperationFitsTheFrameTests.cs:155-175`);
Inferred (the CI counts and the candidate's 2,764/1 — the conductor's, not opened).

**SCOPE EFFECT:** Freezes: **no landing receipt may cite "11 App failures" as a count — a count is not
an enumeration.** Admits: once Ruling 138 lands and is merged in, the candidate's Core set is empty and
the receipt says so.

**CONDITIONS:** (a) The receipt states the platform filter the candidate ran (whole Core vs
`Platform!=Windows`) so the subset check is like-for-like with CI's job — **2,764 vs 2,575 is not
comparable as written**. (b) The App enumeration comes from the `.trx`, not the console. (c) The
candidate re-merges `main` after Ruling 138 lands (Ruling 107's shape) so its Core set is empty at push.

**RECORD AS:** Ruling 137 — 112(1) does not block P2-Repairs on the frame defect; expected set = the
one named Core frame test + the 11 App failures enumerated by name from the batched desktop slot at
main's tip; nothing lands on a count.

**CONDUCTOR'S RETURN ON 137 — THE ENUMERATED SET AT `main`'s TIP `f009b6f6`.** The desktop slot ran
(announced as `req-01M2R57CR7T0GNCNG57PXT5T9S`). The names below are read from **CI run 35228503081's
own `.trx` artefacts** (`test-results`, `test-results-linux`) per condition (b), not from a console.
**This is the set every landing receipt cites until `main` moves.**

**Core — `AiDe.Core.Tests.portable` (`Platform!=Windows`), 1 deterministic:**

| Test | Failure text |
|---|---|
| `EveryOperationFitsTheFrameTests.NoOperationCanBuildAResponseTheTransportWouldRefuse` | `these responses cannot cross the 1,048,576-byte frame: EntryPointsAsync = 2,191,570 bytes` |

Ruling 138's repair removes it; after that lands, an Explore candidate that re-merges `main` (137(c))
has an **empty** Core set and its receipt says so.

**App — `AiDe.App.Tests`, 11, which is three groups and not one:**

| Group | n | Members | Reading |
|---|---|---|---|
| `Shell.CodingsLeftExtentTests` | 4 | `AtStartupSize…WithTheEditorAt280(1440×900, "five", ≥1)`, same `(…, "prose", ≥1)`, `CodingsLeftExtent_HoldsThe96chMeasureAtEveryViewportTheDisplayGives(1440×900)`, `CodingsLeftExtent_HoldsThe96chMeasureAtStartupSize` | **Ruling 112's named four.** Text: *"the words' column (451) cannot hold 96ch (673)"*. Ruling 126 groups 3–4 hold. |
| `Sessions.Thread.TheThreadIsChatLikeTests` | 5 | `ARunningTurnShowsItsLastFourLines…`, `AnAppendWhilePinned…`, `AtRest_TheThreadRendersUnderTheAppTheme…`, `TheEditorsTopEdgeIsEqualAt1_5_40Turns…(1440×600, structureOpen:False)`, same `(800×600, structureOpen:True)` | **The intermittent population**, labelled as one per 126(ii). Every member fails with *"the STA thread did not finish within 60s"* — a timeout, not an assertion. |
| **New, deterministic, in no expected set** | 2 | `BoundsReachTheSurfaceTests.EveryBoundCarryingFieldIsCoveredOrAllowed` — *"Core publishes bound-carrying field(s) that no surface assertion covers and no allowance explains"*; `TokenDisciplineTests.EveryResourceKeyTheAppNames_IsDeclared` — *"these resource keys are named and never declared in App.xaml. A reference to a missing key fails SILENTLY"* | **Both reproduce locally at the same SHA**, so neither is a runner artefact. Neither is in Ruling 112's set and neither is intermittent. They are the two reds that were hiding inside the number "11". |

**Why the enumeration had to come from the `.trx` and not from a local run — measured.** The same
suite run locally at `f009b6f6` produced **3** failures, not 11: the two new deterministic ones, plus
`SolutionTreeChordTests.CtrlEnter_OnAFileArtifact_RequestsRevealInGraph` (*"foreground not held;
SendInput would prove another window"*), which is an artefact of this machine having other windows up
and is **not** in CI's set. The four extent tests and the five STA timeouts all **passed** locally. So
a local run would have produced a set that is wrong in both directions — it invents one member and
drops nine. Condition (b) earned its keep on its first use.

**The two new reds are unassigned.** They are App-surface, outside both P2-Repairs streams and outside
Ruling 126's held groups, and they are announced to the watcher rather than taken by this lane.

**Counts, for 139(4).** App 1,053 · portable 2,575 · nonportable 181 · whole Core 2,756 (the two halves,
and the invariant is the check). Note that `verify-test-run.py` compares the `.trx` **total**, not its
`passed` or its `executed` attribute: the CI nonportable file reads `total=181, passed=177`, and
recording 177 would have set a floor the gate can never meet.


---


## Archive entry 138 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2669-2735; block SHA-256 (base64url, no padding): oT3LoLJKp1aovR_ElaU0gi6wF82ACDNxGtD9O9W-QGk.

## Ruling 138 — the conductor repairs the frame bound in `lane/main-red-0915`, on the Core-owned projection; the frame is not raised

*Filed by the conductor verbatim from the Owner's return (2026-09-17).*

**RULING:** The conductor authors the repair as its own commit in `lane/main-red-0915` (112(2)'s scope
amended by this one named test), bounding `EntryPointsProjection`'s row ceiling so the hostile-ceiling
response fits `IpcFraming.MaxFrameBytes` with the margin INV-0003 used for the other operations; the
number is **derived from the test's own `WireBytes` measurement and recorded in the commit, never
picked**; `IpcFraming.MaxFrameBytes` is **not** touched; Grok is told by `request-add` before and after.

**BECAUSE:** `src/AiDe.Core/Projections/*.cs` is Core-owned under `session-contracts.md:184` ("Core
edits; Design requests"), so this is not Grok's file to repair and no grant is needed; the owning
session is dark and 112(1) makes an unnamed-or-unrepaired red a cost on every join. The test is already
red on `main`, so **red-first is satisfied by `main` itself**. `DefaultMaxRows = 5_000` at ~438 bytes
per hostile row is the arithmetic of the failure, and the listing's `Omitted (n)` disclosure already
keeps a lower cap honest on the surface. Raising the frame would trade a bounded response for an
unbounded one — INV-0003's own rule.

**CONFIDENCE:** Verified (`session-contracts.md:184`, the test, `EntryPointsProjection.cs:30` and `:76`);
Inferred (that `f009b6f6` introduced the red — the conductor's reading of run history; not needed for
the fix, needed for the class entry).

**SCOPE EFFECT:** Amends 112(2) by one named test. Cuts: pagination or a query-level ceiling redesign (a
finding for the D-1 lane if they need more than the cap); any App or `EntryPointsSurface.cs` change.

**CONDITIONS:** (a) **Before filing the class entry, the conductor fetches the D-1 landing's closing
entry (`f009b6f6`) and its recorded CI run id/result. If it recorded Core green at that SHA, that is a
receipt asserting something not observed — bring it to the Owner as an integrity finding; if it
recorded nothing, it is a 127(iv) breach and an INV-0005-class recurrence, filed as such.** (b) The
commit records the measured hostile bytes per row and the resulting cap. (c) Lands before the Explore
batch; the Explore candidate re-merges it (137(c)).

**RECORD AS:** Ruling 138 — frame bound repaired by the conductor in lane/main-red-0915 (112(2) +1
test): EntryPoints row ceiling derived from the frame test's bytes, frame size untouched, Grok told;
D-1 landing receipt fetched before the class entry.

**CONDUCTOR'S RETURN ON 138(a) — THE RECEIPT DOES NOT EXIST. FILED AS A 127(iv) BREACH AND AN
INV-0005-CLASS RECURRENCE.** The audit log was searched for every entry naming `f009b6f6`,
`understanding-views-d1` or a D-1 join — 13 entries match. The last two for
`grok-understanding-views-conductor` are `al-01M2QSED6HYQ40BCPVXVDTCDEH` and
`al-01M2QSEDC3B5HADZ18C4ZCJDH6`, both at `30d82c3b` — the **pre-merge consume**, not the landing —
one of them `outcome: partial` with `acceptance_met: false`, and **both** with
`verification_executed: false` and `pushed: false`.

**The merge commit `f009b6f6` itself carries no audit entry at all.** No closing entry, no CI run id,
no CI result, no expected-failing set. So the answer to 138(a) is the second branch, not the first:
the receipt did not assert something unobserved — **there is no receipt**. Under 138(a) that is a
Ruling 127(iv) breach, and it is the INV-0005 class recurring: a landing whose verification is
recorded nowhere, so nobody downstream can tell a green trunk from a red one without re-running it
themselves. This session did re-run it, which is how the frame defect was found at all.

The cost is measurable and was paid today: `main` was red for the whole working day with a
deterministic product defect in it, and the first session to notice had to enumerate the failing test
locally because neither the landing receipt nor the CI log named it.

Two controls already in flight answer the two halves, and neither existed when this landing happened:
Ruling 139(5)'s failing-name printing closes the CI-log half, and DC-227's join-state file
(`.agents/joins/<shortname>.json`, landed on `lane/dropped-controls`) closes the "did the join even
finish?" half — a join that stops before step 8 now leaves a machine-readable record saying so
instead of nothing. The remaining gap is the one 127(iv) already names and nothing enforces: **a
closing entry with the landed SHA's CI run id and result is owed by the lander, and no control
refuses a landing that omits it.** That is the control this instance argues for, and it is filed as
owed rather than built here.


---


## Archive entry 139 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2736-2772; block SHA-256 (base64url, no padding): QLQvSVVVjWMf9kOb9Kb2H1wQUEoMXBZbqhgGBgt3Q_4.

## Ruling 139 — the baseline is repaired first from measured counts at main's tip; `verify-test-run.py` names failures now

*Filed by the conductor verbatim from the Owner's return (2026-09-17).*

**RULING:** **(4)** Yes — the conductor repairs `tools/expected-test-counts.json` as the **first commit**
in `lane/main-red-0915`, from counts measured at `main`'s tip (App and portable from run 35228503081's
`.trx`, nonportable and whole measured locally at the same SHA, split invariant holding), **never from a
candidate's run**; thereafter every landing that adds tests raises it in the same candidate. **(5)**
Admitted now, same lane, own commit: `verify-test-run.py` prints each non-passed `UnitTestResult` (name
+ first line of its error message) under its FAILED output; exit semantics unchanged. The upward-drift
class — *a floor-only baseline drifts up silently and lowers the abort-detection margin* — is registered
with the join-side control: **the join refuses a candidate whose executed count exceeds the baseline
without the baseline moving in the same candidate**; CI's floor semantics unchanged.

**BECAUSE:** The gate fails only on `executed < expected` (`verify-test-run.py:302`), so two landings
added eight Core and two App tests and nothing fired — the baseline is now 8 below reality and a silent
abort of up to 8 tests is invisible. The gate **already parses the `.trx`** (`:205`) and reads only the
summary counters; the cost of the enumeration this round was a local reproduction plus a desktop slot,
which is exactly what naming at the gate would have saved. Both are controls, and 132(a) says class
controls land with their stream, not deferred.

**CONFIDENCE:** Verified (the tool, the baseline file); Inferred (the CI counts).

**SCOPE EFFECT:** Admits three commits into `lane/main-red-0915` (baseline, names, drift control) ahead
of or beside the frame fix — none gates the Explore landing except the baseline. Cuts: any change to the
split invariant or to `--update` semantics; any filtering of which failures print.

**CONDITIONS:** (a) Red-first for (5): `verify-gate-self-tests.py` plants a `.trx` with one failed
result and shows the name printed; plants an executed-over-baseline result and shows the join refusal.
(b) The baseline commit message states the measured numbers and the run id they came from.

**RECORD AS:** Ruling 139 — expected-test-counts.json repaired first from measured counts at main's
tip; verify-test-run.py prints failing test names now; upward baseline drift becomes a join refusal; all
in lane/main-red-0915.

---


## Archive entry 140 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2773-2817; block SHA-256 (base64url, no padding): SP-bh4jMCbe30yIz5JVqlkAkaGxPxJMWidXFpcfccII.

## Ruling 140 — Ruling 94 amended to the operator's words: Center = [Graph (active), Tree]; Left retires its Graph

*Filed by the conductor verbatim from the Owner's return (2026-09-17), on the KG-visualization lens's
finding that the operator's "right-side views" are Ruling 94's **Center** pane.*

**RULING:** Option (a). `ArchitectureDefault()` becomes **Left = empty, collapsed; Center =
`[Graph (active), Tree]` at extent 1.0**; Right and Bottom unchanged. **Contexts and Domain leave the
default and stay admitted via the View menu**, their kinds remaining restorable (no envelope drop). This
is an amendment to Ruling 94's layout line; 94's `inspector` retirement, Evidence fold and conditions
(2)–(3) stand. The **placement** (one change to `ZoneLayout.cs:257-273` plus its default-layout test) is
admitted into Stream X as its own commit now; the **bidirectional seam** (Reveal in tree,
folder-to-group, expansion persisted by path, facet carry, Shift+F10 on the tree menu) is **deferred to
its own slice** after Stream X lands.

**BECAUSE:** The operator's words are a full statement of the default ("need to be Graph and Tree"), and
94's own reasoning for Evidence applies — a surface not in the operator's stated default leaves the
default and nothing more. **Option (b) keeps two surfaces the operator did not name in the strip, which
is the lens preserving its own prior ruling rather than reading the instruction**; (c) leaves issue 1
unanswered. The Tree is a built, tested surface with one-way Tree→Graph navigation already
(`SolutionTreeSurface.cs:277`), so placement alone delivers the VS Code idiom today; the seam is a T1
slice with STA tests and is not a placement. With Graph leaving Left @0.22, the header-strip overflow
finding (94 cond. 3) becomes **moot rather than fixed** — record it as such.

**CONFIDENCE:** Verified (94 as filed, `ArchitectureDefault` as coded, the Tree's menu); Inferred (that
"right-side views" is 94's Center — the lens's reading of the screenshot, which the Owner did not open;
the operator's verbatim words, quoted only by the review).

**SCOPE EFFECT:** Amends 94. Admits one Shell-file commit into Stream X (`ZoneLayout.cs` + its test).
Defers the seam slice with a name ("Explore Tree seam"). Cuts: option (b)'s four-tab strip; any split
pane.

**CONDITIONS:** (a) The Tree's surface kind id is **fetched** from the allow-lists /
`SurfaceContentFactory`, not invented; if `SolutionTreeSurface` is not yet a restorable kind, that is a
scope change and returns to the Owner before the commit. (b) 132(c)/126(i) seam check on `ZoneLayout.cs`
against the Atlas E1 and Grok candidates before the edit — the conductor's 132(c) return did not cover
this file. (c) The operator's saved slot (`layout.architecture.zones.json`) still restores as saved — the
amendment changes the default, not the reconciliation. (d) The conductor logs the operator's verbatim
instruction with `prompt-log.py add` so the note can cite it.

**RECORD AS:** Ruling 140 — 94 amended to the operator's words: Architecture default Center = [Graph
(active), Tree], Left empty; Contexts/Domain leave the default, stay admitted; Tree placement admitted
into Stream X now, the Graph↔Tree seam is its own next slice.

---


## Archive entry 141 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2818-2857; block SHA-256 (base64url, no padding): gUdSYZlgUTAbolfqOofiAhnmL1rKDt4EE3Oqu5ketuU.

## Ruling 141 — Stream X re-ordered: provenance on every edge ahead of P1; `fit()`-only rides in the P1 commit; seed-by-stable-id is its own commit

*Filed by the conductor verbatim from the Owner's return (2026-09-17), on the KG lens's three canvas
Blockers.*

**RULING:** Stream X becomes P0a+P2 (built) → P4 → P3 → **P6: provenance on every edge**
(`CanvasPage.cs:716-718`, the `else` branch gains the same dash/`<title>` encoding as the join branch,
using the page's existing inferred colour) → P0b + P1 (**the P1 commit's resize handler calls `fit()` +
`place()` only, never `layout2d`**) → **P7: seed by stable id** (own commit) → P5 query. **P1 does not
land in a batch that lacks P6.** Not admitted into Stream X: the banner word and `DeclaredByKind` chips,
the edge-stroke contrast token, the layout settle, the keyboard grammar, the metric overlay, token
injection — filed as the named next slice **"Explore truthfulness"** with the review as its evidence.

**BECAUSE:** `CanvasPage.cs:708-718` applies the encoding only to join edges while `edge.status` /
`isInferred` are on every edge, and `DESIGN.md:322-324` names that exact shape a correctness rule with a
hard escalation — the committed design system already rules it, so the Owner is admitting the fix, not
waiving anything. **The lens's "same commit" argument for seeding is refuted by its own item 3:**
re-scatter on splitter drag is prevented by `fit()`-only (`fit()` at `:527-544` is pure re-framing), so
seeding addresses a different trigger (a data change) and gets its own commit and evidence under 136(1).
Built commits are not reordered.

**CONFIDENCE:** Verified (the three code sites, the design tokens, 136(1)); Inferred (the "~10 lines"
estimate; `CanvasPage.cs:769` and `DeclaredByKind` — not opened).

**SCOPE EFFECT:** Admits P6 and P7 into Stream X; adds one rule to the P1 commit. Cuts everything else in
the review's plan from Stream X **by name**. Defers the "Explore truthfulness" slice; its first item is
the two false numbers.

**CONDITIONS:** (a) P6's proof is rendered in the P1 desktop slot: one inferred and one extracted
non-join edge screenshotted with the `<title>` text, in the receipt. (b) **P7's test statement is
honest**: seed position is a function of id; settled position still depends on the set at one iteration
— full US-K8 waits on the settle work. (c) P6 uses colours already present in the page string; **no new
hex literal enters** (DC-230's medium).

**RECORD AS:** Ruling 141 — Stream X: … → P3 → P6 provenance on every edge → P0b+P1 (fit()-only resize)
→ P7 seed-by-stable-id → P5; P1 never lands without P6; the rest of the review is the next slice
"Explore truthfulness".

---


## Archive entry 142 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2858-2892; block SHA-256 (base64url, no padding): lAebDXat-5nWCdx9gYMRNWcGIN1A0mzaRFv9yL53QZ8.

## Ruling 142 — DC-230 sharpened as the lens states, with the control amended: the injection is the fix, the contract test is the control

*Filed by the conductor verbatim from the Owner's return (2026-09-17).*

**RULING:** Amend DC-230's class statement to the lens's form — *"a C# raw-string literal is invisible to
both `ui-craft-gate.py` and `design-lint.py`"* — with `height: 440px` and the page's raw hex colours as
**two instances of one blind spot**. Amend the control, do not replace it: (i) the headless contract test
over inlined page strings (P0b, as 132 admitted) **stays the control** and is the thing that fails on
recurrence; (ii) token injection at navigate time (TC5) is **the fix** that lets (i) later assert "no hex
literal in the page string", and lands in the "Explore truthfulness" slice, at which point P0b widens to
that assertion. **P0b does not widen now.**

**BECAUSE:** A control is something that fails when the shape recurs (CI6); injection alone does not fail
on the next `height: 440px` typed into the string — the assertion does. Widening P0b to hex literals now
would make it red with no fix in the batch, which is not red-first, it is **a permanently red gate**. The
lens's class statement is the correct generalisation: DC-230's own "why it survived" already says the
blind spot is *between* two gates.

**CONFIDENCE:** Verified (DC-230 as filed, three hex literals at `CanvasPage.cs:710,717`); Inferred (the
count of fifteen; TC5 at `DESIGN.md:546` — not opened).

**SCOPE EFFECT:** Amends the DC-230 entry text now (own hygiene commit in Stream X); defers the injection
and the widened assertion to the named slice; status stays `uncontrolled` until P0b lands.

**CONDITIONS:** The entry names both controls with which one is owed by which slice, and records the
hex-literal count **as measured from the string**, not the lens's figure.

**RECORD AS:** Ruling 142 — DC-230 sharpened: a C# raw-string literal is invisible to both lints; P0b's
contract test is the control, token injection is the fix and lands with the truthfulness slice, after
which P0b asserts no hex literals.

---

---


## Archive entry 143 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2893-2931; block SHA-256 (base64url, no padding): RyYcVoPL43Od3UzBLRw1_qYPFl7cL9mEtQZHBT82CMs.

## Ruling 143 — the clamp is admitted now; the frame test invokes every count parameter at `int.MaxValue`, which is the control that fails when a clamp is missing

*Filed by the conductor verbatim from the Owner's return (2026-09-17), on the finding the Ruling 138
implementer raised and did not fix because 138 authorised one number.*

**RULING:** The conductor lands, as one Core-owned commit under Ruling 138's authority,
`Clamp(query.MaxRows, 1, EntryPointsProjection.MaxRowsCeiling)` in `ProjectionService.EntryPoints`
(`:699-700`), with `DefaultMaxRows` renamed **`MaxRowsCeiling`** and the query default pointing at it
(the one-constant-two-roles shape `Graph` already uses at `:595`); in the same commit
`EveryOperationFitsTheFrameTests.AtCeiling()` passes **`int.MaxValue`** for every count parameter of
every operation — not the named ceiling constant and not the default.

**BECAUSE:** `ProjectionService.cs:699-700` passes `query.MaxRows` straight through and
`EntryPointsProjection.cs:102` floors at 1 only, while every other operation clamps (`:363`,
`:422-423`, `:516`, `:595`, `:885`, `:912-913`, `:927`, `:996`, `:1139`, `:1195` via `Clamp` at
`:1615`) — verified. **The test at `:131` invokes `new EntryPointsQuery()` and at `:103` invokes
`Graph` at its default too, so the table never proves a clamp exists for *any* operation**; invoking
at the named ceiling proves the ceiling fits, and invoking *above* it is the only thing that proves
the caller cannot exceed it. On the current hostile fixture `EntryPoints(int.MaxValue)` builds 3,001
rows ≈ 2.19 MB, so the test change is red on `main` before the clamp lands — **red-first is satisfied
by the test change itself.** Severity Major stands rather than Blocker: `IpcServer.cs:355-360` returns
`PayloadTooLarge` with the byte count, so the failure is a clean structured error rather than
INV-0003's hang.

**CONFIDENCE:** Verified.

**SCOPE EFFECT:** Admits one commit (clamp + rename + the test table at `int.MaxValue`). Cuts: any
change to `IpcFraming.MaxFrameBytes`; any App or `EntryPointsSurface.cs` change; any pagination.

**CONDITIONS:** (a) The test change is committed and shown red **before** the clamp is committed — two
commits, or a recorded red run. (b) Grok told by `request-add` before and after, as 138 required.
(c) Lands in the same lane as 144 and 145, ahead of them.

**RECORD AS:** Ruling 143 — EntryPoints MaxRows clamped at the ProjectionService boundary
(`MaxRowsCeiling`); the frame test now invokes every count parameter at `int.MaxValue`, so a missing
clamp is red rather than a default that happens to fit.

---


## Archive entry 144 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2932-2966; block SHA-256 (base64url, no padding): JInYlPssffkLJ6yh_vsQ2L_Uck0xwJ3mcyhkQuHeLCc.

## Ruling 144 — the hostile fixture gains `has_member` facts at the same hostility, in 143's commit; the ceiling is re-derived only if 145's byte budget does not land

*Filed by the conductor verbatim from the Owner's return (2026-09-17).*

**RULING:** Widen `EveryOperationFitsTheFrameTests.Hostile()` with `has_member` facts — **one
300-character member per type, at minimum** — so the fixture's row universe is types **+** members as
`FromHasType` builds it; record in the commit the measured `WireBytes` at `int.MaxValue` and **the
per-row cost of a member row beside the type row's 730.78**. Re-derive `MaxRowsCeiling` against the
widened fixture **only if** Ruling 145's byte budget has not landed when the lane closes; if it has,
the byte budget is the bound and the count ceiling is no longer load-bearing for the frame.

**BECAUSE:** `Hostile()` at `:46-65` writes only `has_type` and `depends_on`; `FromHasType` at
`:81-100` appends one row per member — verified, the fixture under-counts. **But `built.Take(cap)` at
`:104` takes type rows first**, so with 3,001 types the first 1,254 rows never include a member and
the measured bytes do not move; what the widening buys is an honest count and a measured member-row
width, and the arithmetic in the constant's remark (`:40-53`) must cite it. Ordering the fixture
change with 143's test change keeps one red run for both.

**CONFIDENCE:** Verified (the fixture, `FromHasType`, the `Take` order). **Inferred: that a 300-char
member row is narrower than a type row** — the commit's measurement replaces this inference; do not
carry it forward.

**SCOPE EFFECT:** Admits the fixture widening into 143's commit. **Defers to D-1 as a finding, not
ruled here:** `Take(cap)` drops members before types, so under any count cap **members are always what
is omitted** — a UV-0 semantic question for the owning lane.

**CONDITIONS:** Termination variant on the re-derivation: if 145 has not landed by the lane's close
(or 48 h from this ruling, whichever is first), the conductor re-derives the constant from the widened
fixture and records the arithmetic in the commit; otherwise the re-derivation is not done.

**RECORD AS:** Ruling 144 — frame fixture widened with `has_member` rows at 300-char hostility,
measured in the commit; ceiling re-derived only if the byte budget (145) does not land in the lane.

---


## Archive entry 145 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 2967-3030; block SHA-256 (base64url, no padding): 5xi7cnhWLyum6PSO7pnwaz1V9v6BWgyLXaQGLJlsQEw.

## Ruling 145 — the measurement is owed first and is one call; the byte budget is admitted, in the row-accumulation shape the listing's siblings already use, not Graph's shrink loop

*Filed by the conductor verbatim from the Owner's return (2026-09-17).*

**RULING:** (1) Before any further EntryPoints code, the conductor records **one `EntryPoints` call
against a built workspace db of this repository** — `returned.rows`, `omitted.by_cap` and the
response's `WireBytes` — in the decision note; the emitting source already exists
(`ProjectionService.cs:701-702`), so this is a **read, not a build**. (2) The byte budget is admitted,
conductor-authored under 138's Core-owned precedent, as its own commit in the same lane: rows
accumulate against `MaxResponseBytes` in the shape **`Evidence` uses at `:540`**
(`bytes + size > MaxResponseBytes` → stop, count the rest as omitted), with `Omitted (n)` covering
rows dropped by either bound; `MaxRowsCeiling` remains as the count ceiling. **Graph's shrink-to-fit
loop (`:618-665`) is not the reuse target** — it exists for a non-linear structure where bytes do not
fall with count, and a listing is linear.

**BECAUSE:** The class is count-versus-bytes, and the constant's own remark
(`EntryPointsProjection.cs:55-59`) already names the byte budget as the durable fix; `Find` (`:967`),
`Interaction` (`:1161`), `SearchContent` (`:1276`) and `Evidence` (`:540`) all carry it, so this is
reuse-in-codebase, one rung above YAGNI. **Whether the cap binds today on this repository is not
recorded** — the conductor's "will bind on real repositories" is an inference from identifier length,
not a measurement — and that fact decides urgency, not admission.

**CONFIDENCE:** Verified (the four accumulation sites, the shrink loop, the activity tags, the
remark). **Not recorded:** this repo's `has_type + has_member` row count. **Inferred** (the
conductor's, not the Owner's): that the cap truncates real data.

**SCOPE EFFECT:** Admits the measurement and one byte-budget commit. Cuts: pagination; any change to
the wire field names; any App change — but the E7 surface list is written before the commit, and the
App reader of `OmittedByCap` / `Disclosures` (`EntryPointsSurface.cs`) is **opened and read**, not
changed, to confirm `Omitted (n)` renders the union.

**CONDITIONS:** (a) Red-first: a test whose rows carry identifiers wide enough that `MaxRowsCeiling`
rows overflow `MaxResponseBytes` is shown red before the budget lands. (b) Test Architect adversary as
a separate sub-agent (Ruling 133's shape). (c) If the measurement in (1) shows `omitted.by_cap = 0` on
this repository, the commit still lands — the class is bounded, not closed, regardless — but the
decision note says so plainly.

**RECORD AS:** Ruling 145 — EntryPoints measured once against this repo's workspace db (rows, omitted,
bytes) before further change; byte budget admitted in `Evidence`'s row-accumulation shape,
conductor-authored, own commit, `Omitted (n)` covers both bounds.

**CONDUCTOR'S RETURN ON 145(1) — PARTIAL, AND THE PART THAT IS MEASURED CHANGES THE PICTURE.** Read
from the largest built workspace db on this machine (`aide.31abcd25…`, 28.6 MB, 64 scopes, 34,279
assertion rows), current generation only, using the `latest` CTE copied from `StoreReader.cs:57-62` so
the census counts the rows the product actually reads:

| predicate | rows, current generation |
|---|---|
| `has_type` | **2,993** |
| `has_member` | **9,876** |

So the row universe `FromHasType` draws from on a real repository is **12,869**, against a
`MaxRowsCeiling` of 1,254. The conductor's earlier claim that "the cap will bind on real
repositories" was labelled Inferred; it is now **Verified, and larger than the inference** — and
Ruling 144's finding sharpens it further: because `built.Take(cap)` takes type rows first and there
are 2,993 of those, a capped listing on this repository returns **type rows only and not one member**.

**Still owed, and named rather than estimated:** this is the *predicate universe*, not the
projection's output — `FromHasType` filters candidates, so the true `returned.rows` and
`omitted.by_cap` are bounded above by these numbers and not equal to them. `WireBytes` on a real call
is **not recorded**. The projection-level call is what 145(1) actually asks for and it remains owed.

---


## Archive entry 146 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3059-3126; block SHA-256 (base64url, no padding): fh_uyDFn2DasWmgi9iOoyGTNFRGOeFvdmI5UkfLltTs.

## Ruling 146 — the floor keys on the environment-independent counter if it is one; `--update` refuses to lower any key without an explicit reasoned flag, and the join never passes it

*Filed by the conductor verbatim from the Owner's return (2026-09-17), on the conductor's own
measurement and its own error.*

**RULING:** **(1) Unconditionally:** `verify-test-run.py --update` refuses to write any key **below**
its committed value unless `--allow-lower "<reason>"` is given, printing key, old and new;
`docs/coordination/join.json` does **not** pass the flag; red-first via `verify-gate-self-tests.py`
planting a baseline above the observed count and showing the refusal. **(2) Conditionally:** the
conductor fetches `total` per key from CI run 35228503081's `.trx` and from this machine's `.trx`. If
`total` is equal per key across both, the floor moves from `executed` to **`total`** (the gate at
`:416` reads `executed`; the file's key stays `minimumExecuted` only if renamed — **rename it**), and
the gate gains the check its own docstring already claims at `:16` but the code does not perform:
**every `NotExecuted` result's name must appear in a committed `expectedSkips` list**, else it is a
finding. If `total` is **not** equal, fall back to per-environment keys (`<key>@linux`,
`<key>@windows`) selected by `platform.system()`.

**BECAUSE:** `--update` at `:453-475` merges `observed` over the baseline with no comparison — **it
lowers silently**, verified — and the join runs it three times before the `--no-run` check, so the
floor is re-set by whichever machine joined; `--refuse-upward-drift` (`:435-444`) fires only on
`executed > expected`. The environment delta the conductor measured is exactly the
dynamically-skipped tests, which a `.trx` records as `NotExecuted` — **inside `total`, outside
`executed`** — so `total` is the counter that should not vary by OS, and a crashed host writes fewer
results so `total` still drops on the DC-012 shape. That makes `total ≥ floor` **plus**
`NotExecuted ⊆ expectedSkips` strictly stronger than `executed ≥ floor` and meetable everywhere; a
min-across-environments floor would leave an 8-test blind spot on Linux and make upward-drift fire
falsely on any Linux join. The docstring's item 3 is **a control claiming a check it does not do** —
`:421-428` checks outcome, failed, error, aborted and timeout only.

**CONFIDENCE:** Verified (the `--update` path, the join contract, `:416`, the absence of a skip
check). **Not opened by the Owner:** the CI/local counts table — the conductor's report. **The
deciding fact, `total` equality across environments, was not verified by the Owner** — which is why
(2) is conditional.

**SCOPE EFFECT:** Admits (1) now; admits (2) once the fact is fetched. Cuts: any change to CI's floor
semantics (`build.yml` still runs without the drift flag); any change to the split invariant.

**CONDITIONS:** (a) The `total` comparison is recorded with both run ids. (b) If (2)'s primary branch
is taken, the `expectedSkips` list is populated **from the names the local and CI `.trx` files
actually carry, not from memory**. (c) The docstring at `:16` is corrected to match the code in
whichever branch lands.

**RECORD AS:** Ruling 146 — `verify-test-run.py --update` refuses to lower a floor without
`--allow-lower <reason>`; floor re-keyed to the environment-independent `total` plus a named
`expectedSkips` list if `total` is equal across CI and local, else per-environment keys.

**CONDUCTOR'S RETURN ON 146(2) — THE FACT IS FETCHED AND THE PRIMARY BRANCH IS SELECTED.** `total` per
key, from CI run **35228503081**'s own `.trx` artefacts and from local runs at the same SHA
`f009b6f6`:

| key | CI `total` | local `total` | equal? | CI `executed` | local `executed` |
|---|---|---|---|---|---|
| `AiDe.App.Tests` | 1053 | 1053 | **yes** | 1053 | 1053 |
| `AiDe.Core.Tests.portable` | 2575 | 2575 | **yes** | 2575 | **2574** |
| `AiDe.Core.Tests.nonportable` | 181 | 181 | **yes** | **177** | 181 |

**`total` is equal on every key; `executed` differs on two, in opposite directions.** The Owner's
reasoning is confirmed by measurement: the delta is exactly the dynamically-skipped tests, which the
`.trx` counts in `total` and not in `executed` — four of them on CI's Windows runner, one on the
Linux portable half, and a different one locally. So the floor moves to `total`, the four CI skips
become the seed of `expectedSkips`, and the per-environment fallback is **not** taken.

This ruling also closes the conductor's own error of earlier today: the baseline was first set from
`total` while the gate read `executed`, putting two keys above anything CI could produce. Under 146
the two finally mean the same thing.

---


## Archive entry 147 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3127-3182; block SHA-256 (base64url, no padding): k-LQUwCpF97J9nzrFurbQCzqptHUDp_GdXKuOS5P8xE.

## Ruling 147 — the type scale does not change and the detector's threshold does not change; 11px is a bounded exemption for keystroke labels only, and the mockup misapplied the token

*Filed by the conductor verbatim from the Owner's return (2026-09-17). **This ruling corrects the
conductor**, who reported the finding as a conflict between two committed controls and routed it up as
unresolvable from the lane.*

**RULING:** Keep `scale: [11px, …]` and keep the detector as it is. Amend `DESIGN.md:84` with one
clause: **11px is for keystroke labels only (`<kbd>`-shaped, ≤ 20 characters), never running text** —
which is what `:750` ("11px key labels") and `:1101` ("11px only for a keystroke") already state. The
mockup's `.prov-note` and `.sr-trace` move to `--t-sm`; `.why code` stays, as `code` is exempt. The
conductor applies the change, re-runs `ui-craft-gate.py --a11y-obligation --gate`, and a **separate**
UX & Accessibility instance in Adversary mode clears the veto on that output (Ruling 133's shape); the
authoring instance does not clear it.

**BECAUSE:** Impeccable's `tiny-text` (`checks.mjs:3366-3375`) fires only on direct text **over 20
characters at under 12px**, outside `kbd`/`code`/`label`/`meta` contexts; `undersized-ui-text`
(`:3410-3428`) has an **11px floor**, so 11px passes it. A keystroke label is short and `kbd`-shaped
and is exempt from both — **so the design system's stated 11px use and the detector under
`--a11y-obligation` do not disagree, and never did.** The mockup applies `--t-xs` to a provenance note
and a screen-reader trace, which are running text and outside the design system's own constraint;
editing them is not "editing the mockup off the design system", **it is bringing it onto it**.
`docs/reviews/ui-workbench.md:44` already settled the same question the same way. WCAG 2.2 AA sets no
pixel floor, so no success criterion is being waived — the exemption is against the pack's CD12 floor,
and it is bounded by the detector's own exemption logic, so it cannot be widened without the gate
noticing.

**CONFIDENCE:** Verified (`DESIGN.md:84/:750/:1101`, both detector rules, the mockup's four `--t-xs`
sites, the persona's veto and D3 clauses, `ui-workbench.md:44`). **Inferred:** that the two Blockers
are `.prov-note` and `.sr-trace` — the Owner did not run the gate; the conductor fetches the two
Blocker snippets and confirms each is over 20 characters of non-`kbd` text before applying the fix.

**SCOPE EFFECT:** Admits one `DESIGN.md` clause, two CSS token changes, one gate re-run, one adversary
clearance. Cuts: any change to the detector; any change to CD12; any retuning of the scale.
**Finding, not ruled:** `docs/reviews/ui-mockups-craft-gate.md:41` dispositions 7 `tiny-text` findings
as "deliberate IDE density" with **no a11y-lens clearance recorded** — CD12 does not permit that
disposition; filed for the next review pass.

**CONDITIONS:** (a) The mockup stays "not approved" until the adversary clearance is on disk citing
the gate output at 0 accessibility-cluster findings. (b) The `sr-trace` change is verified in the
`screenreader` persona, since it is `display:none` otherwise.

**RECORD AS:** Ruling 147 — 11px stays on the scale as a keystroke-label-only step (`DESIGN.md` clause
added); detector unchanged; the first-use mockup's `prov-note` and `sr-trace` move to 12px; a separate
UX & Accessibility adversary clears on the re-run gate output.

**CONDUCTOR'S RETURN ON 147 — CONFIRMED AND APPLIED.** The gate's JSON gives the evidence as
`Tiny body text - 11px body text` for both Blockers, and the mockup had exactly three `--t-xs` uses of
which one (`.why code`) is exempt — so two non-exempt uses, two Blockers, matching the Owner's
inference by count and by the detector's own wording. Applied: `.prov-note` and `.sr-trace` to
`--t-sm`; the clause added at `DESIGN.md:84` naming why the detector agrees. Re-run:
`ui-craft-gate.py --a11y-obligation --gate` → **exit 0**, six advisory Minors. The hub note was
rewritten to record the wrong diagnosis and how it was caught, not only the outcome. The mockup
remains **not approved**: condition (a)'s adversary clearance is not on disk.

---


## Archive entry 148 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3183-3205; block SHA-256 (base64url, no padding): 70185QOb2PT6fKRUpVsc2JE0WHXfnjq1jsy-HZwbQc8.

### Ruling 148 — ADR-0039 amended: T2's six schema-v2 departures are accepted, each with its condition; the frozen DDL, the disposition FK and the outcome-state gate are merge conditions

Accepted on the evidence in docs/notes/wl-dr-schema-v2-departures.md, with the Data & Persistence Architect's review (PASS-WITH-CONDITIONS, veto cleared). The Owner spot-checked it in the sp1-schema-v2 tree at 7369bcfa. StoreWriter.cs:161 closes session_dim by UPDATE. DispatchService.cs:96-103 saves a revision and binds an attempt in one transaction. WorkspaceSchema.cs builds the v2 CHECK lists from live WorkbenchVocabulary and TerminalStates. disposition_fact declares no foreign key.

This ruling is the ADR-0039 amendment of record. The six amendment texts in the note's table are adopted verbatim: (1) trigger-enforced vocabulary and references, with stable codes; (2) append-only dimension versions without valid_to_seq; (3) owner_journey_id is Type-0 except one adoption transition, and legacy changes only 1 to 0; (4) PTY attempts may bind legacy revisions, and the gate asserts every attempt binds an existing revision; (5) assessment_fact.payload never holds a derived state; (6) StoreOpenReport carries the legacy count to the human.

Merge conditions: T2 does not join until each one lands red-first with a refusing test.
(a) The post-purge reference check runs the same queries as the attempts-bind-revisions gate.
(b) A per-dimension BEFORE INSERT trigger enforces the next version_no and a strictly greater ingress_seq.
(c) legacy changes only 1 to 0, and a version-1 legacy=1 row comes only from the backfill.
(d) body_sha has one home: either every revision writer sets it under an equality test, or it is computed on read. Every revision save creates or requires a notebook.
(e) The forbidden derived-status-key guard on assessment payload.
(f) MAJOR: the v2 DDL is frozen as a literal or a pinned hash. Vocabulary growth is a v3 migration.
(g) MAJOR: a declared composite FK from intent-accepted dispositions to prompt_revision_fact (draft_id, revision_no).
(h) The migration gate checks existing outcome state values against the vocabulary and reports unknowns.
The red tests run through Microsoft.Data.Sqlite's bundled engine, which closes the probe-engine residual.

Tracked obligations, not merge conditions: the adoption actor is recorded when T8's binding lands, and the per-kind payload schema lands with WL-5's first producer. Both are named in their tracks' contracts.

The join also needs a green suite, or the census-read failures shown to be baseline on main. The remaining residuals are accepted as listed: real v1 files with unknown states or orphans, and trigger overhead at 100x, which WL-1b measures.

- request: req-01M58KREHTRS93NBAWG36JGNFP · ruled by: wl-owner-20261018 · at: 2026-10-18T22:58:38Z


#### Ruling 148 attachment (new register label; original bytes follow)

**Archival metadata (new; Ruling 148 attachment):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/wl-dr-schema-v2-departures.md; blob 6e305c335c517b75ea09213058bb65fc82d1fd1e; inclusive lines 25-36; block SHA-256 (base64url, no padding): DOcKcon9UfV1Zyvqf0r3uvwxSL4MCVbuKfoH9pS9Wgc.

`docs/proof/workbench-loops-wl-1a/sp1/README.md`. The review read the tree and ran a SQLite 3.49.1 probe.
Every "Verified" below is the reviewer's. "Inferred" marks what it did not observe.

| # | ADR-0039 clause departed from | Evidence that forced it | Review verdict | Leader recommendation + amendment text |
|---|---|---|---|---|
| 1 | §3 "`dispatch_outcome_fact.state`, CHECK-constrained"; §4 "FK `dispatch_attempt_fact (draft_id, revision_no) → prompt_revision_fact`", the self-FK `parent_revision_no`, and "FK `notebook_dim.owner_journey_id → journey_dim`" | `ALTER TABLE … ADD CONSTRAINT` / `ADD FOREIGN KEY` is a syntax error (Verified, probe). §5 "The expand is **additive only**" forbids copy-and-swap. `notebook → journey` could not be an FK anyway, because the journey key is versioned `(journey_id, version_no)` (Verified). | ACCEPT-WITH-CONDITION. A trigger reference does not protect the parent: the delete succeeds and `foreign_key_check` is blind (Verified). Today the no-delete triggers cover it, but the §6 purge path drops triggers. | **Accept.** Condition: the post-purge reference check runs the same queries as the `attempts-bind-revisions` migration gate. *Amendment:* "Where SQLite cannot declare a constraint (ALTER on a v1 table, or a reference to a versioned dimension key), it is a BEFORE INSERT trigger raising `AIDE-STORE-VOCABULARY-VIOLATION` / `AIDE-STORE-REFERENCE-VIOLATION`. The migration gate and the post-purge check run the same reference queries, because `foreign_key_check` cannot see them." |
| 2 | §2 "every dimension is interval-versioned (the `session_dim` pattern)"; Context "`valid_from_seq / valid_to_seq`" | `session_dim` closes its interval by `UPDATE … SET valid_to_seq` (`StoreWriter.cs:161`) and has no immutability trigger. "No dimension is updated in place" and "interval closed by UPDATE" cannot both hold (Verified). | ACCEPT-WITH-CONDITION. The writer orders by `version_no`, the readers by `ingress_seq`, and the store enforces neither; on an `ingress_seq` tie, `ListJourneys`/`ListNotebooks` return two rows (Verified). | **Accept.** Condition: a per-dimension BEFORE INSERT trigger requires `NEW.version_no = coalesce(max,0)+1` and `NEW.ingress_seq > max(ingress_seq)` for the key, with one violation test each. *Amendment:* "v2 dimensions are append-only version rows without `valid_to_seq`. The interval is implied by the next version, and the latest version is the highest `version_no`, equal by a store-enforced trigger to the highest `ingress_seq`. `session_dim`'s UPDATE-closed interval is a v1 exception, not the pattern." |
| 3 | §2 Type-0 list includes `owner_journey_id` | §1 itself says legacy notebooks "are adopted by an explicit user action that writes a new version row", so §2 contradicted §1 (Verified, `StoreWriter.Workbench.cs:41-61`). | ACCEPT-WITH-CONDITION. The `legacy` flag is unguarded (an owned notebook can return to `legacy=1`); any caller can create a new `legacy=1` notebook; an adoption row records no actor. | **Accept.** Condition: `legacy` changes only 1→0; a version-1 `legacy=1` row comes only from the backfill; both tested. The adoption actor is recorded when WL-1a's binding lands (T8). *Amendment:* "`owner_journey_id` is Type-0 except for one transition, NULL→journey on a `legacy=1` notebook, written by explicit adoption. `legacy` changes only 1→0." |
| 4 | §1 "no attempt ever bound a legacy row (asserted by a migration query)" | `DispatchService.cs:96-103` and `BoundaryDispatcher.cs:68-71` save a revision and bind an attempt to it in one transaction, so the assertion is false on the PTY path (Verified). | ACCEPT-WITH-CONDITION. Related **Major**: post-migration PTY `SavePromptRevision` (`StoreWriter.cs:145-154`) writes no `body_sha` and no `notebook_dim` row. NULL `body_sha` stops meaning legacy, and `body_sha` has two homes (DM7). | **Accept.** Condition: one home for `body_sha`, either set by every revision writer with an equality test `sha256(body) = body_sha`, or always computed on read. Every revision save creates or requires a notebook, by writer or trigger. *Amendment:* "Legacy revisions may be bound by PTY attempts. The migration gate asserts every attempt binds an existing revision." |
| 5 | §1 `assessment_fact` names no content column | Without one, an assessment carries no findings: the ADR had a gap (Verified, `WorkbenchRecords.cs:146`). | ACCEPT-WITH-CONDITION. Nothing stops a producer from storing derived status in the JSON (the AC-P02c defect in JSON form; Inferred). | **Accept.** Condition: a per-kind payload schema that forbids derived-status keys (`satisfied`, `accepted`, `stale`, `current`…), plus a refusing test. Because WL-5 is the first producer, the schema and test may land with WL-5's producer; T2 adds the forbidden-key guard now. *Amendment:* "`payload` holds the producer's findings as asserted at the baseline. It never holds a state that §3 derives." |
| 6 | §5 "the migration report counts legacy notebooks to the human" (no API named) | `WorkspaceStore.Open` returns a `StoreOpenReport`; a newer file opens read-only and `BeginWrite` throws `AIDE-STORE-NEWER-SCHEMA-READ-ONLY` (Verified). | ACCEPT | **Accept.** *Amendment:* "`Open` returns a report of file version, binary version, read-only flag, migrated-from and legacy count. The legacy count reaches the human through it." |


## Archive entry 149 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3206-3221; block SHA-256 (base64url, no padding): 5lTPM4LRsW_Jlm7XPKkV-Tqr5u75p183v8ENFmza3PA.

### Ruling 149 — ADR-0045 1(b) proceeds: ExplorerSurface is deleted; the in-app knowledge/spec corpus loss is named, bounded and owned by WL-S, not deferred to WL-6

Option A, with conditions. The deletion is ADR-0045's accepted decision. Its rejection of Explorer as a full-window body still holds, because the visualizer must dock beside the question (AC-S02a, UX-04), so holding T4 (option B) would reopen a settled direction.

The ADR's Consequences, however, accept only losing the full-window arrangement (ADR-0045:157). They do not accept losing the corpus. T4's evidence shows a second loss the ADR did not weigh. WorkbenchShell.cs:1386 sets ExcludeKnowledge = true on the docked canvas. GraphProjection.cs:93 says the docked graph never shows the knowledge/spec corpus. So deleting ExplorerSurface removes the only in-app view of knowledge and spec nodes. That loss is accepted here only bounded and named.

Conditions:
(1) T4's Proof Pack and the WL-S slice close state the capability loss in user terms, with docs/index.html as the interim path, under Flagged risks and not as a footnote.
(2) The knowledge-inclusive representation is a committed WL-S backlog row with its own E2E check, not a WL-6 follow-up. It means Understand's canvas admits the knowledge/spec corpus through the existing representation selector (ADR-0045:98-101), as a mode of the admitted canvas kind, never a second graph surface. WL-S does not close until that check is green.
(3) T4 records the ExcludeKnowledge seam as the place the mode attaches, and does not build it inside T4. Its done-when is unchanged.
(4) The user is told in the morning summary, because this is a user-visible regression of a capability that worked before.

The change is fully reversible: git restores ExplorerSurface. The blast radius is a single operator.

- request: req-01M58M88614J682GM6JXM4NKMA · ruled by: wl-owner-20261018 · at: 2026-10-18T23:09:02Z


## Archive entry 150 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3222-3235; block SHA-256 (base64url, no padding): RUiO12lGKdXyfRVShNk6Ce_EIjSq2OPGq_YFsPoN8FA.

### Ruling 150 — T2's three Ruling-148 landing choices: the terminal-drafts journey is accepted as a marked standing owner; body_sha is test-asserted; the payload guard forbids exactly ADR-0039 section 3's fold-derived names

(1) ACCEPT the standing journey journey-terminal-drafts as the owner of post-migration PTY drafts (StoreWriter.cs:146), with conditions:
- It has purpose=work. The migration creates it exactly once, idempotently, and StoreOpenReport counts it.
- It carries an origin marker, so readers and T8's binding can tell it from a user-created journey and a later adoption can re-own a draft into a real journey. No non-PTY writer may use it as a default; a test refuses that.
- Ruling 148's amendment text for (3) and (4) is read as naming it.
Requiring the PTY path to name a real journey is rejected for now: it needs the binding T8 owns.

(2) ACCEPT. body_sha equality is asserted by tests on both writer paths, and the trigger refuses NULL and any value that is not 64 hex characters. SQLite has no sha256, and the tests satisfy Ruling 148 (d)'s single home.

(3) ACCEPT the narrowing away from the generic keys state and status: a resource state is a legitimate finding. The recommended five-name list is too narrow, though. The forbidden set is ADR-0039 section 3's fold-derived names (lines 128-129, 151, 190): satisfied, satisfied_by, accepted, eligible, closed, current, stale, ready, has_evidence, proposed. Each is matched case- and separator-insensitively (hasEvidence, has-evidence). One test pins the list to that section, so adding a derived quantity to section 3 means extending the guard. WL-5's per-kind schema may tighten the list, never loosen it.

- request: req-01M58MW81RJP74K274EV8Q6B3M · ruled by: wl-owner-20261018 · at: 2026-10-18T23:18:40Z


## Archive entry 151 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3236-3250; block SHA-256 (base64url, no padding): ol9bXhJen4XLPZbMLtlF5jrrhfokjnGYSTVYe9DIcqs.

### Ruling 151 — Gate policy for drive joins: a finding-level ratchet with the test-backed gates held strict, until hygiene track T13 makes the line green

Option A, tightened. The Owner re-ran run-verify-gates at 7e21707b in a separate detached tree. 15 distinct gates FAIL there, the Leader's 14 plus verify-front-door-exit-evidence (12 findings), and verify-test-run failed for a different reason: it ran past 300 s, where the Leader's run produced no usable result file. So main was red before the drive (confirmed), and the failing set moves with the environment. A ratchet on gate names alone would let a real new failure hide behind a gate that was already red for another reason.

Step 8 of conductor-join passes for a drive join when all of these hold:
(1) Same run, same place. The first parent and the join head run the gate line back to back in the same environment, and both outputs are recorded in the join's audit entry.
(2) Finding level. Every gate that fails at the head also fails at the first parent, and the head's findings for it are a subset of the parent's. A new finding inside an already-red gate is a new red. The diff of findings is recorded.
(3) Test-backed gates are never ratcheted. verify-test-run, verify-terminal-host-exit-paths and verify-project-coverage cannot pass on 'it was red before', because a missing result or a timeout says nothing about the tests. For them, the join's own conductor recount, on full suites with result files kept, is the evidence. It must be green except for census reads reported NOT CHECKED with T12's cause.
(4) The join adds no red. Any gate red at the head and green at the parent stops the join (WL-0's two reds are an example) and goes back to its track.

T13, the hygiene track, is approved and owns the burn-down, each item red-first. Its list is the 15 gates above. For a gate that is pack-owned (under docs/ai-forward-pack/scripts, e.g. ruling-citations reading only rulings.md), T13 fixes the repo content the gate flags, or files the gate defect for the pack as a next step. It does not edit the pack's scripts locally.
The ratchet ends when the line is green on main. From then on, step 8 is strict again. This ruling is reversible: it is a join policy only.

- request: req-01M58MTQWEHY7WSNFXM59QZ7H3 · ruled by: wl-owner-20261018 · at: 2026-10-18T23:28:15Z


## Archive entry 152 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3251-3265; block SHA-256 (base64url, no padding): 5uBKvxSRXeFoJyh2so4p_FueY62zr40IGLOECj0hfcQ.

### Ruling 152 — ADR-0045 amended: T4's D2 (Factory lands Left until T11), D4 (Escape/Previous deleted, US-C1 pinned by a rendered-window test) and D5 (Body column deleted, no-FullWindow as a build fact) are accepted

Option A. Each deviation keeps ADR-0045's intent, and the Patterns Expert and Simplifier adversaries co-signed each one (docs/design/workbench-loops-wl-s.md:132, :193, :206 in the sp3 tree).

The Owner verified D4 at 4b439996. The only production caller of Escape() is MainWindow.xaml.cs:113, inside the Explore-guarded handler that ADR-0045 1(b) deletes. PerspectiveShell.Previous is written at :236 and read only at :301, inside Escape(). The other Previous symbols (IpcContract, WpfHostFocusScope, workbench.previousSurface) are unrelated. In the sp3 tree, no src/*.cs names PerspectiveBody or FullWindow.

Conditions:
(D2) The Left landing is time-boxed. Flipping it to Center is a merge condition of T11, in the same change that docks the notebook in the Center. The build test pins the value, and the Factory row's simplify: marker names T11. Ruling 83's left-dock focus (SH-4.1/SH-4.2) stays pinned until then.
(D4) The previous-perspective slot is re-added only with its first reader, the drill-to-node return of US-C1, by whichever slice builds that return. Until then, US-C1's 'Escape never switches the perspective from a host' is a rendered-window test, and the US-C1 trace names it.
(D5) The reflection and source build test is the ADR's requested build test. Re-adding a full-window body must fail the suite.

This ruling and Rulings 149 and 151 together are ADR-0045's amendment of record for WL-S. The change is reversible.

- request: req-01M58P6FZ03JG8EQ8EW3G12MSA · ruled by: wl-owner-20261018 · at: 2026-10-18T23:41:56Z


## Archive entry 153 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3266-3277; block SHA-256 (base64url, no padding): nac9x78JDyMGeveELKkKwTmZcP2lNFAtkzo_Tkf6Zxw.

### Ruling 153 — verify-ruling-citations stays ratcheted, with only the findings the addendum-c register answers filtered out; erratum to Ruling 152

Neither option as posed. Excluding the gate wholesale would also hide a citation of a ruling that exists nowhere, which is the defect the gate exists for (class ID-A). Ratcheting it unfiltered refuses every ruling this drive makes, because the gate reads only docs/notes/rulings.md while the Owner rules into docs/notes/addendum-c-council-rulings.md (Ruling 148 onward).

So the comparator drops exactly one class of finding from verify-ruling-citations, on both sides of the ratchet: a finding 'Ruling N is cited ... no heading in docs/notes/rulings.md defines it' where docs/notes/addendum-c-council-rulings.md has exactly one '## Ruling N' or '### Ruling N' heading. Every other finding of that gate still ratchets. That includes a number cited and defined in neither register, and a number defined twice. The filter, and the count of findings it dropped, are recorded in each join's audit entry. It ends when T13 resolves the register mismatch: either the pack gate learns --register, filed as a pack defect, or the repo adopts one register.

On verify-workbench-v2: the comparator fix may normalise only the tree-root path prefix. Record that fix in the join's audit entry. No other normalisation is allowed without a ruling.

ERRATUM to Ruling 152: its last paragraph should read 'This ruling and Ruling 149 together are ADR-0045's amendment of record for WL-S'. Ruling 151 is the join gate policy and does not amend ADR-0045. Ruling 152 is otherwise unchanged and is not edited in place.

- request: req-01M58PX7A6BXNH5TP6RHEHTMWE · ruled by: wl-owner-20261018 · at: 2026-10-18T23:53:12Z


## Archive entry 154 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3278-3288; block SHA-256 (base64url, no padding): YLe3KUMQPg0_dr-5SiAKIFLrfft1yJW4uRPsM35BZ4o.

### Ruling 154 — T13's two gate exemptions are accepted: the machine-path opt-outs as written; the two proposal mockups only with a non-colour floor kept on them

(2) verify-no-machine-paths: ACCEPTED as written. .agents/requests.jsonl is the append-only coordination ledger, and .agents/sessions/copilot-main-watch.md is a verbatim transcript. Rewriting a recorded path would falsify the record. The opt-out is the route the gate names, and it covers only those two capture files, so authored files and source stay checked.

(1) verify-ui-craft-floor: ACCEPTED WITH A CONDITION. The Owner read tools/verify-ui-craft-floor.py in the T13 tree. A name in LEGACY_ADVISORY is NOT SCANNED at all (lines 52, 96), so the exemption also drops the accessibility and structure rules on those pages. Its stated reason covers only the palette. The 11 measured Majors are all design-system-color, so the reason is sound for that rule and for no other.
Condition, before T13 joins: workbench-design-language.html and factory-workbench-notes.html stay scanned. Every Major finding on them other than design-system-color still fails, either by a per-rule exemption or by a test asserting that every Major they produce is design-system-color. Their promotion trigger stays as written: they become fully gated when the workbench design language is adopted into DESIGN.md, or when the pages are retired.

Audit-capture: the Owner's two entries are corrected by superseders al-01M58WCRBWDKPAEBZKBEEMMCN8 and al-01M58WCRGVJK5X7QK9SYP37AG2. The project-coverage CI step stays out of T13's scope as the Leader decided. It is a next step for the user, because it changes what runs on every push.

- request: req-01M58WAMA58T3GFHN8E5P0PT9T · ruled by: wl-owner-20261018 · at: 2026-10-19T01:28:48Z


## Archive entry 155 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3289-3305; block SHA-256 (base64url, no padding): T5E9yWxCxdCezfrX0rCrqiihDOCh4W2nxrI1ssnQhYU.

### Ruling 155 — T4 joins: SolutionTreeChordTests' real-input probe is not checked on an unattended desktop on either side; the reveal routing and the Understand landing are proven without it; an attended run is owed to the user

Option A. Option B was attempted. The Owner ran SolutionTreeChordTests on the merged T4 commit 5979a7ff in a separate detached tree. It failed the same way: 'foreground not held; SendInput would prove another window', probe exit 2. The desktop is unattended overnight, so the probe refuses before it tests anything. It does the same on origin/main 3e1bd2ae without T4. On this machine tonight it is NOT CHECKED, not red, and it gives no evidence either way.

What T4 changed is proven without real input. On 5979a7ff the Owner ran:
- SolutionTreeSurfaceTests, NodeViewMenuTests and EntryPointsSurfaceTests: 32 of 32 pass. SolutionTreeSurfaceTests.cs:398-400 drives Ctrl+Enter through the tree's key handler and gets a GraphNeighbourhood activation.
- PerspectiveShellTests and PerspectiveLayoutSlotTests: 39 of 39 pass. They include the Understand landing, which is Center = the one graph canvas (SolutionTreeSurfaceTests.cs:645-657, Ruling 140).
The probe adds only real keyboard routing through the window. T4 does not change that routing, and its result is environmental on both sides.

Conditions:
(1) T4's join audit records this ruling and the probe's NOT CHECKED reason.
(2) An attended run is owed to the user: from [REDACTED:checkout], nothing else focused, dotnet test tests/AiDe.App.Tests --filter FullyQualifiedName~SolutionTreeChordTests. It goes in the morning summary next to the WL-0 GUI demo. If it fails while foreground is held, T4 is reopened.
(3) An unattended foreground refusal of this probe never counts as a pass in a later join. It is excused only when it also refuses on the first parent in the same environment, and is recorded the same way.
(4) Feed the 'foreground not held' class to T13's successor: the probe should report NOT CHECKED with its cause rather than fail, matching the census pattern (Ruling 151, T12).

- request: req-01M595E2W3YNRRCXEKMCKA3YTQ · ruled by: wl-owner-20261018 · at: 2026-10-19T04:08:29Z


## Archive entry 156 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3306-3328; block SHA-256 (base64url, no padding): 3zrmQn6sgx8HEhri_U2hUyuQanLEeo8zp0rUYZvPzbM.

### Ruling 156 — Ruling 148's adoption actor lands as a v3 expand-only column notebook_dim.adopted_by with one trigger, in the first slice that offers adoption; until then the store refuses adoption; invariant 5 is accepted

Option A, with invariant 5, not the default's 1-4. The Data and Persistence review is PASS-WITH-CONDITIONS for shape (a), and the Owner checked its evidence on main.

What the Owner checked:
- ApplyMigrations runs only m.Version > from (WorkspaceStore.cs:206), so an edit to the pinned V2Sql (WorkspaceSchema.cs:230) would never reach a migrated file. It is BLOCKED, as Ruling 148(f) already requires.
- disposition_fact's subject_kind and kind CHECKs (WorkspaceSchema.cs:336, :348) are v2 table CHECKs and cannot be extended. So shape (b) also needs a v3 migration and gains nothing over (a).
- trg_notebook_legacy_flag (WorkspaceSchema.cs:413-418) still admits a version>1 row with legacy=1 while no legacy=0 row exists.

The decision:
(1) v3, expand-only: ALTER TABLE notebook_dim ADD COLUMN adopted_by TEXT NULL. One BEFORE INSERT trigger, raising AIDE-STORE-ADOPTION-VIOLATION, refuses five cases, each with a red test through Microsoft.Data.Sqlite:
  - a NULL or blank adopted_by on the adoption row, a version>1 row that sets owner_journey_id from NULL;
  - adopted_by on version 1;
  - adoption into journey-terminal-drafts (Ruling 150(1));
  - a second adoption of the same notebook;
  - an adoption row with legacy=1.
The v3 text is frozen like v2, with a fresh-versus-migrated test. Invariant 5 is the explicit tightening: Ruling 148 (3) and (c) make adoption the single 1-to-0 transition, so an adoption that leaves legacy=1 is a contradiction, not a case to admit.
(2) Backfill writes nothing; existing rows report 'actor not recorded' through StoreOpenReport. Rollback is the snapshot restore, plus a tested down step.
(3) Timing: v3 lands in the first slice that offers adoption, red-first in that slice. Until it lands, AppendNotebook's adoption branch refuses with a stable code, so no unattributed adoption is ever written. If T8 or any WL-1a track must write a notebook_dim row with version>1 that is an adoption, v3 lands inside that track first.
(4) This discharges how Ruling 148's tracked obligation (the adoption actor at T8's binding) lands. T8's brief carries the refusal, and the adopting slice's brief carries v3.

- request: req-01M59C8HM5DG2YX6XHPHE4SJXZ · ruled by: wl-owner-20261018 · at: 2026-10-19T06:06:44Z


## Archive entry 157 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3329-3346; block SHA-256 (base64url, no padding): lPYAdBVRioXjJKyskbJgnnGQ6Ds1_cvld-Kf6g_PjAs.

### Ruling 157 — Run-log identity: the local log keeps the adapter's account email and organization as a recorded residual; the control is at the commit boundary, as brief rule 15 AND a gate now, because the repository is public

Option B, with the gate brought forward to now. It replaces the default (rule 15 only).

Why not A: ADR-0042 section 6's ingest redaction covers credentials, and the run log is local to a single-user tool. That matches the recorded single-user-local posture: security stays at the spec floors, and residuals are recorded, not mitigated. Widening ingest redaction to identity would change ADR-0042's scope for a threat this tool does not face locally.

Why the gate now: gh repo view reports timianmalloo/ai-de as PUBLIC. A real-lane run log copied under docs/proof/ and pushed publishes the account email and organization. The commit boundary is therefore the only exposure that matters. A prose rule alone is a memoir (CI6).

The Owner checked, on origin/main and on wl1a-attempt-host-n2 (53d529ce): no tracked file contains the account email. The only email-shaped string under docs/proof/ is the placeholder [REDACTED:email] (compile-pin-spike.md:93).

The decision:
(1) Local run logs keep the _auth/status_update identity values. This is a recorded residual in the WL-1a Proof Pack and in docs/proof/workbench-loops-support/hygiene/residuals.md.
(2) Brief rule 15, now: a real-lane proof copy scrubs identity values to placeholders and records the original's sha256 and the scrubbed field names.
(3) A gate, now, before any further real-lane proof is committed. It is a small hygiene track, red-first, wired into run-verify-gates. It refuses an email-shaped string in tracked files under docs/proof/ and .agents/, with an explicit allow-list: *@example.invalid, example.com and example.org, and GitHub users.noreply addresses. Its self-test plants one real-shaped address and shows it refused.
(4) Option C's ingest redaction stays available if the tool ever becomes multi-user or uploads logs. Record that as the upgrade trigger.

- request: req-01M59DPQZM7BQ4CRNDQ7DVQE3D · ruled by: wl-owner-20261018 · at: 2026-10-19T06:32:12Z


## Archive entry 158 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3347-3358; block SHA-256 (base64url, no padding): IOJDXZCAd7740S4cze7Lcc_DbXsL8W1oVNAN1oUCsQ0.

### Ruling 158 — Ruling 157's allow-list adds the one exact address [REDACTED:email] (the required commit-attribution trailer); Ruling 156 reads as T8 applied it

Option A. The Owner counted every email-shaped string in tracked docs/proof/** and .agents/** on origin/main. There are 7 instances of [REDACTED:email], all in the brief files under .agents/briefs/workbench-loops/, and 1 of [REDACTED:email]. There are no others. [REDACTED:email] is the public no-reply address of the attribution trailer every commit in this drive must carry. It is a service address, not an account, so it identifies no person.

The allow-list gains that exact address only: an exact match, not the anthropic.com domain. The gate's self-test adds one case showing a different @anthropic.com address is still refused. Option B is rejected, because removing the trailer from the briefs would make each track reconstruct it from memory.

On Ruling 156: T8's change to the adoption step in the 3 older Core tests, so they assert the refusal, is the correct reading. Ruling 156 makes the store refuse adoption until v3 lands. The positive adoption assertions move to the v3 slice as an obligation, and they come back red-first with v3.

T8 node 3's seam in T5's ConductorEntry and CompositionRootLedger is agreed, because T5 is finished. It is held within rule 16's three items.

- request: req-01M59E463DZEPBDFCRBPS7C7AX · ruled by: wl-owner-20261018 · at: 2026-10-19T06:38:58Z


## Archive entry 159 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3359-3370; block SHA-256 (base64url, no padding): UEP1FD5H0rY_cBXr6yMxIEIsIiDx1fMhQeYqOCofW-4.

### Ruling 159 — A window that cannot open the workspace's AttemptHost refuses Send with a stated reason; no turn ever runs unrecorded as an attempt

Option A. Option B is rejected because it breaks ADR-0041's load-bearing invariant. Every dispatch is write-ahead, and a turn run directly through GovernedRunHost.RunAsync has no dispatch_key idempotency, no sweep and no Stop rule: at-most-once is lost silently. The current fallback in WorkbenchShell.BindAttemptHostAsync (wl1a-notebook-binding at eb520443) is removed, together with the sentence it announces, which no spec defines.

Conditions, each red-first:
(1) When OpenAttemptHostAsync fails because another window holds the host (AttemptHostTests.ASecondHost_IsRefused), Send is disabled. It shows the state copy 'This workspace's runs are hosted in another window. Send from that window, or close it to host runs here.' The copy is never blank. Read-only views keep working. The disabled Send exposes the reason to UI Automation, by its name or help text.
(2) Any OTHER open failure, not 'held by another window', refuses Send with its own stated cause and a retry. It never falls back to a direct run.
(3) A holder that is gone must not lock the user out. If the holding process has exited or crashed, the next open succeeds, or offers an explicit take-over with the reason shown, and a test proves it. Show the 'hosted in another window' copy only while a live holder exists.
(4) The early-Send race (a turn sent before the host finishes opening) is fixed in T8 node 4 as planned: the composer waits for the open, and is never given a direct path.

- request: req-01M59FX8EAK66B8PQEDQR4TRGN · ruled by: wl-owner-20261018 · at: 2026-10-19T07:11:02Z


## Archive entry 160 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3371-3385; block SHA-256 (base64url, no padding): 5_MFCPNTkK5056dy723uH6UKl7GyHWYzLdymrxDdhHE.

### Ruling 160 — Step 8 drops the pack copy of verify-ruling-citations until PD-1 is fixed; the repo copy tools/verify-ruling-citations.py is held strict; Ruling 153's filter is retired

Option A. The two copies of one check disagree, and the pack copy is known-broken (PD-1): it reads only docs/notes/rulings.md, so every ruling a decision note defines reads as undefined to it. Ruling 153 filtered only addendum-c rulings, so a citation of a note-defined ruling, such as Ruling 38 in T5's handoff.md, still refused the ratchet, though nothing was wrong.

The Owner ran the repo copy on main. tools/verify-ruling-citations.py reports OK: 154 cited, 145 defined by a note, 9 frozen as pre-existing debt (1, 3, 5, 7, 32, 33, 34, 35, 37). Its --self-test passes 5 cases. The Leader read them: case 1 plants an undefined citation and requires the refusal, case 3 refuses a prose-only definition, and a frozen entry that becomes defined must be removed.

The decision:
(1) In conductor-join step 8, docs/ai-forward-pack/scripts/verify-ruling-citations.py is excluded from the ratchet. Its output is still recorded in each join audit.
(2) tools/verify-ruling-citations.py is held STRICT, with no ratchet allowance. It must report OK at every join head and at every Leader pre-push, so leader_precommit.py runs this copy.
(3) Ruling 153's finding filter is retired, because it filtered the pack copy only. Its root-prefix-only normalisation rule stays in force for every other gate.
(4) The 9 frozen rulings stay as recorded debt. The frozen list may only shrink.
(5) The exclusion ends when PD-1 is fixed in the pack and the pack copy reports OK on main. From then on both copies are strict.

- request: req-01M59KAEJ1KF9ZB4X29RN35RTP · ruled by: wl-owner-20261018 · at: 2026-10-19T08:10:07Z


## Archive entry 161 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3386-3400; block SHA-256 (base64url, no padding): dk-xdQ5W4fYCojKZOkjYtgsINQiOVnNlFb1A5sUN3NA.

### Ruling 161 — WL-1a shows each attempt's binding in its turn row (track T16); the slice is not demo-ready until it does

Option A. WL-1a's human-validation column in architecture.md:1503 is 'the scenario above, keyboard only', and that scenario includes 'see the attempt bound to revision/projection_sha/route'. AC-R01a requires that A's attempt keep its submitted input and actual route after an edit to B. Option B would accept the slice with part of its own demo moved out, which the slice table does not allow. The values exist only as data today (NotebookRuns.cs:44-45, AttemptHost.cs:146-147, ComposerSendGate.cs:451/461).

T16, a small Sonnet track, adds one detail line to the turn row's existing disclosure. Copy: 'Sent from revision {n} · request {first 7 of projection_sha} · via {route}'. '{route}' is the route's own user-facing label, the same words the route picker shows, not an internal id. The words are 'request' and 'via': the spec's ubiquitous language calls the projection the prepared request (AC-E04a) and names the route, while 'projection' is an internal term.

Conditions, each red-first:
(1) The values are read from the attempt record via the host (AttemptHost), never from the composer's current state.
(2) After the notebook is edited to revision B, the row of A's attempt still shows revision A's number and request: a test asserting AC-R01a.
(3) The same line is the disclosure's UIA HelpText, with the 7-character fingerprint, and the Name convention is unchanged.
(4) Add the copy to DESIGN.md's copy list (the line at 1204).
The slice is not demo-ready until T16 joins. The demo script includes the step that opens the disclosure and reads the line.

- request: req-01M59MCRFB279FC5CW64MX8AY8 · ruled by: wl-owner-20261018 · at: 2026-10-19T08:29:04Z


## Archive entry 162 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3401-3413; block SHA-256 (base64url, no padding): AYp5lJRR8Ju1DYaXUeRBW_-A59ld_y_zVF-DHqQyCEw.

### Ruling 162 — Ruling 161's {route} is the engine id exactly as the New session sheet shows it, or the existing Terminal surface label for the PTY path, until WL-3's route picker supplies labels

Option A, amending Ruling 161, which assumed a route picker. None exists in src: the spec introduces it in WL-3. The Owner checked what an operator sees today. NewSessionSheetDialog.cs:368 renders account.EngineId as the engine line. AttemptHost.cs:170 stores RouteFingerprint as 'acp:' + EngineId, or 'pty'. SurfaceContentFactory.cs:194 already labels the terminal surface 'Terminal'.

The decision:
(1) {route} = the EngineId the sheet shows, i.e. RouteFingerprint with its 'acp:' prefix removed, e.g. 'claude-code'.
(2) For 'pty', {route} = 'Terminal', the existing surface label in SurfaceContentFactory.cs:194, so no new word is introduced.
(3) Derive both from ONE function that the turn row calls, and add a test pinning that the sheet and the row produce the same words for the same engine.
(4) Any other fingerprint shape renders the fingerprint verbatim, never a guess, and a test covers it.
Option B is rejected: it would mint product copy and a Core field ahead of WL-3's design. When WL-3's picker lands, its label replaces both surfaces through that one function.

- request: req-01M59MJ37YMWR9MKS49VKMWXZ2 · ruled by: wl-owner-20261018 · at: 2026-10-19T08:31:25Z


## Archive entry 163 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3414-3429; block SHA-256 (base64url, no padding): kZEw_jCXUozz9A1iqwoZBwsASX9nYlwmMuY9Mh8N9zo.

### Ruling 163 — A reopened notebook renders its recorded attempts (track T17); WL-1a is not demo-ready until restart shows them

Option A, not the default, for Ruling 161's reason. WL-1a's demo in architecture.md:1503 includes 'restart and see the attempt and its events again' and 'kill the host mid-run, restart, read OutcomeUnknown with last seq/ts'. AC-L01a requires saved content to be recoverable after a restart. Option B would accept the slice with two of its own demo steps moved out.

The Owner checked wl1a-attempt-binding-row. SessionDocumentSurface.cs:174 starts Notebook.Runs.ReadBackAsync, and NotebookRuns.cs:265 assigns ReadBack. The only other occurrences are its declaration (NotebookRuns.cs:118) and the LastReadBack task (SessionDocumentSurface.cs:664). Nothing in src renders ReadBack. The host-level test TheAttemptHostBindingTests ARestartReadsTheAttemptAndItsEventsBack proves the data survives a restart, not that the user sees it.

T17 runs on Opus, in nodes of at most 3 checks each (rule 16), every check red-first and driven through the real notebook surface:
(1) A reopened notebook renders one turn row per recorded attempt, in dispatch order, read from NotebookRuns.ReadBack. No row is invented for a revision with no attempt.
(2) Each restored row shows its outcome. A host killed mid-run renders the existing DeliveryUnknown / OutcomeUnknown wording with the attempt's last seq and ts. Its Ruling 161 binding line reads 'Sent from revision ... · request ... · via ...'.
(3) A restored row's events are reachable from the row by keyboard, the same way a live row's are, and are exposed to UI Automation.
WL-1a is demo-ready only after T16, T16b and T17 have joined. The demo script's restart step shows the restored rows.

T16b's late-receipt refresh on AttemptsChanged is accepted, together with its one granted wiring line. That removes the residual instead of accepting it.

- request: req-01M59P2Y12AGCTY77NJD2AA217 · ruled by: wl-owner-20261018 · at: 2026-10-19T08:58:21Z


## Archive entry 164 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3430-3443; block SHA-256 (base64url, no padding): ijAq_9igVvW4ZN_Vez87QBFL0oZj2X5QAU_R3jW0F6U.

### Ruling 164 — Ruling 163(2)'s last-event line reads 'Last event received: #{seq} at {HH:mm:ss}.' in the thread's existing local time format

Option B: the Owner sets the string, refining option A. T17 is right that no existing copy names a sequence number. The outcome itself already has its words: TurnState.DeliveryUnknown renders 'delivery unknown' plus the cause's own ReasonSentence (DESIGN.md:1380 carries 'Connection lost. The run outcome is unknown.' for the relay-lost cause). So the new line only adds the last event, after that reason.

String: 'Last event received: #{seq} at {HH:mm:ss}.' When no event exists: 'Last event received: not recorded.' The time uses the thread's existing event-time format, local HH:mm:ss (ThreadFeed.cs:483), not ISO-8601: users read times the way the rest of the thread shows them. '#' plus the number avoids the internal word 'seq'. In UI Automation HelpText, the line repeats verbatim.

Conditions:
- One const, revertible, with a DESIGN.md entry next to line 1380.
- It appears only on a DeliveryUnknown (OutcomeUnknown) row, after the cause's reason sentence.
- seq and ts are read from the existing IAttemptHost.SubscribeAsync(dispatchKey); the read-half seam grant is accepted.
- Red-first tests: a killed-host attempt renders the last recorded event's number and local time, and an attempt with no events renders 'not recorded'.

- request: req-01M59QHSNVHVN9HWSBWTXP1XA6 · ruled by: wl-owner-20261018 · at: 2026-10-19T09:23:47Z


## Archive entry 165 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3444-3457; block SHA-256 (base64url, no padding): vze7A2242cb5naLrLeqney0sdKjS9_cNgtGB9DB_0LM.

### Ruling 165 — T17's intermittent IOException is an artefact of the in-process kill: the test awaits the killed launch before its own write, and a deterministic open-writer read test is added (T17c); then T17 joins

Option A. This is case (a) of the Owner's guard. The Owner checked src/AiDe.Core/AgentPlane/RunLogStore.cs: the writer opens FileMode.Append, FileAccess.Write, FileShare.Read (line 64), and the product reader opens FileMode.Open, FileAccess.Read, FileShare.ReadWrite (line 110). So a product read already tolerates a still-open writer.

The failing operation is the test's own File.WriteAllText (AReopenedNotebookRendersItsRecordedAttemptsTests.cs:196). It writes into the log after Close and races AttemptHost.LaunchAsync's finally, which disposes the writer (AttemptHost.cs:702). No product path writes a run log from outside its store. T17b ran 35 times (20 + 15) without reproducing it, against the Leader's 1 in 4. That is recorded as NOT REPRODUCED, not as fixed.

T17c, a small Sonnet track:
(1) The test awaits the killed launch's own completion task before its write. No sleep, no retry, no catch.
(2) A deterministic test where RunLogStore.Read succeeds while a RunLogStore writer for the same path is open and has written. This pins line 110's share mode, so a later change to FileShare.Read or None fails it.
(3) The mixed filter is re-run N≥15 after the change, with 0 failures recorded.
Then T17 joins under Ruling 160. Option B is rejected because the full recount would stay flaky. Option C gains nothing over (1) and (2), since the cause is known by code reading.

- request: req-01M59S63G76ZPF0V8KFMRZ2YGB · ruled by: wl-owner-20261018 · at: 2026-10-19T09:52:18Z


## Archive entry 166 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3458-3471; block SHA-256 (base64url, no padding): R-cEoohuRPTTstbcEWvHgACnTactiAJrSm9rQ69EQaI.

### Ruling 166 — The knowledge-inclusive mode is a per-instance toggle on the graph canvas toolbar beside Group; Ruling 53's 'no in-surface knowledge toggle' clause is amended

Option A, and it explicitly amends Ruling 53. Ruling 53 forbade an in-surface knowledge or architecture toggle on the premise that Explorer was the knowledge surface. Ruling 149 retired Explorer, and in its condition (2) it already asked for a mode of the admitted canvas kind. ADR-0045 section 2 (lines 98-101) defines the representation selector as the admitted Understand kinds following linked selection, and no selector control exists. CanvasSurface and CanvasPage have only the 2D/3D and Group toolbar toggles, which are the existing representation options. A third toggle there adds the least new surface. Option B would make the mode unreachable.

Conditions, each red-first:
(1) A toggle button beside Group, text 'Knowledge-inclusive', UI Automation name 'Knowledge-inclusive mode', exposing the Toggle pattern (aria-pressed in the web page). Both strings are one const each, with a DESIGN.md entry.
(2) Default OFF, so today's docked graph is unchanged. The state is per canvas instance and persists with the layout, like Group.
(3) The toggle drives the existing exclusion seam. Its writer is the ExcludeKnowledge assignment at WorkbenchShell.cs:1386, cited by file:line: the toggle changes that value, not a second filter.
(4) The WL-S end-to-end check: with the toggle on, knowledge and spec nodes appear in the Understand graph; with it off, they do not. It is keyboard-reachable from the toolbar.
(5) Ruling 53's other clauses stand: one graph substrate, one neighbourhood query, no second graph store, no second graph surface.
This also discharges Ruling 149 (2)'s 'representation selector' wording.

- request: req-01M59VQGBWQN4AB0DHWNYE6587 · ruled by: wl-owner-20261018 · at: 2026-10-19T10:37:52Z


## Archive entry 167 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3472-3487; block SHA-256 (base64url, no padding): o8s5Og_8Yv4qlAPJcpHYBof8qoAZaz1e2U6AcFJ7oG0.

### Ruling 167 — An Interrupted turn reads 'stopped by you', as DESIGN.md specifies twice; the product's 'interrupted' outcome word is changed, not DESIGN.md

Option B. DESIGN.md is not stale on one line. Its reply-side outcome-word list (DESIGN.md:1170) names 'stopped by you', and the composer copy list (DESIGN.md:1204) uses 'b1 stopped by you; b2 is waiting — Send it or cancel it'. The spec grounds load-bearing copy in DESIGN.md, and Ruling 164's 'cancelled by you' was modelled on this pattern. The product departs from it: OutcomeWord(Interrupted) is 'interrupted' (SessionThread.cs:289), which flows into TurnCopy.QueuedSentence (:372).

'By you' is literally true. The Owner read the only writer of Interrupted, AttemptHost.cs:964-967: a cancelled reply is Interrupted only under a Stop whose high-water mark it follows, and otherwise it is DeliveryUnknown{relay_lost}. The only stop requests come from the operator's Stop (NotebookRuns.cs:441, :575, :733). The stop check at :726 excludes disposal, and :570 records 'stopped by the operator'. A shutdown or a token cancel never yields Interrupted.

The decision:
(1) OutcomeWord(Interrupted) = 'stopped by you'. The composer line therefore reads exactly 'b1 stopped by you; b2 is waiting — Send it or cancel it'.
(2) The pinned tests (TheQueuedTurnIsOneTurnOfTheStreamTests.cs:133 and any test asserting 'interrupted' as display text) are changed red-first. The TurnState name and the stored DispatchState stay 'Interrupted'; only the displayed word changes.
(3) A guard test: a turn ended by host shutdown or by token cancel alone never renders 'stopped by you'.
(4) The announcement names the ordinal once, per the Cancelled precedent, and UIA carries the same words.
(5) The WL-1a demo script's Stop step expects 'stop requested' then 'stopped by you'. Update the Proof Pack's expected string.
This is a small fix-forward and does not reopen WL-1a's provisional acceptance.

- request: req-01M59VXQ699GXNXYWY5E547PGJ · ruled by: wl-owner-20261018 · at: 2026-10-19T10:40:53Z


## Archive entry 168 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3488-3499; block SHA-256 (base64url, no padding): pwc51Wrp6JpS0oYNcICyWqIOvgsa5gKs3-2ggrsNIkQ.

### Ruling 168 — The thread's 96ch reading measure moves with the notebook to the Center and is held both ways: never clipped, never stretched

Option A, tightened. CodingsLeftExtentTests (tests/AiDe.App.Tests/Workbench/CodingsLeftExtentTests.cs:16-19) pins the thread's measure, ThreadFeed.MeasureWidth: the words column holds at least that measure, plus its 40 px gutter and the body's padding, unclipped. It cites Ruling 83 condition 1 and Ruling 88 condition 3. Ruling 83's Left dock is superseded by ADR-0045 1(a) and Ruling 152's D2 flip. Ruling 88's measure is a property of the thread's text, not of the zone it docks in, so it is retargeted, not retired. Option B is rejected.

The Center inverts the risk. A Left zone could clip the measure, but a Center zone is wide enough to stretch the lines past it. So the retargeted test asserts both, measured on the composed tree at the startup size:
(1) the notebook's words column is at least MeasureWidth plus gutter and padding, with no clipped words, as before;
(2) the column's rendered line width does not exceed MeasureWidth: the measure is a cap, and extra Center width becomes margin, not longer lines;
(3) both hold at the minimum supported window size and at a wide one.
If ThreadFeed does not cap today, (2) is a red-first product change within T11's notebook-kind scope. Node 2's re-scoping of Ruling 83's 19 Left-dock tests to Center, and its deletion of the unreachable 'The session is docked at the left' empty copy with its test (HYG-A), are accepted.

- request: req-01M59W9DMM0YKGB8V72JMZB9CC · ruled by: wl-owner-20261018 · at: 2026-10-19T10:46:57Z


## Archive entry 169 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3500-3511; block SHA-256 (base64url, no padding): Vg4eEHEz5PhyAd8Q9E34THd2TulqWyZwtsO3f83i-Hs.

### Ruling 169 — Ruling 166(2) amended: the knowledge-inclusive toggle is session-only per instance, like Group actually is; persisted per-surface view state is one later designed feature

Option A. Ruling 166(2) asserted that Group persists with the layout without opening it. The Owner checked origin/main. Group is page-local state, 'var grouped = false;' (CanvasPage.cs:133). The layout's Surface record holds only SurfaceId, Kind and Title (LayoutModel.cs:10). The factory builds CanvasSurface with no view state (SurfaceContentFactory.cs:142, per the Leader). So 'like Group' means session-only. This is an Owner instance of DC-NEW-wl-leader2: a ruling asserted behaviour by analogy without reading the analogue.

The decision:
(1) The toggle is per canvas instance, default OFF, and session-only. It resets on reopen exactly as Group does. No layout schema change.
(2) Per-instance non-leak is tested red-first: toggling one canvas instance does not change another.
(3) Persisted per-surface view state (Group, 2D/3D and knowledge-inclusive together) is recorded as one future designed feature, owned by the slice that first needs restored view state. It needs a layout schema change and the Data and Persistence review. Option B is rejected for now, because adding it to one toggle alone would give three view options with three different persistence rules.
The Leader's withdrawal of the 'docked at the left' deletion is endorsed: a drag can still dock a notebook Left, so the copy is reachable and its test is re-scoped. The Console focus-return defect found in T11 node 2 is a real product fix and goes red-first in node 3, as dispatched.

- request: req-01M59X6EFREMF46BDWAN9MGCDJ · ruled by: wl-owner-20261018 · at: 2026-10-19T11:02:43Z


## Archive entry 170 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3512-3523; block SHA-256 (base64url, no padding): 1kolnRmnNsrRIT6BJa2-oZDmMQchDI0qgefs4E0RQo8.

### Ruling 170 — The minimum window width rises from 820 to 840 so the thread's measure fits at the minimum; the minimum is tied to the measure by a derived test

Option A. Ruling 168 (3) fails at the 820x520 minimum by 18.6 px: the turn row gets 706 px, and the measure needs 724.6 (672.6 plus a 40 px gutter plus 12 px padding). The space goes to shell chrome (a 71 px activity bar and 43 px of pane chrome), not to ThreadFeed. The cap already holds (ThreadFeed.cs:616 and :858, mutation red 8976dc86). The Owner searched DESIGN.md, docs/specs/, docs/architecture.md, docs/adr/ and docs/notes/: none pins 820. The only hit is a line-number reference in front-door-ruling-49.md. MainWindow.xaml:11 is the single definition. Option B is rejected, because it relaxes a readability guarantee at exactly the size where it matters most.

The decision:
(1) MainWindow.xaml:11 MinWidth becomes 840.
(2) A test derives the requirement instead of copying the number. At the window's MinWidth, the notebook's words column is at least ThreadFeed.MeasureWidth plus gutter plus padding. Later chrome growth then fails this test instead of silently clipping the measure. A test that only asserts 840 is not enough.
(3) The minimum window size is recorded in DESIGN.md next to the measure, with its derivation, so the one number has one home.
(4) Ruling 168 (3) then holds at the minimum, at startup and at the wide size.

- request: req-01M59Y8DSSMBMFX4G0P42Q8PHC · ruled by: wl-owner-20261018 · at: 2026-10-19T11:22:37Z


## Archive entry 171 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3524-3535; block SHA-256 (base64url, no padding): vdtzFuKLz1L8IF0MVQaFhdfNjLvl11C9eHeY_FG0Zto.

### Ruling 171 — Float is guarded now so no pane can vanish (B), and float/redock is made real in a named WL-S track (A); WL-S is not accepted until a live notebook floats and redocks

Both, in that order. Option B alone is rejected as the slice's answer: architecture.md:1506 makes 'hide/float/redock a live notebook' part of WL-S's human demo, and Rulings 161 and 163 refused to accept a slice with part of its own demo moved out. Option C is rejected because a pane that vanishes and can then be neither moved nor closed (ZoneLayoutService.cs:21-25, :89-93) is a user-visible loss of work surface, not a cosmetic defect.

The Leader's evidence: workbench.floatPane moves the pane to Layout.Floating, WorkbenchAdapter.Render draws only Current.Root, and WorkbenchAdapter.cs:891 abandons read-back of any layout with a floating window. Probe C-float-probe.txt is at 8b190778. The Owner notes that WorkbenchAdapter.cs was last changed 2026-09-13, so this predates the drive. It is an existing defect that the drive's demo surfaced.

(1) Now, small and red-first: workbench.floatPane refuses with a stated cause instead of floating, so no pane on main can vanish. A layout restored with a floating window docks that pane back with a report line, never invisible. Both are tested. The guard lands before any other WL-S join.
(2) A named WL-S track makes float and redock real: render Layout.Floating, let ZoneLayoutService move and close floating panes, and restore floating windows on read-back. Then (1)'s refusal is removed, red-first. If persistence needs a layout schema change, it gets the Data and Persistence review first. If LayoutModel already holds Floating, no new schema is involved.
(3) WL-S's human demo keeps 'hide/float/redock a live notebook'. WL-S is not accepted until (2) lands.

- request: req-01M5A05D964584659GYV9HHE64 · ruled by: wl-owner-20261018 · at: 2026-10-19T11:55:02Z


## Archive entry 172 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3536-3550; block SHA-256 (base64url, no padding): 4J24qtCml253Da0nK7DJDayCVIO-zjIUUxYTT6jM0To.

### Ruling 172 — WL-1a is REOPENED: in the running app a reopened notebook never restores its attempts; fix track T17d off main, red through the real shell path

Option A. The Owner verified it on origin/main. The only read-back call is SessionDocumentSurface.cs:173-176, guarded by 'if (Notebook.Runs.Host is not null)' at construction. WorkbenchShell.cs:3596 calls notebook.Runs.BindHostWhenOpen(...), which starts OpenHostAsync asynchronously (NotebookRuns.cs:170-176), and the document is built right after. So in the product the host is still opening at construction, Host is null, and the read-back never runs. T17's tests bound the host before construction, so they passed without exercising the product order. T11's red 98b5d7e6 measured 0 attempts and 0 turns on revive.

The Owner's provisional acceptance of WL-1a (b99bd839) rested on those tests. It therefore did not cover Ruling 163's restart step in the running app, and the restart step is WITHDRAWN from the acceptance. WL-1a is reopened until T17d lands.

T17d, off origin/main, after T20's join:
(1) red-first through the real shell construction order (BindHostWhenOpen, then construct), never by binding the host first;
(2) the read-back runs when the host becomes bound, whether that is before or after construction, exactly once per bind;
(3) Ruling 163's three checks and the b3 numbering hold in that order;
(4) a test that fails if any restored-turns test binds the host before construction without also covering the async order.
T11 merges main after T17d. Option B is rejected so that the WL-1a fix keeps its own join and proof.

- request: req-01M5A27SFGWMFGHH04VJH6R268 · ruled by: wl-owner-20261018 · at: 2026-10-19T12:31:31Z


## Archive entry 173 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3551-3561; block SHA-256 (base64url, no padding): xO5M0qLwCznqma9N7v_lUrjxolhtg0SXTzDw8uyKoO0.

### Ruling 173 — The prompt kind is kept; design section 4's retirement of prompt into notebook drafts waits until the notebook has all six capabilities

Option A. Retiring prompt now would drop working, specified capabilities. The Owner spot-checked T11 node 8's survey in src/AiDe.App/Workbench/PromptDraftSurface.cs:11-14: the surface transfers a draft to a ready terminal session one way (US-ED6, US-ED7) and persists the body across a restart. Line 53 has the target picker and blocked reason, and line 69 the target ComboBox. The remaining items (opening beside a terminal, the menu entry) are the track's evidence, not re-checked by the Owner, and the Leader's correction that it did not read them is noted.

The decision:
(1) prompt stays an admitted kind. Design section 4 (docs/design/workbench-loops-wl-s.md) is amended: prompt is retired into notebook drafts only when the notebook provides all six (terminal send, target choice, draft kept across a restart, opening beside a terminal, the menu entry, the no-ready-terminal reason), each proven by a test.
(2) Those six are recorded as the retirement's precondition, owned by whichever slice builds them. No partial retirement.
(3) T11's slot migration leaves prompt slots unmigrated, and its report says so.

- request: req-01M5A28A97KF9XW18GX2819ZZR · ruled by: wl-owner-20261018 · at: 2026-10-19T12:31:32Z


## Archive entry 174 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3562-3574; block SHA-256 (base64url, no padding): lt2NoJdRB4IMKvLU3qBWG7ywYt1Qu0PNdkK6GwAvoZg.

### Ruling 174 — A floating window's position is stored in the zone layout as four optional fields, written on move or resize, with the off-screen recovery AC-D01b requires; one T21 node

Option A. US-9 requires a floating pane to return to the display it was on. LayoutModel.cs:100-106 records FloatingBounds for exactly that reason, and says that without it the off-screen guard has nothing to test. AC-D01b (workbench-loops-ux.md:353) and ADR-0045 section 7 (:129) require an off-screen placement to recover to the perspective default. The older pane layout already stores the four values, read all-or-none (LayoutStore.cs:32-33 written, :303-304 read, :318). The zone layout's ZoneStackDto (ZoneLayoutStore.cs:34) has no such fields. That is the gap. Option B would ship floating with a known US-9 failure.

The Data and Persistence review is PASS-WITH-CONDITIONS, with no veto. Conditions, in one T21 node after the guard is removed, each red-first:
(1) ZoneStackDto gains four optional double? fields (X, Y, Width, Height), read all-or-none exactly as LayoutStore.cs:318 does. schemaVersion is NOT bumped, because the change is additive. A test shows an older-shaped file without the fields still loads, and an older binary's reader ignores them.
(2) A writer exists: the dock library's move and resize end events write FloatingBounds. Cite the writer by file:line; a field with no writer is not stored.
(3) On restore, a window whose bounds fall off every current display recovers to the perspective default with a report line (AC-D01b), tested with a bounds rectangle outside all displays.
(4) The null 'floating' load fix from T21 n1b stays.
Mixed-DPI placement remains ADR-0015's airspace-spike obligation, and is not claimed here.

- request: req-01M5A4911PW38Z4E28QBGXMP7P · ruled by: wl-owner-20261018 · at: 2026-10-19T13:06:30Z


## Archive entry 175 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3575-3587; block SHA-256 (base64url, no padding): Jr_Jafa4GxuYjRpg2LEGAqc3QfYw13tkIKQLRiu_gOY.

### Ruling 175 — A Send while a reopened notebook is restoring keeps the words visible and says why it waits; the host-open time is measured; T17d gets one more node

Option B, with the copy set here. Option A is rejected because the Owner read the send path on wl1a-readback (SessionDocumentSurface.cs:596-610). Composer.BeginNextTurn() clears the editor at once, and the turn joins the thread only after LastReadBack completes (AfterTheReadBackAsync). So for an unmeasured time the user's just-typed words vanish from the editor and appear nowhere. That reads as lost input and invites a second Send. Nothing measures the host-open duration today, so the window cannot be argued small.

The decision, one T17d node, each item red-first:
(1) While the read-back is pending, a Send does not clear the editor. The words stay, Send is disabled, and the composer status line reads 'Restoring this notebook's turns. Your message sends when they are back.' When the read-back completes, the turn is admitted with its ordinal after the restored turns (Ruling 163, b3), and only then does the editor clear. One const, a DESIGN.md row beside line 1204, and the same words in UIA.
(2) If the read-back fails or the host refuses, the words stay in the editor, and the status shows that failure's own cause (Ruling 159). Nothing is silently dropped.
(3) Two Sends cannot be queued in that window, since Send is disabled. A test proves exactly one turn is admitted.
(4) Measured by default: the host-open and read-back durations are emitted on the normal path, from bind start to bound and from read-back start to end, with no flag (IO1). The WL-1a Proof Pack records the value seen on this machine.
(5) NoDispatchOutsideTheHostTests:47 is re-scoped to assert the words remain visible with the status, then the row appears with b3 once the read-back completes. That replaces an assertion that a row appears immediately.

- request: req-01M5A55C99CWSEFYBCT7NX0VYT · ruled by: wl-owner-20261018 · at: 2026-10-19T13:21:52Z


## Archive entry 176 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3588-3593; block SHA-256 (base64url, no padding): b9peBCTazLyXealwacsW4LmcTybqDp2rNzDT7gjgkPg.

### Ruling 176 — WL-1b: a checklist's owning journey is its id (checklist_id = journey_id, one checklist per journey), enforced, not merely documented

Option A, with an enforcement condition. ADR-0040:57 requires exactly one owning journey per checklist, and the spec's ownership rule (workbench-loops-ux.md:127) requires an owning context. Neither requires several checklists per journey, so one per journey is an admissible WL-1b constraint (YAGNI), with the precedent draft_id = notebook_id. checklist_obligation_fact has no owner column (WorkspaceSchema.cs:323-332), and option B would make WL-1b a migration slice. Conditions: (1) the alias is stated in ADR-0040's amendment of record (this ruling) and in the WL-1b design; (2) creating a second checklist for a journey is refused with a stable code, never merged silently, and a red-first test covers it; (3) the upgrade trigger is recorded: the first spec story needing two checklists in one journey requires the v3 owner column, with a backfill from the alias.

- request: req-01M5AD6E2KGW7N7RAZKGCZMEY9 · ruled by: wl-owner-20261018 · at: 2026-10-19T15:43:38Z


## Archive entry 177 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3594-3599; block SHA-256 (base64url, no padding): EKg6CiKSOs5kCGXD-uQET-7jb3fisXDQHODxdilFH0c.

### Ruling 177 — WL-1b: no disposition covers a mandatory obligation's evidence gap; 'deferred' keeps acceptance blocked

Option A. ADR-0040 :115-117 defers coverage to a policy whose default is none, and AC-W03b allows only 'an authorized disposition explicitly permitted by policy'; WL-1b permits none. AC-W03c's plan deliverable is met by evidence, not by deferral. The policy is one Core table, AcceptancePolicy.Covers, empty for mandatory obligations, and a test pins it. Adding a kind later is a ruling, not an edit. T23's assume: marker for DR-2 is resolved by this ruling.

- request: req-01M5AD6E7JA61TVJGM32MHCQKP · ruled by: wl-owner-20261018 · at: 2026-10-19T15:43:38Z


## Archive entry 178 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3600-3605; block SHA-256 (base64url, no padding): zYMfUpjfxa0rtcuAPJqjH2rI_wkLFqd9k7kKGLt51hw.

### Ruling 178 — WL-1b: currentness gets ONE definition now; NotebookModel.CurrentnessOf delegates to CurrentnessFold

Option C, bounded. Two definitions of one quantity is a defect signature (DM7), and option B's agreement test would keep both alive. The Owner measured the size on origin/main: CurrentnessFold (src/AiDe.Core/Workbench/Records/Folds/CurrentnessFold.cs) is 52 lines with no caller, and NotebookModel.CurrentnessOf (NotebookModel.cs:210) has one caller (SessionDocumentSurface.cs:1560). In a WL-1b track, red-first: CurrentnessOf becomes a thin call to CurrentnessFold over the same inputs, the stale sentence keeps one const, and the old body is deleted (HYG-A). A test asserts the notebook's stale notice and the checklist's evidence state come from the same fold. Bound: if the fold needs inputs NotebookModel cannot supply without a new store read or IPC, the track stops and brings it back as a seam request, and option B is then the interim.

- request: req-01M5AD6ECD82SXWFSTCXA8EMM6 · ruled by: wl-owner-20261018 · at: 2026-10-19T15:43:38Z


## Archive entry 179 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3606-3611; block SHA-256 (base64url, no padding): QkGiO5Nz0imy4XnKNxmZyY58FzNGwit0O_RWKlvg0fM.

### Ruling 179 — WL-1b: the declared deliverable is the accepted intent revision; the Accepted line names that revision and never claims implementation

Option A. Spec :104 requires acceptance to name the declared deliverable, and AC-W03c requires a plan deliverable accepted without claiming implementation. No v2 column holds a deliverable kind, and option B would be a migration for no WL-1b need. Conditions: the Accepted line names the intent revision by its number (for example 'revision 3'), never says 'implemented' or 'done', and a test refuses an Accepted line that claims implementation. A typed deliverable kind is a later v3 column, if a slice needs to distinguish kinds. T23's assume: marker for DR-4 is resolved by this ruling.

- request: req-01M5AD6EH3Y1VE7BGNGM5KHJHH · ruled by: wl-owner-20261018 · at: 2026-10-19T15:43:38Z


## Archive entry 180 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3612-3630; block SHA-256 (base64url, no padding): YyLNdfYOWOWc2dW98S0YJBf6N4C3KjqvMDsyCTQOTJ0.

### Ruling 180 — AC-W01a: goal and done criteria are prefilled by the model by default; new sessions open in agentic-advisory when Ruling 68's gate 1 admits, the compile-mode control is exposed, and a kept line is kept; amends Ruling 68's default only

Option A. The user stated the requirement directly after the WL-1a demo: 'i should not be the one filling in goal and done criteria - that should come from the LLM analysis of my prompt'. AC-W01a (workbench-loops-ux.md:146) requires goal, completion conditions, exclusions and scope to be 'derived/prefilled where possible, editable inline and visible before submission'.

The capability exists but is off. The default is CompileModes.MechanicalOnly (SessionConfig.cs:136, Ruling 68). SessionConfigStore.SetCompileMode (:342) has one caller in src, ParallelSessionFlow.cs:120, which copies the parent's mode, so no user can turn it on.

Ruling 68 makes agentic-advisory selectable once gate 1 holds: the pin spike artifact exists with an adapter sha equal to the installed adapter's. The Owner checked this machine. %USERPROFILE%/.aide/proof/compile-pin-spike.json exists, and the installed acp-agent.js sha256 is c22424c297429378166524b59ee6bed239c999a420ad0dd06571b768efa7525b, the pinned value (ADR-0035, compile-pin-spike.md:58). The rung is therefore admitted here. This ruling amends only Ruling 68's DEFAULT. The full 'agentic' rung stays behind the 50 scored plus 50 holdout floors.

Conditions, each red-first:
(1) A new session's compile mode is agentic-advisory when gate 1 admits, and mechanical-only otherwise. The settings row states which, and why (C3).
(2) The compile-mode control is exposed in session settings with keyboard and UIA. Choosing mechanical-only is always allowed.
(3) Derived lines are visibly marked as suggested and editable inline (AC-W01a). They count only when kept. Keeping one writes it into the draft, so it survives the next prepare and a restart (C1, fixing ComposerSurface.cs:1543-1546).
(4) The cost is shown: each advisory call's spend reaches the existing compile-cost line, and the first 50 advisory calls' cost and latency are read and recorded (C4).
(5) Currentness reads projection_sha from stored rows inside T27 under Ruling 178 (C2).
(6) The existing eval, tools/compile-eval with ADR-0036's floors, runs in the track, and the AI-systems lens's conditions are carried as written in docs/notes/wl-dr-prefill-goal-done.md.
Option B would leave the user filling the fields by default. Option C contradicts the stated requirement.

- request: req-01M5AE9DXW4KNPPMBJB385J14P · ruled by: wl-owner-20261018 · at: 2026-10-19T16:01:57Z


## Archive entry 181 (new)

**Archival metadata (new; register entry):** Source: commit 4dd359271337ab797006b56a14b3565f0975ca78; docs/notes/addendum-c-council-rulings.md; blob 89a57835ca1d37015617ac50845c3deb1f089a11; inclusive lines 3631-3642; block SHA-256 (base64url, no padding): YFGFfXHlm6KYj53tk2Q-weMERJRHp1muOSYzfuBQ63E.

### Ruling 181 — After a submit the compiled field keeps showing what was sent, headed 'Compiled prompt — sent as b{n}', display-only, until the next keystroke; it can never be resent

Option A. The user expected to see the compiled prompt in the compiled field after submitting it. T28 verified why they could not, on branch wl1a-compiled-field (e3ec0278). A submit consumes the draft: NextBlock sets RenderedView = null (ComposerSendGate.cs:230), and the field is written only from RenderView over the now-empty draft (ComposerSurface.cs:1224-1225). Measured: 69 characters before the submit, 0 after. Ruling 96's inferred layout cause is ruled out. Nothing is lost, since the sent bytes are on the turn row's 'Compiled prompt of b{n}' disclosure. Option B would answer the user's expectation with an empty field.

The decision, red-first through the user's real gesture (type, then Ctrl+Enter, then read the open field):
(1) After a submit, the field shows the sent turn's compiled text, headed 'Compiled prompt — sent as b{n}', until the next keystroke in the editor. Then it returns to the live view of the new draft. One const for the heading, a DESIGN.md row amending line 879's 'exactly the outgoing text' to name this state, and the same words in UIA.
(2) RESEND GUARD, hard: the shown text is display-only and never reaches RenderedView. Sending uses 'RenderedView ?? RenderView(draft, template)' (ComposerSendGate.cs:347), so a leak would resend b{n}. A test asserts that a second Ctrl+Enter immediately after a submit, with no keystroke, sends nothing and leaves the turn count unchanged.
(3) Ruling 96's tests are re-driven through the gesture (phase 2). TheWriterKeepsItsRoomTests.cs:107-142 passing as an empty string equals an empty string is the defect class DC-NEW-wl-t28-compiled. The class gate is n3: a content oracle on a user-visible field must drive the user's gesture, not set up the fixture directly.
T30 (Ruling 180) follows on the same file after this lands.

- request: req-01M5AEZY8REW390YCZ0SBRFRTX · ruled by: wl-owner-20261018 · at: 2026-10-19T16:13:29Z

### Ruling 32 — Ordered template catalog sources

Archived implementation decision from the accepted plan; original council return not recorded.

Source: `docs/plans/conductor-front-door.md` at commit `607c131fa4450cd22f3ffc15c10a313be455e030`, Git blob `09b1d8c17c300d83a4e61ca0f583133ccd63024c`. Lines 174–176, SHA-256 `e0a6390460eaf17217e07d6d2c0a857f89061f17e9d19d2f0f8631d609d92ab5`.

Exact excerpt:

```markdown
- Catalog **sources are an ordered descriptor list** — built-in and workspace in Phase 1; pack and
  personal append later **without editing the loader** (**Ruling 32**: this falls under Ruling 26(i),
  *not* Ruling 22, whose "picker sources" are the mention picker's alone).
```

### Ruling 33 — Separate the WebView2 hosting spike from the production composer pin

Archived implementation decision from the accepted plan; original council return not recorded.

Source: `docs/plans/conductor-front-door.md` at commit `607c131fa4450cd22f3ffc15c10a313be455e030`, Git blob `09b1d8c17c300d83a4e61ca0f583133ccd63024c`. Lines 123–130, SHA-256 `e14e1e05154eb56e8b3b02d42de0938b8aed38dd8219b580d55088fde68a23b6`.

Exact F1 excerpt:

```markdown
**Ruling 33 — F1 proves HOSTING, not the production artifact.** The committed bundle exports only
`{ makeComposer, makeSourceViewer }` and **contains no picker at all** — no `@codemirror/autocomplete`
import, no file/graph source. So it is the **spike's** bundle, and any production need (the mention
picker, a `Ctrl+Enter` keymap, a single-line `mentions` field) forces a rebuild **even with zero new
packages**: the trigger is the entry file, not the package list. **F1's exit is therefore "the spike
bundle renders inside real WebView2 over the virtual host".** The **production bundle is built
exactly once, in F4**, after the field-widget inventory is fixed, and hash-pinned then. **The spike's
SHA-256 `ee3d19a4…` is spike evidence and is never cited as the production pin.**
```

Exact F4 excerpt, same blob, lines 260–265, SHA-256 `c9ac1b809f58157424dc8346e979e878fe71f1cdea76aa93e5e9907c7fc3a938`:

```markdown
- **The field-widget inventory** (Ruling 33): `mentions` and `long-text` render in the composer's
  `EditorView` with the composer's extension set; **`text`, `list`, `enum`, `budget` are native HTML
  controls with no CodeMirror instance.** *Fails if:* a per-field editor is created for the four
  native types.
- **The production bundle is built once here** and hash-pinned, after that inventory, with its
  recorded command and SHA-256 (Ruling 33).
```

### Ruling 34 — Preserve the non-assist shape switch and its exact round trip

Archived implementation decision from the accepted plan; original council return not recorded.

Source: `docs/plans/conductor-front-door.md` at commit `607c131fa4450cd22f3ffc15c10a313be455e030`, Git blob `09b1d8c17c300d83a4e61ca0f583133ccd63024c`. Lines 254–259, SHA-256 `e7183c10863cf60860e14f793c0d4ef1511a5fd217d7dad3ad2d1c7e8c99e5a2`.

Exact excerpt:

```markdown
- **R15 b2 is RE-BASED, not vanished** (**Ruling 34**). Its three halves resolve separately: the
  **assist-powered** promote is Phase 3 (Ruling 27); the **conductor-drafted** reply needs
  `ConductorHost`, Phase 2; and the **non-assist residue survives here as R19 bullet 3's shape
  switch**, with the goal-block direction named explicitly — **free-form → goal-block → free-form
  restores the original draft byte-identical, and goal-block → free-form yields the compiled text.**
  Red-first. *Fails if:* a round-trip loses a field, or an assist call is made.
```

### Ruling 35 — Scope an installed YAML dependency to the template loader

Archived implementation decision from the accepted plan; original council return not recorded.

Source: `docs/plans/conductor-front-door.md` at commit `607c131fa4450cd22f3ffc15c10a313be455e030`, Git blob `09b1d8c17c300d83a4e61ca0f583133ccd63024c`. Lines 159–172, SHA-256 `37523cfcb1461a0b397507535a2522998a05eeac550d3d3e929d661609b771a5`.

Exact excerpt:

```markdown
- **Template frontmatter takes an installed YAML dependency, scoped to the template loader**
  (**Ruling 35**). B3.1 uses **multi-line plain scalars and flow mappings**, and the repo's two
  hand-rolled subset readers each carry a `simplify:` marker whose upgrade trigger **B3.1 fires
  exactly** — `KnowledgeFrontmatter.cs:30-32` ("a consumer needs nested or multi-line values") and
  `BoundedContextMap.cs:61-63`. **A third hand-rolled reader is refused**; `KnowledgeFrontmatter.cs:20-23`
  already records why ("two copies of a format parser is two things to drift"). **JSON frontmatter is
  also refused** — it would extend B3.1 rather than read it. Ruling 23's ladder argument does **not**
  transfer: its ground was *no hand-editability rationale*, and B1/B3.2/B7 state that rationale
  explicitly for templates. Ruling 28 (config = one serialization) is unchanged.
  *Fails if:* a third subset parser appears, or deserialization uses tag-driven type resolution
  rather than the schema type. **The `.csproj` edit belongs to this node alone** — it is the one
  shared derived surface with F0/F1.
- Migrating the two existing subset readers onto the dependency is a **recorded next step**, not this
  slice.
```

### Ruling 37 — Approve the Phase 1 front-door implementation plan with conditions

Archived implementation decision from the accepted plan; original council return not recorded.

Source: `docs/plans/conductor-front-door.md` at commit `6dca07b57f4345bafdc20077845cd5c405d6e0ea`, Git blob `51ab90c808d85aa1caf429f6092480f3ae8c6d0d`. Lines 29–58, SHA-256 `03a008f996505b2cfe6c22cabaab7a774a504f9f9bff3544541efd8aad26488b`.

Accepted plan records six conditions; only the head join is explicitly numbered. Original council return and separate ordinal mapping not recorded. This is limited to the named Phase 1 plan.

Exact excerpt:

> ```markdown
> **APPROVED — Ruling 37**, 2026-09-10, at width 3, with F2 promoted to opus and six conditions.
>
> ## The head-join rule (Ruling 37 condition 1)
>
> Width 3 holds **on the code**: `src/**/Sessions/` does not exist, `AiDe.Core.csproj` carries no
> `Compile Include` (SDK globbing, so new files never touch it — only FT's `PackageReference` does),
> test projects glob likewise, and FT consumes nothing F0 emits.
>
> **But "no shared authored file" is false at the JOIN**, and that is what this plan was missing.
> F0's R14 b2 lint and F1's C5 **both add a step to `build.yml`**; all three nodes **append
> `docs/audit/audit-log.jsonl`**; all three **regenerate the derived views**. These are *join-time
> textual collisions, not a serialising edge* — so F0, F1 and FT stay parallel and the join is
> handled once:
>
> **The head join is one conductor-owned merge commit.** Keep **both** `build.yml` steps ·
> merge the audit log with `tools/merge-append-only-log.py` and **record its "0 dropped" line** ·
> regenerate derived views · run the **full gate set bare** on the merged tree · `dotnet build` is
> the detector for any `AiDe.Core.Sessions` type-name collision.
> **F2 does not dispatch until this passes.**
>
> ## Further conditions of approval
>
> - **Every spawn records §9.3 routing** — `{mode, standing_cited?, constraint_bound?,
>   alternatives_rejected[]}`. That record *is* the allocation, not a note in a plan.
> - **Security's two unplanned items are clauses:** any committed bundle (F1 spike, F4 production) is
>   built with `--legal-comments=eof`, and **`THIRD-PARTY-NOTICES.md` gains a CodeMirror section** —
>   it exists today with **zero** CodeMirror mentions. And **F4 opens with a Security convening on the
>   composer's page→host message vocabulary, before the send seam is written**, verdict attached here.
> - **115 is a circuit breaker.** If it fires the node **stops and returns to the Owner with actuals**
>   — it is not extended in-lane.
> ```

<!-- End of recovered archive entries (new register boundary). -->
