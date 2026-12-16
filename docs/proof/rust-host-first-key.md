---
id: proof-rust-host-first-key
title: "Proof: first-key routing on hosted Windows"
type: proof-pack
status: current
owner: "@timianmalloo"
tags: [rust, windows, terminal, qualification]
links:
  - { to: spec-rust-workbench-execution-goal, rel: relates-to }
  - { to: arch-rust-workbench, rel: documents }
  - { to: coordination-rust-workbench-port, rel: relates-to }
review-by: "2027-01-11"
summary: "An isolated hosted Windows job proved the Rust example's one-key route to an owned synthetic child and refusal on an actual selected-child launch failure."
---

# First-key routing on hosted Windows

**Verified for the synthetic W1 candidate, not for the full native shell.** The [hosted run](https://github.com/timianmalloo/ai-de/actions/runs/48938880887/job/150518758227) checked out revision `66417a71be3286344b4e817b801bc04bce3f2504` on a standard `windows-2025` x64 runner (observed image `windows-2025-vs2026`). It verified the pinned Rust 1.99.1 compiler (`58cf8f9c35b355199727627d07ae34a4e2846d67`), ran seven library and eight example tests, and linked the binary. The job ran from `05:56:36Z` to `05:57:13Z` on 2026-12-12.

| Case | Selected child | Decoy | Draft | Cleanup |
|---|---|---|---|---|
| Refuse, before echo | Actual launch failed; `Z` was refused, zero selected bytes, no echo | Zero bytes | Unchanged | All started processes exited successfully |
| Echo | One selected byte, ASCII `90`; exact `Z` echoed and shown in native status | Zero bytes | Unchanged | Both children and the parent exited successfully |

**Oracle.** In both cases the active input desktop, parent window, and focused native `EDIT` (201) were checked before one OS key press and release. The child output and the independently read native status (202) had to agree. Draft (203) was read before and after. The refusal case required a real selected-child launch failure, the key event, and the refusal status; it could not pass by omitting the launch or the input. Known process identities were checked before input, and the artifact was published only after both cases and cleanup completed. The fixture held readiness pending throughout.

**Red observed.** An empty output triggered the candidate's eager index before the lazy guarded read; `observed_echo_empty_output_declines_without_panic` exercises that boundary. A PowerShell AST parse was green while actual `Wait-Status` parameter binding failed because `$pid` collides with `$PID`. Executing the extracted functions with stubbed foreground/readback checked the corrected binding; the hosted run then reached and exercised that code against real windows. The earlier skipped-launch refusal did not qualify.

**Receipt identity.** Run `48938880887`, attempt `1`, artifact `16602125013`, observed JSON SHA-256 `5158a65f90004529ead8187029cdfe17116a23456db3b419000d21d4b5b18b81`. The JSON names executable SHA-256 `65b8a252f1b229a232c8494897a0483d0d9cd9b79358f159d4244f8f9eb3c316`, `github-hosted`, `Windows`, `X64`, and recorder interval `05:57:08.5664112Z` to `05:57:09.0485329Z`. The artifact was downloaded and matched to the run and exact revision. This note retains the observations after the one-day artifact expires.

**Residual gap.** The input was injected via Windows `SendInput`, not physical typing or an IME composition. The child was a fixed offline echo fixture, not ConPTY or a signed-in harness. Pending readiness was a fixture state, not concurrent indexing. Real shell behavior, source navigation, focus return, clipboard, functional IME, layout restore, and composed G1 remain open. This evidence does not qualify release, migration, or legacy replacement.
