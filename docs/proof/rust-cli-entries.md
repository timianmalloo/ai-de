---
id: proof-rust-cli-entries
title: "Windows CLI++ entries and direct execution evidence"
type: proof-pack
status: evidence-candidate-only
owner: "@timianmalloo"
tags: [rust, terminal, qualification]
links:
  - { to: coordination-rust-cli-entries, rel: relates-to }
  - { to: spec-rust-workbench-execution-goal, rel: relates-to }
review-by: "2027-01-11"
summary: >-
  Windows process and durability observations for work, investigation and direct execution on the development branch.
---

# CLI++ entry and argument checks

The [runbook](../../docs/coordination/rust-cli-entries.md#validate-on-windows) describes the interactive exercise. Source commit `e06bf73c17954fb43ac2d4b2f9d47577a08f6e91` has Rust tree `450e6ceaaea7a7afd7f29e6d71514cb8b08536ad`. On 2026-12-15 the candidate passed 156 tests using the same all-target command that passed 137 tests on the previous build. Two process helpers are invoked by their parent tests and ignored as standalone tests.

```powershell
cargo test --locked --offline --workspace --all-targets --manifest-path rust/Cargo.toml
python tools/verify-prompt-shell.py --self-test
python tools/verify-prompt-shell.py
python tools/verify-gate-self-tests.py
python tools/verify-project-coverage.py
pwsh -File rust/packaging/validate-cli.ps1
```

| Evidence | Observation |
|---|---|
| W0 | Edge loaded the original offline fixture. The self-test rejected an unfocused starting page, detected the focus mutation and distinguished an injected script error. The local registration and project coverage checks passed for 41 gates and 43 projects. |
| W1 | A live terminal opened PowerShell first. Evaluating 6*7 printed 42. Exit entered the workbench. The production desktop continued to return 70 without arguments and 64 on an unsupported invocation. |
| W2 | An independent process reopened the original work, the separate investigation and a linked proposal. A second checkout could not read or change the entries. Its Files command remained usable. Exact retries, two writer contention, corruption and process crash recovery have regression tests. |
| W2 isolation | Before correction the nested-root fixture changed the original inventory. After correction seven external overlap cases preserved the inventory and both histories reopened. The committed test includes ten cases and exercises junction and case aliases. |
| W3 | A real test recipient at a path with spaces received quoted arguments, empty fields, Unicode and trailing backslashes. Malformed input did not dispatch. Direct-child execution is not a governed provider route. |
| W4 | Work 1 to investigation 2 and back restored work 1 and its obligation. Cancelling a preview left the work list unchanged. Confirming a new preview saved work 3 with origin 2. A later process reopened all three, with no fabricated job result. |
| W5 | A local ZIP was checked against the executable, a changed copy was rejected, and a fresh extraction ran help. Windows reported NotSigned. |

| Artifact | Bytes | SHA-256 |
|---|---:|---|
| aide-cli.exe | 486912 | A202D7960197BA5B536C82FCFD4CDE52227212E8C540F135DD2469DCA89215DA |
| aide-cli-windows-dev.zip | 224591 | 63F30E87120FACED10238BD8CF125386BBDCBB5BCA92D25543A7EF88346139E8 |

The [hosted Build run](https://github.com/timianmalloo/ai-de/actions/runs/49623371804) targets the source commit above. Its browser fixture is separate from the Rust tests run locally. No signed publisher, admitted guest, legacy writer transition or G0–G3 acceptance is established.

The [hosted result ledger](../../docs/coordination/rust-hosted-validation.md#hosted-results-and-verification-limits) includes the rerouted tests and the application failures hidden by the first two Windows job summaries. The final workflow correction has local evidence only.
