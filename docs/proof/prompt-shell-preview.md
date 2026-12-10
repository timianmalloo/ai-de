---
id: proof-prompt-shell-preview
title: "Proof Pack: shell-first prompt preview"
type: proof-pack
status: review
owner: "@timianmalloo"
phase: proposal
tags: [prototype, browser, evidence, prompt]
links:
  - { to: mockup-prompt-shell, rel: documents }
  - { to: spec-workbench-loops-ux, rel: relates-to }
review-by: "2027-01-10"
summary: Observed offline-browser proof for default shell entry, exact draft isolation, comparison pinning and responsive keyboard recovery. No provider or native-runtime conformance is claimed.
---

# What the fixture proves

Run `python tools\verify-prompt-shell.py` with the repository's existing Playwright tooling and
Edge. For the entry red, give it `--target docs\mockups\factory-workbench-v2.html`. That takes the
same entry oracle through the actual earlier page, not an empty stub.

| Claim | Oracle and red observation | Confidence / residual risk |
|---|---|---|
| A first keystroke lands in the terminal fixture without opening a draft | `prove_entry`: active element is terminal input and inspector is hidden, then multiline input, a synthetic composition event and the shell-to-harness path are exercised. Old entry failed at focus; new passed. | Verified in Edge. Real IME, special keys and process handoff unverified. |
| Preview cannot send; comparison stays pinned and native draft survives | `prove_comparison`: stale Enter cannot create an attempt; second gesture cannot duplicate a running comparison; wrong route and unknown outcome cannot relabel or replay a result. Both the exact captured input and separate terminal state are read back. | Verified fixture only. Initial no-send design was not mutated to check each invariant independently; production authority, billing and route resolution remain open. |
| A 320 px viewport preserves actions, visible focus and substantive results | `prove_reflow` and independent Edge review. Red: menu action rectangles started outside the viewport, Stop dropped focus to BODY and rendered placeholder was below 4.5:1. Green: actual action bounds, keyboard-scrolled long result, recovered focus and rendered contrast. | Verified for CSS viewport reflow and tested themes. Native zoom/DPI, Narrator and full accessibility conformance unverified. |
| No external requests or provider work | The offline run collects HTTP(S) request attempts and script errors from the real page; neither occurred. All results came from local fixtures. | Verified in tested HTML scenarios. This says nothing about a native provider. |

GATE U16 · 2026-12-10 · independent UX & Accessibility · four issues reproduced, corrected and
retested · PASS for reviewed offline Edge scope · native qualification not cleared.

The in-page **Check this frame** report records rendered frame bounds, clipped and undersized
targets, text/control contrast, and the most recent inspector-open timing through a layout read.
It says “not measured” before that interaction and for forced-color contrast. One compact run
read 1.6 ms for layout after opening; this is neither paint time nor p95. Actual interaction
latency, usage, spend and failure rates need ordinary production emissions from each host or
route, not numbers extrapolated from timers in the fixture.
