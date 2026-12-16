---
id: proof-rust-cli-validation
title: "Rust CLI++ development validation on Windows"
type: proof-pack
status: evidence-candidate-only
owner: "@timianmalloo"
tags: [rust, windows, terminal, qualification]
links:
  - { to: spec-rust-workbench-execution-goal, rel: relates-to }
  - { to: coordination-rust-cli-validation, rel: relates-to }
review-by: "2027-01-11"
summary: >-
  Windows console, storage, local job, snapshot and unsigned packaging observations for the Rust development CLI.
---

# Windows development validation

The [runbook](../../docs/coordination/rust-cli-validation.md#try-the-development-build) opens a standalone console program. Qualification remains open. The production desktop handoff still refuses native launch with exit 70.

## Candidate

Recorded on 2026-12-15 from commit `6eabda3b`, Rust tree `df89cbe305ef7d5f7f19e643cfd223c85b20ab8e`. Cargo 1.98.1 built the locked workspace on Windows. PowerShell 7.6.11 ran in an 80 by 24 terminal with redirected input and output both false.

| Local build artifact | Bytes | SHA-256 |
|---|---:|---|
| aide-cli.exe | 433152 | 733E2143613937E5DA0A52950FFA290652BC7F4D4064072E04282919550E738C |
| aide-cli-windows-dev.zip | 201160 | 894443EF58F9C18972873A045E8E4436F3A1D8D32386FE19A14AD8F49442FD17 |

The hashes identify these local bytes. A rebuilt archive can differ. Windows reported NotSigned. No publisher identity, production migration, signing or public distribution was exercised.

## Observations

| Area | Observed behavior | Limit of the observation |
|---|---|---|
| Shell | The first command `7*11` returned 77. Exiting PowerShell entered the workbench. A second `shell` and return preserved a draft. | Inherited terminal only. No independent guest observation, launch issuer, IME or native layout qualification. |
| Files and Understand | Searching for preview_probe returned the known line in example.rs. After editing from PowerShell, changes reported example.rs. On the full checkout a 256 MiB overrun led to the generated-directory fix. The corrected scan included src/bin and excluded a generated DLL in a simultaneous-edit fixture. | Bounded text search and periodic comparisons on request. No semantic index, continuously running event service or performance matrix. |
| Factory and Review | Preview left the draft unsent. After explicit launch and a draft edit, Stop reported the prior natural exit 9 and Review retained the original command. An independent two-job test stopped a running direct child and checked attribution during the next job. | No managed model dispatch, two-route proof, authenticated external intake or descendant-process guarantee. |
| History | A note reopened in a new process while a draft did not. The initial attribution and spacing regressions were red, then green. The prefixed-key extension also failed before correction. Tests check persisted bytes as well as reopened text. | Disposable local stores on trusted filesystems. Selected credential patterns only. Process crash tests do not establish power-loss recovery, legacy migration or multi-workspace authorization. |
| Packaging | The local rehearsal built a ZIP, checked extracted bytes against the executable, rejected a changed copy, then extracted afresh and ran help. | Does not exercise installation, signed recovery or rollback of user records. |

## Repeatable checks

```powershell
cargo test --locked --workspace --manifest-path rust/Cargo.toml
cargo clippy --locked --manifest-path rust/Cargo.toml --bin aide-cli --message-format short
pwsh -File rust/packaging/validate-cli.ps1
```

The merged workspace passed 126 tests. The ignored entry is the process_child helper, which the parent tests invoke explicitly. The initial workspace passed 79 tests. Clippy reported two existing warnings in coverage.rs and layout_restore.rs. There were no diagnostics in the new executable. The package script checks the unsigned local copy before invoking it.

The first conductor recount took 619 seconds. The application project passed 1275 of 1279 cases and Core passed 3121 of 3122. Five skipped cases are outside those pass totals. The portable and Windows subsets are partitions of Core and must never be added to it.

The first repository-wide gate run reported 45 of 50 passing. The historical audit signal check, prompt-shell self-test registration, workflow coverage, portable text I/O and subprocess encoding checks failed. One new missing planning signal was corrected by an append-only replacement. The remaining 77 audit findings predate this branch. The pack encoding check flags the historical front-door oracle that the repository-specific check explicitly preserves. No acceptance tests or thresholds were relaxed.

The second conductor recount took 597 seconds and reproduced the same full-suite totals. The Windows partition passed 183 of 183. The portable partition passed 2938 of 2939, with the file-symlink case skipped. The second gate stage stopped at 45 of 50 passing. The docs graph reported 691 artifacts, zero defects and 437 suggestions. These results support a development handoff only.
