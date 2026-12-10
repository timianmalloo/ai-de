---
id: proof-hosted-mockup-render-integrity
title: "Hosted mockup gate: render integrity"
type: proof-pack
status: current
owner: "@timianmalloo"
tags: [ci, browser, mockup, proof]
links:
  - { to: architecture, rel: documents }
review-by: 2027-01-09
summary: "The mockup gate distinguishes missing or failed browser output from a real render, and requires the actual planted failure rather than an arbitrary error."
---

# Hosted mockup gate: render integrity

The [hosted gates job](https://github.com/timianmalloo/ai-de/actions/runs/48641303425/job/149491289059)
timed out launching Edge on the self-test's first fixture. The separate sweep of 24 mockups reported
zero findings. That did not prove that every browser process produced a DOM: the wrapper used neither
its exit status nor an empty-output check.

| Claim | Evidence and oracle | Confidence and limits |
|---|---|---|
| An empty browser response is not a clean render. | `tools/verify-mockup-audits.py --self-test` injects exit 0 with no DOM; it exited 1 before the fix with “an empty browser result was treated as clean,” and passes with the fix. A second fixture injects exit 7 with output and requires the exit-code finding. Both use the same `findings_for` path as the sweep. | Verified for both simulated process responses. This does not qualify every browser build. |
| Operational failures cannot satisfy the broken-fixture oracle. | The self-test requires both the planted `h_theme` ReferenceError and the stuck verdict. The hidden fixture must report “page not rendered,” and the healthy fixture must return no findings. All three ran in headless Edge; the 24-page sweep also ran with zero findings on the hardened checker. [Hosted run 48644737274](https://github.com/timianmalloo/ai-de/actions/runs/48644737274/job/149503615136) observed both planted diagnostics and swept all 24 pages. | Verified locally and on that hosted run. The cause of the earlier timeout is still unknown. |
| An error exit is not proof the Workbench negative fixture was exercised. | Replacing the journey with an exit-1 stub once passed `tools/verify-workbench-v2.py --self-test`. The same stub now fails. A real headless Edge render of the blank fixture recorded exactly the missing Workbench API check and no browser errors, and passed the self-test. | Verified using installed local Edge. Hosted Playwright is still missing, so this does not prove a hosted Workbench run. |
| The positive Workbench journey still reaches its endpoint. | `tools/verify-workbench-v2.py` with Playwright pointed at installed headless Edge recorded 36 checks passed, no failures, no browser errors or external requests, and `journey_completed: true` on `factory-workbench-v2.html` (SHA-256 `35780b377f277e697b13bb61e5b002a05b2134d7705e268839160e7aa408cee0`). | Verified for the HTML mockup, not the installed app or runner provisioning. |

This repair does not reroute hosted browsers, change the timeout, alter the workflow policy, or prove
the Windows App lane. The .NET 11 diagnostic kept the workflow tree byte-for-byte equal to `main`.
The Linux job installed SDK `11.0.101`; its uploaded TRX recorded 2,931 executed, 2,931 passed, and no
failures or skips. The overall gates job failed audit evidence, composer craft, and the missing
Playwright dependency. It also exposed an omitted tier in the new diagnostic audit entry. That entry
must not be carried unchanged into an integration candidate; the published diagnostic record stays
intact.

## Exact .NET 11 Windows receipt

[Run 48644737274](https://github.com/timianmalloo/ai-de/actions/runs/48644737274) checked out
`a57d8a355faa5688bfd50fc48508abfe1776341a`. Its Windows job reported success, including the
compilation, publish-layout, and mutation replay steps. The `test-results` artifact contradicts
the combined test step's success for App:

| Receipt | Passed | Failed | Not executed |
|---|---:|---:|---:|
| `AiDe.App.Tests.trx` | 1,264 | 13 | 2 |
| `AiDe.Core.Tests.nonportable.trx` | 188 | 0 | 4 |
| `AiDe.Core.Tests.portable.trx` (separate Linux artifact) | 2,931 | 0 | 0 |

App had seven STA timeouts in chat/thread tests and five in attempt-host tests. They ran
consecutively before the later density failure. The recorded phases include document composition,
measurement, window closure, and rendering the 10,000-row split. The last attempt-host test
reported an STA timeout but occupied 8m 13s in the TRX. This establishes that the failures
clustered; it does not establish which thread or process consumed the extra time. The density
failure again exposed only 123 px of thread viewport in the five-turn case, with no turn at least
half visible. The test requested 1440×900 and got 1044×788; this is not proof of density at the
requested startup size.

App did not execute its explicit real-Claude Stop and real-daemon projection cases; Core did not
execute four installed-engine probes (Grok, Copilot, Codex, Gemini). The privacy marker and binding
fixture tests passed on this SHA, without the local fixture draft. Their prior failures remain
unexplained. Mutation replay passing does not repair the failed App receipt.

The separate gates job reported four failures: 70 post-watermark audit entries without evidence, the
diagnostic-only goal-state row, 43 composer color findings, and missing Playwright for the
Workbench browser self-test. Neither the candidate nor the workflow change is qualified.

## Earlier Windows comparison

The earlier [.NET 10 diagnostic](https://github.com/timianmalloo/ai-de/actions/runs/48641303425)
uploaded separate Windows receipts. App recorded 1,272 passed, five failed and two not executed;
Core recorded 187 passed, one failed and four not executed. The startup density check requested
1440×900, but observed 1044×788 with a 123 px thread viewport. This is not a density result at the
requested size. The 40-turn check stopped in document composition. One test failed disposing its
SQLite fixture; `AttemptHost.Dispose()` requests cancellation but does not wait for the attempt's
final reads and sweep. Waiting for the existing launch task before teardown compiles as a local
fixture change, but has not yet been executed on the hosted lane. The privacy probe did not observe
its synthetic terminal marker, so the absence screen did not run. The previously failed pane Stop
passed on this run; that does not establish a fix for the intermittent failure.
