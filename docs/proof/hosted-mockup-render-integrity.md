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
| Operational failures cannot satisfy the broken-fixture oracle. | The self-test requires both the planted `h_theme` ReferenceError and the stuck verdict. The hidden fixture must report “page not rendered,” and the healthy fixture must return no findings. All three ran in headless Edge against real HTML; the 24-page sweep also ran with zero findings on the hardened checker. | Verified in local, non-interactive Edge. The hosted self-test timeout is unresolved. |

This repair does not reroute hosted browsers, change the timeout, alter the workflow policy, or prove
the Windows App or .NET 11 hosted lanes. The diagnostic run kept the workflow tree byte-for-byte equal
to `main`; its job conclusion is not a substitute for the Windows test result files.
