---
id: proof-net11-migration
title: ".NET 11 migration: equivalence and local test handoff"
type: proof-pack
status: current
owner: "@timianmalloo"
tags: [dotnet, migration, release, proof]
links:
  - { to: architecture, rel: documents }
  - { to: forensic-review-rev110-proof, rel: relates-to }
  - { to: release-plan-ai-native-ide, rel: relates-to }
review-by: 2027-01-09
summary: "The SDK and framework migration, matched .NET 10 and .NET 11 results, packaged sidecar startup, and the desktop and hosted evidence still owed."
---

# .NET 11 migration

The baseline is `a98e621a71041697b109503aa7b5946f99caea73`. The change reaches SDK selection and CI setup, the project dependency tree, build and publish output paths, and executable locators in the tests. It changes no product source, database schema, package versions, UI, or operating boundary. C# projects that the extractor reads as external inputs can still target .NET 10; their framework strings are not paths to AI-DE binaries.

## Equivalence ledger

| Surface | Evidence and oracle | Confidence and limits |
|---|---|---|
| Old and new headless behavior | .NET 10 SDK `10.0.303` before editing, .NET 11 SDK `11.0.101` after retargeting. The two TRX files contain the **same 78 test IDs, names and outcomes**: every case passed with no skips. The selection covers daemon and shell bootstrap, terminal host, workspace indexing, telemetry and OTLP, MCP names and identity, and ACP launch. A changed identity, outcome, or count would fail the comparison. The session evidence includes both TRXs and the sorted `testId\|testName\|outcome` manifest (SHA-256 `9b4495a0d646c8ca52f38798c4e0963bbfcbd453633ecf09bf04f165aa298e69`). | **Verified for the selected cases**, including their error and telemetry assertions. Not full-suite equivalence. |
| Full build and stricter fixture analyzer | The initial .NET 11 solution build reported 13 `WFO2000` errors. Release and Debug builds succeeded with zero warnings and errors, without disabling any analyzer. The headless selection passed seven cases, including all three `InlinedPages` data cases, the read-back source census and the layout persistence tests. Both targets of the corrected Debug locators were present alongside the Release builds. | **Verified.** The seven scope methods still read the epoch on each call; options and sets still allocate on each call, and the data source remains fresh. Foreground fixtures were not executed. |
| Runtime and publish layout | `tools/verify-published-layout.py` published the app and found both sidecars at the paths the shell resolves. Fault injection supplied a publish output with one sidecar at a time missing; the same gate returned 1 and named the missing sidecar in each case. A fresh publish contained three `net11.0` runtime configs, including Windows Desktop for the app. | **Verified on this Windows host.** The negative checks exercise the layout oracle, not MSBuild. |
| Sidecar startup from a fresh publish | With no AI-DE session context and no visible console, the daemon opened an empty scratch workspace using a scratch data directory, created a database, announced its IPC endpoint and exited cleanly. The packaged MCP server answered a JSON-RPC `initialize` request over stdio with the matching id and protocol version, then exited cleanly. | **Verified for headless startup.** No production workspace, active session identity, provider account, or user profile was used. This does not prove WPF can open the user's workspace. |
| Project and runner closure | The solution builds all its projects; the eight retargeted off-solution spikes/probes compiled individually. Both CI SDK setup steps consume `global.json`. Core tests still gate the Windows-only daemon reference on `IsOSPlatform('Windows')`; the portable Core/MCP TFMs do not depend on Windows Desktop. | **Verified in source and local Windows builds.** Linux and hosted Windows jobs were not run for this migration. |

## Intentional differences and rollback

- `global.json` requests SDK `11.0.101` with `latestFeature` and `allowPrerelease: false`. This allows later stable .NET 11 feature bands, not an automatic .NET 12 move. A future major move repeats the same pinned-before/pinned-after checks.
- Runtime targets and output directories are now `net11.0` or `net11.0-windows`. The app needs the .NET 11 Windows Desktop Runtime; the Windows daemon and portable MCP keep their prior platform boundaries. The two foreground helpers now choose the matching test build configuration, not whichever Release directory happens to exist. Existing .NET 10 output is not overwritten.
- For a binary fallback, close the .NET 11 app and use the preserved `src/AiDe.App/bin/Release/net10.0-windows/AiDe.App.exe` with its original sidecars and .NET 10 Windows Desktop Runtime. For a source fallback, build the baseline commit in a separate checkout with SDK `10.0.303` (or a compatible stable .NET 10 feature band under that checkout's pin). The old SDK, build, and headless baseline ran before the migration; a desktop rollback against a live workspace was not exercised. Use a disposable workspace for the first manual pass. Do not mix sidecars between versions.

## Adversarial review and qualification

- **GATE local tester handoff · 2026-12-10 · Test Architect · PASS.** The initial block was cleared on re-review after matching result identities, a fresh publish, both negative layout controls, and both packaged startup checks. No claim is made for the full desktop suite.
- **Release Engineer:** concerns on fallback and launch smoke; scoped verdict was tester handoff only, not production release. The prior build remains available, and both fresh packaged sidecars were exercised.
- **Operator gate:** launch `src/AiDe.App/bin/Release/net11.0-windows/AiDe.App.exe`, open a disposable workspace, and exercise the desktop workflow. Return to the .NET 10 binary if workspace open or either sidecar fails. Hosted qualification and production rollout remain separate from this local handoff.
