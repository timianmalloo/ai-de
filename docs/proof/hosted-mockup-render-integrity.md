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

This repair does not reroute hosted browsers, change the timeout, alter the workflow policy, or prove
the Windows App lane. The .NET 11 diagnostic kept the workflow tree byte-for-byte equal to `main`.
The Linux job installed SDK `11.0.101`; its uploaded TRX recorded 2,931 executed, 2,931 passed, and no
failures or skips. The overall gates job failed audit evidence, composer craft, and the missing
Playwright dependency. It also exposed an omitted tier in the new diagnostic audit entry. That entry
must not be carried unchanged into an integration candidate; the published diagnostic record stays
intact. A job conclusion is not a substitute for the Windows test result files.
