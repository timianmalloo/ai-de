---
id: proof-rust-workbench-entry
title: "Proof: Rust workbench programme entry measurements"
type: proof-pack
status: current
owner: "@timianmalloo"
tags: [rust, windows, baseline, coordination]
links:
  - { to: spec-rust-workbench-execution-goal, rel: relates-to }
  - { to: arch-rust-workbench, rel: documents }
review-by: "2027-01-11"
summary: "Initial Windows build and seat configuration measurements, plus the failed preflight that prevents product author dispatch."
---

# Rust workbench programme entry measurements

These are entry measurements, not a passed Rust gate or a claim that the port exists. The baseline seed is `beae78d18daa6632374106b8905bb4ec1575963e`. Programme integration started at `148366dd`. `git diff --name-only beae78d1 HEAD -- src tests global.json Directory.Build.props Directory.Packages.props AiDe.sln` returned no paths before the documentation writes, so this run used the same tracked application/test inputs in those paths.

| Claim | Observation and oracle | Red observed | Confidence and limits |
|---|---|---|---|
| The exact legacy SDK can run on this machine. | The pinned `global.json` requests `10.0.303`. Restore the official Windows x64 archive into the session directory after its SHA-512 matches Microsoft release metadata. The private binary reported `10.0.303`. | The system `dotnet --version` refused the repository pin with only 8.0, 9.0 and 11.0 installed. | **Verified.** No machine-wide SDK change. This is not a signed legacy desktop installation. |
| The existing workspace, terminal and composer contract slice runs. | Run `dotnet test tests/AiDe.Core.Tests/AiDe.Core.Tests.csproj` using the private SDK, selecting methods whose fully qualified name contains Workspace, Terminal or Composer. Actual result: 399 passed, 0 failed, 0 skipped. The runner must report the named assembly and a nonzero executed count. | SDK preflight was red; no code mutation or newly added regression test. | **Verified** as a targeted baseline test run. No assertion about rendered native Windows flows, shipped tool versions or unselected tests. |
| Legacy MCP advertises five tools on standalone stdio. | Launch the legacy executable without session variables, send `initialize`, `tools/list` and an unknown method. Observe protocol `2024-11-05`, `aide_whoami`, `aide_board_read`, `aide_board_post`, `aide_episode_open`, `aide_episode_close`, and unknown-method error `-32601`. The built-in self-test exercised malformed input, notification silence and no-session behavior. | Unknown method and absence of a session exercised. No attempt to mutate a workspace. | **Verified** for this process and framing. Registered session scope, permissions, installation and historical compatibility remain unqualified. |
| The native Rust toolchain links and executes. | `rustc -Vv` and `cargo -V` reported `1.99.1`, Rust host `x86_64-pc-windows-msvc`. Compile a dependency-free `main` and observe `x86_64-windows` from the generated binary. Edge Update lists WebView2 Runtime `159.0.4402.55`. | No implementation change or claimed regression control. | **Verified** for link/run and installed runtime presence only. No Rust GUI, native terminal or package was qualified. |
| Exact model/effort/tier can be configured at local Copilot launch. | On CLI `1.0.124` start separate local `--acp --model <exact-id> --reasoning-effort high --context long_context` processes, send `initialize` and `session/new`, and read `currentModelId`, `reasoning_effort.currentValue` and `contextTier.currentValue`. Both `gpt-6.2-astra` and `gpt-6.2-sol` returned High and `long_context`, advertised as `1.1M` versus `272K` default. A separate read-only Owner task receipt identified Astra as its first dispatched model. | Main session's previous picker event reported a different allocation (`gpt-6.2-sol`, `xhigh`, `default`); not substituted for the Coordinator. | **Verified** for configuration and Owner receipt. No model prompt was sent by the ACP probe. Not proof of a fully qualified executor launcher, throughput or usable context after reservations. |
| Custom-driver registration remains checked after correcting false built-in refusals. | Initial `coord doctor` returned exit 1 for `union` and two owed regenerations. Git readback showed both real custom drivers configured under the primary checkout; the [Git manual](https://git-scm.com/docs/gitattributes#_built_in_merge_drivers) distinguishes built-ins from custom registrations. The repair recognizes the three built-in names. `coord doctor --self-test` passed with a truly unregistered custom driver detected; adding its local configuration cleared the fixture. The existing claim self-test also passed. | The new test on the old check reported `binary`, `text`, `union` incorrectly missing alongside the custom driver. | **Verified** red/green using real Git attributes and config. No shared configuration was installed. Commit the branch-local repair separately from any future pack refresh. |

**Owner entry disposition:** the Astra Owner's read-only receipt admitted baseline characterization and bounded host probes, not a final host, G2, or a product writer. Treat the requested programme as incomplete until the branch clears preflight, the formal G0 ledger and G1 path pass, and the independent release gates are satisfied. No production consent, rollout, retirement or format change was given or inferred.

**Independent checkpoint review:** the Sol Coordinator held author dispatch on the actual doctor result and required freshness verification on the exact commit before each push. The Test Architect allowed recording the proposed boundaries and partial evidence, but did not clear the G0/G1 evidence veto: the retained-criterion ledger and observed native path remain required. These reviews do not approve the architecture for product implementation.

**Actual preflight readback:** the repaired doctor finished exit 0 on `spec/rust-port`. It reported all three declared drivers effective, only the two custom drivers registered, no lease overlap, and no outstanding regeneration in its report. It warned about 845 historical untyped requests and identified Copilot edit enforcement as historical, not qualified on this version. The gate repair is verified; current authoring enforcement is not.

**Authority review:** the independent Security & Identity reviewer blocked qualification of the writer, dispatch, renderer and recovery seams. The proposal now names the writer inventory and shared fence, exact single-use consumption and receiver negatives, the host trust check, and named operator verification in both directions. These are qualification requirements, not observed controls. Keep the veto open for those seams and legacy authority unchanged. Read-only characterization remains admissible.

**Regeneration side effect (DC-153):** `coord regen` processed the two owed surfaces; the shared bookkeeping marker then read deleted in the primary worktree. No product file or custom-driver config in that checkout was edited by hand. Keep primary-side state separate from this branch's commits.
