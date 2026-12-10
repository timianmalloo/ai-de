---
id: mockup-prompt-shell
title: "AI-DE prompt experience: Shell first"
type: doc
status: exploratory
owner: "@timianmalloo"
phase: proposal
tags: [mockup, desktop, terminal, prompt, progressive-disclosure]
links:
  - { to: mockup-factory-workbench-v2, rel: refines }
  - { to: proposal-workbench-loops, rel: relates-to }
  - { to: spec-workbench-loops-ux, rel: depends-on }
  - { to: kb-rust-ai-software-factory, rel: relates-to }
review-by: "2027-01-10"
summary: >-
  A shell-first alternative to the default notebook and execution pair. A developer can work
  with a native harness without opening AI-DE tools, then opt into compiled preview or a
  multi-model comparison without moving, sending or losing the original input.
---

# Shell first

## Direction before pixels

**Mode: elevate.** A developer opens this in the middle of thinking about their repo. They need a
prompt under the caret, not a workflow to configure. The experience is **immediate, legible and
expandable**, not staged, ambiguous or crowded. The keyboard rhythm and scrollback of a native CLI
are the starting point. Claude Code and Copilot CLI are references for staying in a single working
session; the existing AI-DE mockup is the reference for inspecting exact content and retaining
earlier outputs. The richer surface earns space only when the developer requests it.

The existing `PerspectiveShell` remains the parent. Inside it, use the catalog's B1
keyboard-velocity archetype as a **single terminal until detail is requested**, not a G3 notebook
or a persistent two-pane layout at entry. Serial input takes the full width; preview and
comparison are parallel reading tasks and can dock alongside it.

`PromptShell { Type:OLTP; Arch:SPA; Layout:MasterDetail; Density:Compact; Nav:TopBar+FloatingContext; Viewport:DesktopBound; Input:KeyboardFirst+PrecisionPointer; Color:DarkAdaptive; Type:Utilitarian; Depth:Flat; Sync:LocalFirst; Persistence:Session; Feedback:Instant+Confirmed; Motion:None; Pacing:Freeform; Transition:HardCut; A11y:WCAG_2.2_AA+ReducedMotion; x-platform:windows; }`

**Type:** Cascadia Mono for the process and its input, Segoe UI for host actions. The switch
signals who owns the next key. **Color:** reuse the AI-DE warm-neutral dark/light roles and reserve
the accent for focus and the selected action. **Space:** a continuous terminal, one modest header,
and no reserved inspector column when it is closed. Separate responsibility with a rule and
spacing, not cards inside cards.

**Medium and triggers:** local HTML direction mockup of a Windows desktop experience (Fluent
keyboard, focus and UI Automation conventions for a future host). UI-T1 does not fire: the primary
job is command/text entry and a qualitative comparison, not numerical modeling. UI-T2 does not
fire: no generated assets. UI-T3 applies to the inspectable model interaction, including refusal,
uncertainty, correction and no automatic rerun. UI-T4 is a target constraint, not a native
qualification claim; no framework or distribution channel is chosen here. Native UI Automation,
keyboard ownership, IME, high contrast, DPI, terminal lifecycle and installation require their own
proof. Microsoft's [Windows keyboard guidance](https://learn.microsoft.com/en-us/windows/apps/develop/input/keyboard-interactions)
calls for logical initial focus, visible focus and predictable tab stops. The fixture applies
those principles to the browser. No credential broker, terminal emulation project, dashboard redesign or routing policy
change belongs in this slice.

## UX delta for the proposal

The October [proposal](../../docs/proposals/local-software-factory-v2.html) makes terminal use explicit and
secondary. This alternative intentionally reverses that presentation choice. It does not revise
the governed Work or System journey, notebook source, authority, permission or attempt contracts
in the [spec](../../docs/specs/workbench-loops-ux.html) §§B2–B5. Those flows still govern what happens once
the developer takes a draft into AI-DE's richer path. The default here does not create a Work Item.

| Moment | Interaction | Recovery |
|---|---|---|
| Open the repo | Focus the native process. The header names the repo and input owner. Type a shell command or start a harness as usual; there is no AI-DE prepare step. | If the repo, terminal or harness is unavailable, name the failed actor. Reconnect or open the profile natively. Never turn raw bytes into a governed request or silently change route. |
| Discover more | One text-labeled **Tools** control and short hints reveal **Preview compiled** and **Compare models**. No panels, setup form or mandatory model choice at rest. | Reopen the tools without resetting the process; closing the inspector restores the terminal caret and keeps both buffers. Native terminal keys stay native when that process owns focus. |
| Bring input into AI-DE | Paste or explicitly take a copy of an available prompt. Edit and add context in the inspector. Keep the native input independent; never scrape shell history or a private terminal buffer. | If there is no copyable text, explain and accept a paste. An edit invalidates only the rich preparation, never the existing terminal session or an earlier run. |
| Inspect or compare | Preview the exact effective text on demand. A compare pins the same input and repository context to two named, separate, eligible routes. Show different results side by side or stacked on narrow screens. Send only from the prepared, explicit action. | Block duplicate or unavailable routes, preserve partial results and label uncertain outcomes. Promote a reply to a new draft only on request, never send it back into the original session. |

This rules out a mandatory modal or wizard, an always-visible model grid, a fake terminal that
parses ordinary text as agent intent, and a hotkey that steals input from a native TUI. It keeps
rich authoring and the wider workbench available as separate, explicit destinations.

## Review

[Open the offline mockup](../../previews/workbench/prompt-shell/index.html) ·
[Read the design review](../../previews/workbench/prompt-shell-review.html) ·
[Original workbench](../../docs/mockups/factory-workbench-v2.html)

Start by typing into the terminal. To explore the extra tools, type a line without sending it.
Open **Tools → Preview compiled**, copy the line into the tool draft and preview the effective
text. Switch to **Compare models** and run the already prepared text on two demo routes.
**Back to terminal** restores the unsent line. Open **Offline mockup · review controls** to
inspect a refusal, a contradicted answer or an unknown outcome.

The mockup uses synthetic input and responses. It does not start a child process, call a
provider or grant permission. The [decision note](../../previews/workbench/prompt-shell-decision.html)
records what a native implementation must establish before it offers these same controls.
