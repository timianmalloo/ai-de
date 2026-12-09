---
id: forensic-review-rev110-proof
title: "Proof: forensic review at beae78d1"
type: proof-pack
status: current
owner: "@timianmalloo"
tags: [forensic-review, proof, release]
links:
  - { to: forensic-review-rev110, rel: documents }
  - { to: proof-workbench-loops-wl-0, rel: relates-to }
  - { to: proof-wl-focus-oracle-route, rel: relates-to }
  - { to: release-plan-ai-native-ide, rel: relates-to }
review-by: 2027-01-09
summary: "Commands, source oracles, independent challenge, and residual limits of the revision 110 repository assessment."
---

# Evidence for revision 110

Reviewed `beae78d18daa6632374106b8905bb4ec1575963e`. The primary checkout had unrelated untracked
files; only the tracked pin was used for the baseline. The default branch and SHA agreed across
git transport and the GitHub branch API. No hosted workflow was dispatched.

| Claim / requirement | Evidence and oracle | Confidence / limits |
|---|---|---|
| Baseline .NET pin | Invoking `dotnet --version` at the repo root failed SDK resolution for `10.0.303`; SDK list contained 8.0.428, 9.0.321 and 11.0.101. From the external session directory, `dotnet --version` selected 11.0.101 and `dotnet test <review-tree>\AiDe.sln -c Release` built and ran the `net10.0` and `net10.0-windows` projects. | **Verified, alternate-SDK run.** Does not qualify the repository pin or release packaging. |
| Core/App outcomes | Core: 3,119 passed, 3 skipped, 0 failed (TRX and console). App: three reported skips and two 90-second `TheCompileModeControlTests` timeouts before stopping the local suite, at source lines 54 and 117 (`Sta.Pump`). No final App counts. | **Verified partial baseline.** Build outputs and working files used the linked tree, but the test host shared the machine/desktop. No isolated repeat or pinned-SDK attribution. |
| Missing hosted pin and alert mismatch | `gh run list --branch main --commit <full SHA>` returned `[]`. `.github/workflows/main-status.yml:30,39,47–50` shows the event mismatch. `git show 0a9dad68` ties it to the deliberate preservation policy change. | **Verified historical lookup and source.** A later hosted run can change the first fact. No alert delivery or live hosted probe was attempted. |
| WL-0 Core root causes | The [original red/green pack](workbench-loops-wl-0.md) and `01527266` show the reproduced failure and joined fix. Filtered `DirtyEditSurvivesReindexTests` plus `EveryOperationFitsTheFrameTests`: 6 passed. The first fails on old symbol retention; the second fails on a full-frame budget violation. | **Verified rerun and recorded red.** Folded WL-0 GUI steps were accepted at `52f83032`; independent freshness detection is distinct. |
| Original intent/remaining wave dispositions | Read original spec at `bc50c418`, admitted Addenda and D-1 ruling, frozen plans, and `.agents/briefs/workbench-loops/obligations.md:111–114`. Compare each positive status with source/join/proof. A draft, wrong revision, or narrow proof cannot count as full acceptance. | **Verified records; flagged attendance and full acceptance where no matching receipt was established.** |
| Source architecture and trust boundaries | Follow default `MainWindowViewModel` → `ShellBootstrap` → daemon; `WorkbenchShell` → `AttemptHost` → workspace records and harness; `AiDe.Mcp/Tools.cs` schema and dispatch. Verify that an apparent graph tool or live telemetry path has a shipped normal-path registration. | **Verified source; no live provider/security claim.** |
| Documentation baseline | `docs-graph.py inventory` on the clean pin: 660 nodes, zero structural defects and zero index drift, 372 suggestions (148 flags, 224 stale). Primary checkout's extra `docs/daydream/index.md` failed frontmatter validation; it is excluded, not “fixed.” | **Verified.** Suggestions are not structural failures; status of underlying artifacts is not inferred from expiry alone. |
| Explorer publication boundary | The pin already has 100 eligible HTML files, matching `SURFACE_LIMIT` in `docs-graph.py`. Derivation refused the three additional standalone companions. The new review, backlog, and proof are published as graph-indexed Markdown; existing HTML surfaces and the limit are unchanged. | **Verified refusal.** Adding a permanent HTML companion at this limit needs a separate scope decision. |
| Existing gate coverage | Preservation policy, vendored byte/provenance gate and vendored advisory gate ran successfully. The advisory check re-scanned one named JS lockfile; no advisories returned. | **Verified within these gates.** Does not qualify every dependency, prove preservation alert delivery, or replace a package provenance run. |

## Trust and release rollup

| Boundary | Located control | Residual qualification |
|---|---|---|
| Untrusted workspace and local peer | Static project reads, owner-scoped pipe, workspace lock, scope generation and serialized reply bound | Independent freshness, package update/rollback, and representative scale remain. |
| Embedded content and model execution | Embedded readers have a distinct containment policy; compile/on-ramp differs from general harness tools | No live third-party connector/egress, signing, installed native host, or provider-side data retention certification. |
| Durable facts, envelopes, attempts and observation | Append-only events, deterministic folds and recorded attribution are separate from model judgment | Replay/migration across installed old binaries, operator consent/readback and watcher retry remain separate gates. |
| Release evidence | Source build/probe/publish paths and prior workflow artifacts | Exact-SHA hosted build and alert delivery missing; lock/pin policy mismatch remains. |

## Execution graph and limits

Plan: pin snapshot (mechanics) → {baseline and inventory (mechanics), original/roadmap traces
(reasoning)} → reconcile and write (reasoning) → independent challenge (review) → regenerate,
read back and hand off (mechanics). Real dependencies: source snapshot, test/read outputs,
review corrections, then artifact generation. Serial equivalent: seven unit-cost nodes;
**Inferred** work 7, span 5, available width up to 3, `T₃ ≤ 5.67` unit slots. Units are node
weights, not measured time. Subagent width was two at once, then one independent evidence
check. No retries by default; branch deadline 10–15 minutes, fallback is an explicit unknown
rather than accepted status. Deduplication drains a finite inventory of IDs and wave rows.
The independent challenge restored the historical attended receipt and narrowed the D-1 claim.
No remediation, live deployment, or decision to restart a held wave was part of the graph.
