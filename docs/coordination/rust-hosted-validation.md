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
| D verdict | .github/workflows/build.yml after B | First and second hosted receipts | T1 | 0 | 20 calls / 16k output tokens / 12 min | Both commands run on App failure and no failed combination is green | GPT-6.1 Sol high |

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

## Execution record

The [first hosted workflow](https://github.com/timianmalloo/ai-de/actions/runs/49623371804) ran on `e06bf73c`. Both Windows Edge checks passed. The Linux run put nine Windows-specific cases in the portable partition. It also exposed the missing Playwright prerequisite, a policy reference unavailable in a detached checkout, and an unreported contrast problem in the threshold self-test.

| Task | Worker | Calls / budget | Total tokens | Cached input | Output | Exit observation |
|---|---|---|---|---|---|---|
| A | GPT-6.2 Sol high | 28 / 48 | 2105103 | 1998636 | 20163 | Nine pack regression tests passed. The forward goal check passed against origin/main. |
| B | GPT-6.1 Sol high | 29 / 40 | 2483110 | 2361122 | 20074 | Real offline Workbench journey passed 36 checks under Linux. The UI threshold self-test passed four cases. |
| C | GPT-6 Luna high | 25 / 36 | 1644956 | 1543264 | 19003 | The six edited files match the tested 3a9a1075 routing change. Removing a Windows trait made the new control fail. |

The coordinator selected the workers and the primary session dispatched and joined them. The Owner approved a narrow expansion for the workflow task after the detector reported a 3.0:1 comment on the session front door. The comment now uses the existing muted-text token. The Linux reproduction with Impeccable 4.13.16 still identified 43 Major color findings under src/AiDe.App/Web. These are separate from the session-front-door correction. The gate stays blocking.

### Retained pack deviation

Keep the prompt metadata forwarding and prompt correction matching in audit-log.py and prompt-log.py when updating the pack. Run `python tools/test-pack-deviations.py` after an update. A correction must appear later, reference an unambiguous original ID, match the prompt verbatim and preserve the session and kind. It needs a valid goal, completion condition and tier. Corrections cannot excuse excess delegation. The substantive kinds and comparison against the baseline stay in force.

For seven prompts, the record itself or a later matching receipt supplied the original goal and completion criteria. Each append names its source. The register driver normalized key ordering in the join, so the original writer-created lines were recovered through a Git union. The first 2,167,925 bytes were identical to the pre-join file. All 1,090 parsed objects were equal in the same order before the seven corrections were appended. Missing skill verification signals are different. No outcome was inferred for those 77 records.

### Verification boundaries

The candidate is a development branch. The preservation check compares the entire workflow tree against the fetched remote main. It reports genuine drift when the development workflow changes. No control was disabled to obtain a green result. The Rust program and validation package are unchanged from [the tested entries build](../../docs/proof/rust-cli-entries.md).

### Emergency follow-up at epoch 10

The [second hosted run](https://github.com/timianmalloo/ai-de/actions/runs/49629060476) ran the application and Windows Core tests in one PowerShell step. The application verifier returned failure. The successful Core verifier supplied the final process status. The first hosted run had the same masking. A local synthetic failure followed by success returned 0.

Reassign the workflow after B closes. Preserve the two exact commands and their filters. Run Core after App succeeds or fails, but never after cancellation or when App was skipped. Keep the upload independent. Exercise all four combinations locally. No hosted acceptance is implied without another run. The existing Windows UI observations stay unresolved.

## Hosted results and verification limits

[Run 49623371804](https://github.com/timianmalloo/ai-de/actions/runs/49623371804) exercised e06bf73c. [Run 49629060476](https://github.com/timianmalloo/ai-de/actions/runs/49629060476) exercised 872128c5. Both had a failing overall conclusion. The Windows job showed success on both, but both sets of downloaded application results contain failures. The case files and verifier logs are the evidence.

| Surface | First run | Second run |
|---|---|---|
| Portable Core | 2939 cases, nine failures | 2931 passed, zero skips |
| Windows Core | 179 passed, four skipped | 188 passed, four skipped |
| Windows App | 1272 passed, five failed, two skipped | 1274 passed, three failed, two skipped |
| Edge focus self-test and offline journey | Passed | Passed |
| Linux goal-state gate | Failed | Passed |
| Workbench v2 negative control | Missing Playwright | Passed |
| UI threshold self-test | Failed | Passed. Full scan still found 43 Major colors in src/AiDe.App/Web. |
| Historical capture | Failed | 77 skill receipts lack signals or attributable proof |
| Preservation | Could not resolve local main | Compared to remote main and correctly reported a changed workflow tree |

All nine cases that failed on Linux in the first run appeared exactly once as passing cases in the Windows results for the second run. None remained in the portable results. The new WindowsTestLaneTests guard passed on Linux. The four skipped hosted Core checks cover initialization of the Copilot, Gemini, Codex and Grok engines. The two skipped App checks cover the knowledge overlay and a live Claude Code Stop.

### Why a successful Windows job was insufficient

The second run had two 60-second STA timeout messages in TheWriterKeepsItsRoomTests. The layout case in TheThreadMeasureMovesWithTheNotebookTests failed on both hosted runs at 1440 by 900 with the five-turn fixture. Zero of two turns reached the required half-visible threshold. The three exact cases passed in a seven-case targeted local run. Neither that result nor the green local full suite explains the hosted failure. No App source, App tests, assertion or timeout was changed.

The final CI correction in c5338497 gives the application and Windows Core verifiers separate steps. Core runs when the application step either passed or failed and the workflow was not cancelled. The commands, selectors and result upload remained identical. A PowerShell test with synthetic child exit codes reproduced success for a failing App followed by passing Core on the prior YAML. The corrected structure produced pass only for 0/0 and failure for 0/1, 1/0 and 1/1. This is local verification. Neither hosted run exercised that final split.

### Continuation cost accounting

Measured from local session usage counters for the continuation through 20:16 UTC on 2026-12-15. Cached input is included in total tokens. This table replaces the interim counts for the same seats, so do not add those tables together. The primary session covers shared integration, Windows tests, hosted supervision, documentation and packaging. No per-wave split of this seat is recorded. Final closeout work after the cutoff is excluded.

| Seat or task | Model | Calls | Tokens | Cached input | Output |
|---|---|---|---|---|---|
| Integration and W5 | GPT-6.3 Astra | 226 | 55100642 | 54910063 | 55680 |
| Owner | GPT-6.3 Astra xhigh | 38 | 4565563 | 4473232 | 11148 |
| Coordinator | GPT-6.2 Sol high | 7 | 705049 | 603704 | 6924 |
| W0 browser | GPT-6 Luna high | 36 | 2292051 | 2197659 | 19513 |
| W2 entries | GPT-6.2 Sol high | 16 | 1317117 | 1206581 | 20897 |
| W1, W3 and W4 console | GPT-6.1 Sol high | 34 | 3592758 | 3449702 | 30864 |
| W0 goal controls | GPT-6.2 Sol high | 28 | 2105103 | 1998636 | 20163 |
| W0 prerequisites | GPT-6.1 Sol high | 29 | 2483110 | 2361122 | 20074 |
| W0 test routing | GPT-6 Luna high | 25 | 1644956 | 1543264 | 19003 |
| W0 verdict correction | GPT-6.1 Sol high | 15 | 753343 | 715036 | 4125 |
| Total | All sessions | 454 | 74559692 | 73458999 | 208391 |

| Completed | Remaining | Best next action |
|---|---|---|
| Rust development CLI, local package checks, hosted portable repair, Windows test routing and independent verdict controls | Legacy application failures, repository gates and formal qualification | Validate the [development CLI](../../docs/coordination/rust-cli-entries.md#validate-on-windows) separately from any release decision |
