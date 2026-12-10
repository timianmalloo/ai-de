---
id: review-ui-prompt-shell
title: "Shell-first prompt experience: design review"
type: doc
status: review
owner: "@timianmalloo"
phase: proposal
tags: [ui-review, terminal, accessibility, prompt]
links:
  - { to: mockup-prompt-shell, rel: documents }
  - { to: review-ui-factory-workbench-v2, rel: relates-to }
  - { to: proof-prompt-shell-preview, rel: relates-to }
review-by: "2027-01-10"
summary: Compares measured notebook and shell entry paths and records the reviewed disclosure, recovery and accessibility states of the offline prompt mockup.
---

# The terminal is the default, not an item to open

The [mockup](../../previews/workbench/prompt-shell/index.html) puts the caret in the active
harness. AI-DE's tools live behind one labeled disclosure. The shell can be the whole session;
preview and comparison can be part of it without becoming its organizing structure.

## What changed at entry

Measured in Edge at 1440 × 1000 against the [previous mockup](../../docs/mockups/factory-workbench-v2.html).
The interactive-element count uses the same visible buttons, selects, inputs, textareas and
editable nodes in both. It excludes disclosures and scroll regions; the new page has one
host **Tools** disclosure and a separate, collapsed fixture review disclosure.

| Measure | Notebook mockup | Shell mockup |
|---|---|---|
| Initial interactive elements in that census | 46 | 1 terminal input |
| Focus at entry | `BODY` | Terminal input |
| Visible `main`, `nav`, `aside` or explicit region elements | 2 | 1 |
| Text sizes / ink colors | 5 / 4 | 3 / 3 |
| Attention, design reading | Editor plus execution and navigation | One scrollback and input line |
| Static craft, same detector | 1 Minor, cramped-padding | No reported findings on named nonempty HTML |

These are **Verified** fixture observations except the attention row, an **Inferred** design
judgment. Fewer controls is not itself a usability result. The old layout still fits extended
planning and reading. It is the wrong default for an immediate native prompt. Neither the
count nor the craft scan measures how fast a real developer finds the new tools.

## Structure before surface

| Location | Dimension / severity | Evidence and correction |
|---|---|---|
| Entry | Archetype fit / Major | The notebook and execution are both present before the first prompt. Verified rendering; Inferred cost to this task. Made a thin keyboard-velocity slice the default. No empty inspector placeholder, agreement form or model selector. |
| Tools on narrow windows | Reflow / Blocker | Independent review saw both action labels clipped at 320 CSS px even though the page had no horizontal scrollbar. Anchored the disclosure to the full header and tested the actions' actual rectangles. Independent repro cleared. |
| Comparison at completion | Focus / Major | When Stop held focus as completion hid it, focus fell to `BODY`. Move to the result snapshot only when Stop was focused; never steal focus from the terminal. Independent repro cleared. |
| Duplicate route | Feedback / Major | The warning was visible but not announced at selection. A stable polite status now publishes changed validation without moving focus. Independent repro cleared. |
| Empty draft | Contrast / Major | The browser's default placeholder measured 4.14:1 dark and 3.85:1 light. Use the existing muted-ink token at full opacity. Independently measured 7.46:1 and 5.34:1. |
| Long reply | Density / Major | The stress fixture took over 4,000 CSS px at narrow width. Replies now scroll within bounded regions; keyboard Page Down was observed scrolling a reply, not the document. |

**Surface:** The terminal has an inline focus border rather than a permanent authoring box.
The independent review measured its 2 px indicator at 9.89:1 dark and 7.11:1 light. There are no
gradients, badges used as status substitutes, raised card stacks or decorative type. Each panel
uses the token ramp and rule lines; comparisons use two result columns only when room permits.
The prototype has no animated transitions. Intentional open/close reflows the layout; streaming
does not shift focus. The compact light and dark harness had no clipped or undersized targets
and no page-wide horizontal overflow. Sampled text contrast was at least 6.33:1 dark and
5.19:1 light; system forced colors were exercised, not assigned a synthetic ratio.

**Coverage:** Empty draft, stale preview, duplicate/unavailable route, running, stopped, partial,
contradicted, unknown, long content and terminal unavailable were exercised. The rich draft is
separate; copying, switching, hiding or reopening tools does not send anything to the native
session. The checked comparison pins its text and route names even when the next route changes.
The [proof pack](../../previews/workbench/prompt-shell-proof.html) records the oracle and its limits.

**Independent U16 verdict:** PASS for the reviewed offline Edge interaction; all four initial
repro cases cleared. Reflow used CSS viewport widths, not browser zoom controls. Status semantics
were reviewed in the accessibility tree, not listened to in Narrator. This is not a native
WCAG 2.2 AA, platform behavior or packaging verdict. UI-T3 is exercised with local fixtures;
UI-T4 guides the target and remains unqualified for a native ship.

## Ranked handoff

1. **Must preserve:** the terminal owns default input, and rich preparation never redirects
   native input. Keep the four accessibility corrections and the browser regression control.
2. **Highest leverage next:** prove the focus and draft handoff in one native repo session
   and two qualified, isolated comparison routes. Test exact multiline/IME behavior, authority,
   rate limits, and outcomes that cannot be confirmed after interruption before adding host UI.
3. **Worth doing after that:** observe working developers in the native build. Check unaided
   discovery of **Tools**, return-to-terminal time and accidental-send rate against today's CLI.

No product frame or reviewer decision is implied by a clean craft scan. The decisions about
provider/terminal capability are [explicitly deferred](../../previews/workbench/prompt-shell-decision.html).
