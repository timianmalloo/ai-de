---
id: coordination-rust-hosted-validation
title: "Rust development branch hosted validation"
type: plan
status: in-review
owner: "@timianmalloo"
tags: [rust, coordination, verification]
links:
  - { to: coordination-rust-cli-entries, rel: relates-to }
  - { to: spec-rust-workbench-execution-goal, rel: implements }
review-by: "2027-01-11"
summary: >-
  Repair newly observed CI prerequisites and preserve evidence from the Windows and Linux runners.
---

## Layer state

| check | result | meaning |
|---|---|---|
| Baseline | [Build 49623371804](https://github.com/timianmalloo/ai-de/actions/runs/49623371804), e06bf73c | Both prompt-shell checks passed. Nine Linux test failures and five control failures require separate diagnosis. |
| doctor | primary with 12 registry patterns, effective drivers, epoch 9 rust-coord | Install once in primary, read back in each linked tree. Retain historical untyped request warnings. |
| Harness | Codex observed-only, doorbells not recorded | Require direct receipts and compare actual diffs. Decisions to rust-next-owner, formal rulings in docs/notes/rulings.md. |

## Artifact classes

| path / pattern | class | mechanism | coordination needed |
|---|---|---|---|
| Audit and coordination log JSONL | register | append via pack, never replace past rows | none |
| Audit viewer and docs graph | derived | regenerate | none |
| Plan, HTML, scripts, tests and workflow | authored | primary owns plan, other files assigned below | one writer each |

## Tracks

| track | owns (authored) | depends on | tier | fan-out cap | budget | exit evidence | harness |
|---|---|---|---|---|---|---|---|
| A audit | docs/ai-forward-pack/scripts/{audit-log,prompt-log}.py, tools/test-pack-deviations.py | none | T2 | 0 | 48 calls / 42k output tokens / 25 min | Strict matching append-only prompt correction and forward goal capture, negative and positive tests | GPT-6.2 Sol high |
| B workflow | .github/workflows/build.yml | none | T2 | 0 | 40 calls / 35k output tokens / 20 min | Reproduce detector prerequisites, exercise controls, use explicit policy ref, retain genuine workflow drift | GPT-6.1 Sol high |
| C routing | tests/AiDe.Core.Tests/Attempts/AttemptWithdrawTests.cs, Checklist/ChecklistOperationsTests.cs, ConsoleHostCensusTests.cs, Notebooks/NotebookOperationsTests.cs, WindowsTestLaneTests.cs under that project and tools/expected-test-counts.json | none | T2 | 0 | 36 calls / 30k output tokens / 20 min | Nine identified Windows tests executed, all retained, new guard proven by mutation, 2931 portable + 192 Windows = 3123 | GPT-6 Luna high |

## Serial spine

| item | why it cannot be parallel | who owns it |
|---|---|---|
| First conductor completes | One checkout and test host | Primary |
| Audit receipts | Requires verified meaning of correction logic | Primary after A |
| Combined verification | Observations must identify the same source | Primary, one further hosted dispatch |

## Seams

| from -> to | the request | resolved by |
|---|---|---|
| A -> primary | Keep original log prefix and exact prompt identity, session, kind, ID and position. Every invalid superseder must leave a finding. | Pack regression tests, original bytes and selfcheck |
| B -> C | Keep split expressions unchanged. Test classification owns membership. | Actual test names and inventory |
| B -> primary | Compare the workflow tree with remote main. Never compare the branch against itself. | Report actual drift separately |

## Struck tracks

| track | why it was not worth its multiplier |
|---|---|
| Mass historical backfill | Missing signals cannot establish that prior verification occurred or was absent. Require contemporary evidence for any correction. |
| New release pipeline | Cannot replace production authority. |

## Order of operations

| # | action | cost | why now |
|---|---|---|---|
| 1 | Retain rust-coord epoch 9, isolate plan on the tested commit | one tree | Earlier join still owns the primary |
| 2 | Run three independent workers | width three | Separate pack, CI and test projects |
| 3 | Stack changes and rerun the conductor | one local recount | Confirm no lost cases |
| 4 | Push development source and dispatch Build once | one hosted run | Compare exact SHAs and results |

The prior orchestration estimate is 15×. Control fixtures, test builds and workflow investigations need isolation. Each track hands off at 400k context or its row deadline. Retry transient failures once, escalate persistent blockers to the Owner. No changes to product authority, skip sets, gate thresholds, protection settings or frozen oracles. Exit when all receipts are checked or the outstanding controls are named.
