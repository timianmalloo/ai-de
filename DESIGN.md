---
name: AI-DE Workspace
description: Design language for the AI-DE desktop workspace — a dense, calm, evidence-first shell for directing coding agents.
archetype: "PerspectiveShell { Type:OLTP; Arch:HubAndSpoke; Layout:MultiPanelWorkstation; Density:Compact; Nav:Sidebar+CommandPalette+TopBar; Viewport:DesktopBound; Input:KeyboardFirst+PrecisionPointer; Color:DarkAdaptive; Type:Utilitarian; Depth:SoftShadow; Sync:LocalFirst; Persistence:LocalDevice; Feedback:Instant+Confirmed; Motion:Micro; Pacing:Freeform; Transition:HardCut; A11y:WCAG_2.2_AA+ReducedMotion; x-platform:windows; x-framework:wpf; }"
colors:
  # Dark is the operator's default. Every role below has a light value under the same name with a
  # `light-` prefix (one role, two values — modes over the semantic layer, U4); the high-contrast
  # theme maps roles to Windows system brushes by rule and declares no values here.
  surface: "#12151A"
  surface-raised: "#1A1F26"
  surface-sunken: "#0D1014"
  border: "#2A313B"
  text: "#E4E9EF"
  text-muted: "#98A3B2"
  text-disabled: "#7C8896"
  accent: "#5B9DD9"
  # The ink on an accent ground — the ONLY ink any state may paint on {colors.accent}. The code names
  # it AccentContrastBrush (INV-0008); it shares surface-sunken's value by coincidence, not dependency.
  accent-contrast: "#0D1014"
  # The boundary of a control at rest — an input, a numeric field, a button, a select (WCAG 1.4.11
  # needs 3:1 to identify a control); {colors.border} is decorative (a separator) and cannot carry
  # it. Same value as text-disabled by design: one dim grey for "chrome that is not ink".
  border-strong: "#7C8896"
  verified: "#5FB98F"
  inferred: "#D8A650"
  unverified: "#98A3B2"
  stale: "#D8A650"
  danger: "#E07A6F"
  focus: "#8FC0EA"
  splitter: "#2A313B"
  splitter-hover: "#5B9DD9"
  splitter-keyboard: "#8FC0EA"
  drop-target: "#5B9DD9"
  drop-target-fill: "rgba(91,157,217,0.18)"
  drop-forbidden: "#E07A6F"
  float-chrome: "#232A33"
  locked: "#D8A650"
  scrim: "rgba(0,0,0,0.55)"
  # Syntax palette — a deliberately SEPARATE system for the code-node view (Material Palenight
  # family). Chrome tokens above never colour code; these never colour chrome. Documented here so
  # token discipline is satisfied and the craft detector treats them as intentional, not drift.
  syntax-keyword: "#C792EA"
  syntax-type: "#82AAFF"
  # Re-toned from #5A6472 (3.05–3.18:1 on the dark grounds — below the 4.5:1 text floor for the
  # first code node rendered; spec-addendum-c-perspectives §R row 23). 5.35 / 4.84 / 5.57:1 now.
  syntax-comment: "#808C9A"
  syntax-string: "#C3E88D"
  syntax-highlight: "#B08CD9"
  # ---- Light mode values (the same roles; declared so the light contrast census has something to
  # measure — spec-addendum-c-perspectives §R row 24). Every ink clears 4.5:1 on every light ground.
  light-surface: "#F4F6F8"
  light-surface-raised: "#FFFFFF"
  light-surface-sunken: "#E7EBEF"
  light-border: "#C7CFD8"
  light-text: "#1A1F26"
  light-text-muted: "#55606E"
  light-text-disabled: "#5F6977"
  light-accent: "#27649A"
  light-accent-contrast: "#FFFFFF"
  light-border-strong: "#5F6977"
  light-verified: "#1C724A"
  light-inferred: "#7D5900"
  light-unverified: "#55606E"
  light-stale: "#7D5900"
  light-danger: "#A8372B"
  light-focus: "#1B4F7E"
  light-splitter: "#C7CFD8"
  light-splitter-hover: "#27649A"
  light-splitter-keyboard: "#1B4F7E"
  light-drop-target: "#27649A"
  light-drop-target-fill: "rgba(39,100,154,0.18)"
  light-drop-forbidden: "#A8372B"
  light-float-chrome: "#EEF1F4"
  light-locked: "#7D5900"
  light-scrim: "rgba(0,0,0,0.35)"
  light-syntax-keyword: "#6F35A0"
  light-syntax-type: "#1C579B"
  light-syntax-comment: "#5C6674"
  light-syntax-string: "#38651B"
  light-syntax-highlight: "#6C3FA0"
typography:
  ui: "Segoe UI Variable Text, Segoe UI, system-ui, sans-serif"
  mono: "Cascadia Mono, Consolas, ui-monospace, monospace"
  scale: [11px, 12px, 13px, 15px, 18px, 22px]
  # 11px is the KEYSTROKE-LABEL step only - `<kbd>`-shaped, at most 20 characters - never
  # running text. Ruling 147 added this clause; it states what :750 and :1101 already said
  # in prose, so that the constraint travels with the scale rather than sitting two
  # hundred lines away. The craft detector agrees by construction: `tiny-text` fires on
  # text over 20 characters below 12px outside kbd/code/label contexts, and
  # `undersized-ui-text` floors at 11px - so a keystroke label clears both, and a
  # paragraph at 11px does not. Running chrome text starts at 12px.
  weight-normal: 400
  weight-medium: 600
rounded: { sm: 4px, md: 6px, lg: 10px, island: 12px }
spacing: { scale: [2px, 4px, 6px, 8px, 12px, 16px, 24px, 32px] }
elevation: { flat: none, resting: "0 1px 3px rgba(0,0,0,0.28)", raised: "0 4px 12px rgba(0,0,0,0.34)", dialog: "0 8px 24px rgba(0,0,0,0.5)" }
icon: { sm: 16px, md: 20px, lg: 24px, stroke: 1.5px }
motion: { fast: 150ms, base: 200ms, ease: "cubic-bezier(0.2, 0, 0, 1)" }
---

# AI-DE Workspace — design language

The primary user is an expert operator under cognitive load with several live agent sessions. The
surface must be **dense, not cramped; calm, not passive; powerful, not opaque**. Every pixel of
chrome competes with evidence, so chrome loses.

## Principles

1. **Evidence before ornament.** A screen's focal point is always the selected node's provenance, never
   a decoration. If a pixel does not carry evidence, state, or a control, it is spacing.
2. **Confidence is never colour alone.** `{colors.verified}` / `{colors.inferred}` /
   `{colors.unverified}` always ship with a glyph *and* a word — colour is the third signal, never the
   first. This is a correctness rule, not a preference: a colour-blind operator must read the same
   confidence the palette shows.
3. **Absence is a state.** `not recorded`, `stale`, `omitted`, `unknown` are rendered explicitly in
   `{colors.text-muted}` or `{colors.stale}`. An empty result never renders as a clean success.
4. **Dark-adaptive, not dark-only.** Tokens are defined for a dark ground first (the operator's default),
   with a light and a Windows high-contrast mode carrying the same semantic roles.

## Palette roles

| Token | Role |
|---|---|
| `{colors.text}` | primary evidence text |
| `{colors.text-muted}` | secondary metadata, `not recorded` |
| `{colors.text-disabled}` | the ink of an unavailable control — **a pairing, never an opacity** |
| `{colors.accent}` | selection, focus affordance, links |
| `{colors.verified}` | Verified confidence chip |
| `{colors.inferred}` / `{colors.stale}` | Inferred confidence, stale state |
| `{colors.danger}` | failed extraction, delivery failure |
| `{colors.focus}` | 2px focus ring, always visible |
| `{colors.accent-contrast}` | **the only ink on `{colors.accent}` as a ground** — selected-active tab, checked toggle, selected row, mention chip — 6.6:1 on the accent; no other token is legal on the accent ground (text 2.4, muted 1.1, verified 1.2, danger 1.0). The code's `AccentContrastBrush` (INV-0008, `note-20260911-on-accent-ink-is-its-own-token`); the runtime census `ShellContrastCensusTests` re-measures it. |
| `{colors.border-strong}` | the boundary of a control at rest — input, numeric field, button, select — a `ui` pairing (3:1) on every control ground; `{colors.border}` covers separators only (the CD16 deviation is about separators, never control boundaries) |
| `{colors.border}` | 1px separators; never the only grouping signal — decorative, spacing carries the grouping |

*Ratios live in one place: the ink × ground matrix below (both themes). A one-ground column used to
sit here and had drifted from the values it claimed to measure (13.9 vs 14.98); a second store of the
same number is how a design language declares AA it did not compute (TC6).*

### Ink × ground — every pairing a state may render, both themes

The table above measures every ink on one ground. The family that failed the runtime census
(`INV-0007`, 14 of 180 pairings) was the **accent-as-ground** family — a light ink on `{colors.accent}`
at 2.37:1 — which a one-ground table cannot list. This matrix is the rule: **a state names an ink token
and a ground token from the same row and column, and nothing else.** A cell marked `—` is a pairing no
state may use. Ratios are computed from the token values (dark / light); the runtime census re-measures
them on the composed tree and is the acceptance test (spec-addendum-c-perspectives §C7).

| Ink ↓ · Ground → | `surface` | `surface-raised` | `surface-sunken` | `float-chrome` | `accent` |
|---|---|---|---|---|---|
| `text` | 14.98 / 15.29 | 13.57 / 16.56 | 15.62 / 13.82 | 11.86 / 14.61 | **—** (2.37 / 3.11 — the census failure) |
| `text-muted` | 7.16 / 5.90 | 6.48 / 6.39 | 7.46 / 5.34 | 5.67 / 5.64 | — |
| `text-disabled` | 5.07 / 5.14 | 4.59 / 5.57 | 5.28 / 4.64 | 4.01† / 4.91 | — |
| `accent-contrast` | — | — | — | — | **6.60 / 6.22** |
| `accent` (link, glyph, 3px bar) | 6.33 / 5.74 | 5.73 / 6.22 | 6.60 / 5.19 | 5.01 / 5.49 | — |
| `verified` | 7.69 / 5.45 | 6.96 / 5.91 | 8.01 / 4.93 | 6.08 / 5.21 | — |
| `inferred` / `stale` / `locked` | 8.27 / 5.87 | 7.48 / 6.36 | 8.62 / 5.31 | 6.54 / 5.61 | — |
| `danger` | 6.26 / 5.97 | 5.67 / 6.47 | 6.52 / 5.40 | 4.95 / 5.71 | — |
| `focus` (2px outer ring, 3:1 floor) | 9.49 / 7.86 | 8.59 / 8.51 | 9.89 / 7.11 | 7.51 / 7.51 | **1.50 / 1.37 — outer ring only** (see deviations) |
| `syntax-comment` | 5.35 / 5.37 | 4.84 / 5.82 | 5.57 / 4.86 | — | — |
| `border-strong` (1px control boundary, 3:1 floor) | 5.07 / 5.14 | 4.59 / 5.57 | 5.28 / 4.64 | — | — |
| `focus` as the keyboard indicator on a highlighted row (2px inset ring, 3:1 floor) | 9.49 / 7.86 | **8.59 / 8.51** | 9.89 / 7.11 | 7.51 / 7.51 | — |
| `danger` as a glyph/badge stroke (3:1 floor) | 6.26 / 5.97 | 5.67 / 6.47 | 6.52 / 5.40 | — | — |

† `text-disabled` on `float-chrome` (dark) is 4.01:1, below the text floor. **A disabled menu row
therefore never takes the lifted hover ground**: hovering a disabled item leaves it on
`surface-raised` (4.59 / 5.57) and shows the reason. A disabled rail item does not exist (AR3); a
disabled tab is not a state the dock has. Every other `text-disabled` cell clears 4.5:1 in both themes
(an earlier draft of this row stated light values it had not computed — 4.26 / 3.85 — and built a
deviation on them; recomputed from `{colors.light-text-disabled}`, the deviation is gone). A hovered accent fill (Send, New
session, a primary button) is the accent at `brightness(1.12)` — a derived value, not a token; the WPF
slice uses the Fluent accent-light brush; computed 8.24 / 5.22:1 with `accent-contrast`.

## Type

`{typography.ui}` for all interface text; `{typography.mono}` for identifiers, revisions, paths, and
error codes — anything the operator may need to compare character-by-character. Scale steps are
`{typography.scale}`; the pane uses 13px body with 12px labels at `{typography.weight-medium}` and
0.04em letter-spacing for section headers. Numerals in any aligned column use tabular figures.

## Layout

A user-arranged **multi-panel workstation** at `{spacing.scale}` rhythm: 8px inside a row, 12px between
groups, 16px pane padding. Compact density means 28px list rows and a 28px tab strip — enough for a
24×24 target plus separation, no more. Depth is flat: docked panes carry a 1px border and **no**
shadow, `{elevation.dialog}` is reserved for floating panes and modal confirmations. The window is
always a complete, non-overlapping tiling; only floating panes overlap, and only deliberately.

## Motion

`{motion.fast}` for selection, `{motion.base}` for pane section reveal, both `{motion.ease}`. Delivery
status announces immediately through a live region **independent of motion**. Under
`prefers-reduced-motion` every transition becomes an instant state change with the identical
announcement — reduced motion never reduces information.

## States

Every component ships the complete set — default, hover, focus, active, disabled, **loading, empty,
error**, success, plus first-run and overflow. The per-component matrix lives with the component in
[`docs/design/phase-1-walking-skeleton.md`](docs/design/phase-1-walking-skeleton.md#ui-and-interaction-design);
a component missing its empty or error state is an incomplete component, not a styling gap.

## Modes

| Mode | Ground | Notes |
|---|---|---|
| Dark (default) | `{colors.surface}` | The operator's working default. |
| Light | `{colors.light-surface}` — **every role has a declared `light-*` value** (frontmatter; `tools/verify-design-modes.py` refuses a role without one) | Confidence hues re-picked for AA on a light ground, not naively lightened; the ratios are the matrix's light column. Until 2026-09-11 this row was a rule with no values, so the light contrast census had nothing to measure (spec-addendum-c-perspectives §R row 24). |
| Windows high contrast | system colours | **Every ground-only state maps to a system pair, or it vanishes** (black on black): the active rail bar and the selected-active tab → `SystemColors.Highlight` ground + `HighlightText` ink; a menu, palette, picker or list **highlight** → `Highlight` + `HighlightText`; the hover pill on the rail → no ground change (the focus ring, `SystemColors.ControlText` 2px, is the only indicator); field boundaries → `ControlText`; disabled → `GrayText`. Glyph+text confidence keeps meaning when hue is unavailable. No values are declared here because the values are the OS's; the mockups' `hc` theme uses stand-ins and its audit is labelled *not measured*. |

## Performance budget

Node selection → provenance render p95 <100ms; list filter update p95 <250ms; initial selected-view
render p95 <2s on the approved corpus (spec Part C). A degraded result renders a bounded, labelled
state — never a silent omission.

## Prompt shell (exploratory)

The [shell-first prompt slice](docs/mockups/prompt-shell.md) applies `KeyboardVelocity` inside the
workbench. The native process owns the first keystroke. AI-DE's panel is closed by default, with
one text-labeled **Tools** control at the host edge. The native session is not an optimistic
projection of a governed run; the inspector holds a separate draft and shows a send boundary.

Use `{typography.mono}` on the terminal and effective input, `{typography.ui}` for host controls,
`{colors.surface-sunken}` for the terminal, `{colors.surface}` for the inspector and
`{colors.border-strong}` for control outlines. Follow the contrast matrix and its light and
forced-color equivalents. Default spacing uses the existing pane rhythm. A closed panel reserves
no width; an open one docks beside the terminal or flows below it at narrow widths.

| Surface | State and copy |
|---|---|
| Terminal | Ready and focused; unavailable names the active repo/process; no fallback route. Long lines wrap in the fixture; the native process's own rendering is a separate contract. |
| Inspector | Empty: “Paste a prompt or copy the current line.” Read-only effective input, or stale: “Draft changed. Preview it again before running.” |
| Comparison | Missing/duplicate/unavailable route names why the run is blocked. Running keeps its original draft and model routes. Partial or unknown outcomes retain received output and never silently retry. “Unverified” claims remain distinct from observed output. |

Motion inventory: no animated pane, skeleton, or scroll. Opening and closing are discrete layout
changes; streaming or state changes must not remount the terminal or steal focus. Prototype targets:
inspector ready within 100ms of opening on a warm page, no unsolicited first-paint layout shifts,
and zero provider/network dependencies. These are local design targets, not runtime guarantees.
HAX: make capabilities clear, support dismissal and correction, make uncertainty visible. Shape of
AI: a Wayfinder at **Tools**, an explicit compare action, and a disclosure showing what will be sent.
The fixture has no metered usage. A real compare shows route-specific billing context and known
limits before confirmation; unknown quota or cost is not zero.

---

## The workbench (US-9)

The chrome is structural, quiet and obedient. Every pixel of it competes with evidence, so it loses:
1px borders, no gradients, no shadows on docked panes, and **no animation on any layout operation** —
a pane that slides into place is a pane you have to wait for.

### Layout tokens

| Token | Value | Role |
|---|---|---|
| `{colors.splitter}` | `{colors.border}` | The 1px line between panes. At rest it is a border, not a handle. |
| `{colors.splitter-hover}` | `{colors.accent}` | Pointer within the 6px grab zone. The **hit area is 6px; the painted line stays 1px** — a fat line is visual noise, a thin hit target is a usability defect. |
| `{colors.splitter-keyboard}` | `{colors.focus}` | **The edge selected for keyboard resize.** 2px, full length, plus an end-cap marker so the *direction* of travel is legible. This is the one place the workbench draws attention to itself, because a keyboard user cannot see what a pointer user infers from the cursor. |
| `{colors.drop-target}` / `{colors.drop-target-fill}` | accent / 18% accent | The destination a move **will** use, shown before release. |
| `{colors.drop-forbidden}` | `{colors.danger}` | An illegal destination — below minimum size, or the layout is locked. |
| `{colors.locked}` | `{colors.stale}` | Layout-locked indicator in the status strip. Amber, because it is a mode the user must be able to notice they are in. |

### Dock stack states

| State | Treatment |
|---|---|
| docked (default) | 1px `{colors.border}`, `{colors.surface-raised}` ground, tab strip 28px |
| focused | 1px `{colors.accent}` on the stack border + accessible name announced. **The focused pane is always visibly indicated** — Premiere's blue-line idea, which is the one thing that exemplar does better than the rest. |
| floating | `{colors.float-chrome}` title bar, `{elevation.dialog}`. The **only** panes permitted to overlap. |
| collapsed | Reduced to a labelled edge strip. **The surface names remain readable** — collapsing hides a pane, it never erases the knowledge that the pane exists (Eclipse trim stacks, Photoshop icon docks). |
| maximized | Fills the tree; siblings are *temporarily* minimized and remembered as such. Restoring undoes what maximizing did, **never what the user did**. |
| at-minimum | Splitter renders `{colors.drop-forbidden}` for `{motion.fast}` and stops. It does not collapse the pane. |
| locked | Splitters lose their hover affordance; drag is inert; the status strip shows the amber lock. |

### Single-surface stacks keep their tab strip

A stack of one still shows its tab. Hiding it would save 28px and cost the user the surface's name,
its close control, and the drag handle that moves it — and would make the chrome change shape as
surfaces come and go. VS Code and Eclipse both keep it; so do we.

### Motion inventory

| Moment | Duration | Why |
|---|---|---|
| Tab selection | `{motion.fast}` | Confirms the switch without delaying it. |
| Drop-target indicator appear/move | **0ms** | It must track the pointer exactly. Any easing makes it lag the intent it is reporting. |
| Splitter drag | **0ms** | Direct manipulation: the pane edge *is* the pointer. |
| Keyboard resize step | **0ms**, announced | Each arrow press is a discrete committed change. |
| Pane float / dock / collapse / maximize | **0ms** | Layout is structure, not narrative. Animating it costs time on every single operation. |
| Layout switch | **0ms** + announcement | A mode change should be instant and *stated*, not performed. |

**Reduced motion changes nothing here** — there is nothing to reduce. That is the correct outcome
for a workbench, and it is why the motion inventory is short by design rather than by omission.

### Copy (real, in-voice)

- `Move Graph — use arrow keys to choose a destination, Enter to place, Escape to cancel`
- `Resize: left edge of Terminal. Arrow keys adjust. Enter to commit.`
- `Graph moved to the right region.` *(announcement, focus unchanged)*
- `Minimum size reached.`
- `Layout is locked. Unlock to rearrange panes.`
- `Layout "Review" applied — pane geometry and open surfaces.`
- `Restored 5 of 6 panes. "Trace Viewer" is no longer available and was not restored.`
- `Display 2 is not connected. "Terminal 2" was moved onto this display.`
- `Workbench layout could not be read and was reset to the default. Your previous layout file was kept.`
- `Part of your saved layout could not be read and was left out.` *(appended to the restore announcement when part of the saved zone layout could not be read and that part held no surface with a title: no `zones` field, a floating window with no `surfaces` field, or a zone entry the build does not know that holds nothing; code PartialRestore; `LayoutPersistence.PartlyReadSentence`; confirmed by the Owner, T21 node 4)*
- `Part of your saved layout could not be read and was left out: Notebook 2, Graph.` *(the same, when the left-out part held surfaces with titles: their saved titles in saved order, joined with ", ", never an internal id; code PartialRestore; `LayoutPersistence.PartlyReadNamingPrefix`; T21 node 5)*

---

## Facelift — soft islands (spec-app-facelift)

The workbench evolves from **strict-flat** to **soft islands**: the same dense, evidence-first, AA-legible
surface, now with gently rounded, subtly-elevated panes that read as separate cards — the JetBrains
New-UI/Islands register (`kb-wpf-modern-ui-styling`). **Density is unchanged; only the surface softens.** The
evolution is three facet moves on the existing archetype (grammar G9), not a new archetype:
`Depth: Flat → SoftShadow` · `rounded.lg 8px → 10px (+ rounded.island 12px)` · `Nav: +MenuBar`.

### What softens, and the hard limits

| Softens | Stays hard |
|---|---|
| Pane corners → `{rounded.island}`; window → **DWM** rounded corners + system shadow | **`AllowsTransparency=False`** (or the DWM shadow/corners die — `WPF-TRANSPARENCY-TRAP`) |
| Docked island panes gain `{elevation.resting}` | **No effect over an `HwndHost`/WebView2 pane** (airspace — `WPF-EFFECT-OVER-AIRSPACE`) |
| Floating panes/dialogs use `{elevation.raised}`/`{elevation.dialog}` | Shadows are **few, static, cached** (`CacheMode=BitmapCache`); GPU stays flat |
| Theme is **Fluent-wired**, accent-tracks the OS | Softened greys still meet **WCAG AA** (contrast audit fails the gate otherwise) |
| Layout still animates at **0ms** | Confidence is still **glyph + word + colour**, never colour alone |

Mica is a **Windows-11 / .NET-10** enhancement on the window backdrop only (gutters), gated on availability
(Flagged) and never assumed to show *through* hosted panes.

### Icon system

One permissive line-icon set (recommend **Fluent System Icons**, MIT), single `{icon.stroke}` weight,
`{icon.md}` default grid (`{icon.sm}` in dense strips, `{icon.lg}` in the menu). **Every icon-only control
carries an accessible name and a tooltip** — an icon is never the sole label. Icons inherit `{colors.text}` /
`{colors.text-muted}`; the accent icon is reserved for the one primary action per surface.

### Menu & command system

A **menu bar** (the six top-level names are fixed by the perspective-shell section's PS-M1) is the
*discovery* path over the existing command palette (Ctrl+K, the *power* path). A **Command** = `{ id, label, icon, shortcut,
enabled-predicate, disabled-reason }`. Menu-item states: default / hover / focus / **disabled-with-reason**
(the reason shows on hover — an inert control never leaves the user guessing) / checked. The menu bar surfaces
the same commands the palette runs; they never diverge.

### New tokens for the graph & model surfaces

| Token | Value | Role |
|---|---|---|
| `provenance.verified` | `{colors.verified}` + ✓ + "Verified" | An `EXTRACTED` edge / observed fact |
| `provenance.inferred` | `{colors.inferred}` + ~ + "Inferred" | An `INFERRED` edge (DI/ORM/dynamic) — **dashed** in diagrams |
| `provenance.flagged` | `{colors.unverified}` + ? + "Flagged" | An `AMBIGUOUS`/unconfirmed edge |
| `relationship.inferred-stroke` | 1px **dashed** `{colors.inferred}` | Inferred UML/ER relationship — never shown as a solid extracted fact |
| `banner.readonly` | `{colors.locked}` strip + lock glyph + "Derived view — read-only" | On every generated UML/ER/graph model view |
| `metric.legend` | perceptually-uniform ramp + unit legend | Betweenness/community overlay — **never rainbow/jet** (TQ3) |

**Provenance is a correctness rule, not decoration:** an inferred edge rendered identically to an extracted one
is `GRAPH-PROVENANCE-LAUNDERED` (kg-visualization-ux-expert, hard escalation). Colour is the third signal; the
glyph and the word carry it when hue is unavailable.

### The graph canvas's knowledge-inclusive toggle (Ruling 166 (1); Ruling 169)

The representation selector for the knowledge corpus (design WL-S §8; Ruling 149 (2)) is one toggle in the
graph canvas's toolbar, beside Group. It is a mode of the one `canvas` kind, never a second graph surface.

| String | Words | Code |
|---|---|---|
| Visible text | `Knowledge-inclusive` | `CanvasPage.KnowledgeModeText` |
| UI Automation name | `Knowledge-inclusive mode` | `CanvasPage.KnowledgeModeName` |

It is a native button with `aria-pressed`, so UI Automation reads it as a Toggle. It starts **off**, which keeps
the docked graph code-only. Its state belongs to one canvas instance and lasts for the session only, like Group:
it resets when the canvas reopens, and the layout does not store it (Ruling 169).

### §4a rendering tokens — bounded reads & emphasis (Core→Design requests)

The Core session's view models admit their own bounds (`EvidenceRead.Shortfall`) and carry a dominant
crossing target (`ContextEdge.DominantTarget`/`DominantCount`) and a declared flag
(`ContextMapView.IsDeclared`). Design renders each as an explicit state — a bounded read must never
look complete, a dominant class must not hide in a grey suffix, and an undeclared map is an empty
state, not a sentence.

| Token | Value | Role |
|---|---|---|
| `count.lower-bound` | `≥ N` in `{typography.mono}` + `capped` chip (`{colors.inferred}`) + tooltip naming the cap | A capped/bounded count — visually distinct from an exact count so a shortfall never reads as complete |
| `count.exact` | `N` in `{typography.mono}`, `{colors.text}` | A complete count (no cap bit) |
| `emphasis.dominant` | chip in `{colors.accent}` at `{typography.weight-medium}`, width ∝ `DominantCount` share | Promotes the dominant crossing class out of the grey suffix |
| `emphasis.dominant-bar` | 3px `{colors.accent}` share bar under the crossing row | The "57 of 72 are ORM" signal, made glanceable |
| `state.not-declared` | first-run empty state: `{icon.lg}` glyph + one line + first-action button | `IsDeclared == false` — an empty state, not a heading + muted paragraph |

**The bounded-read rule is a correctness rule (`EvidenceRead.Shortfall`):** a count that is a lower
bound and one that is exact must be **distinguishable at a glance**. `20,000 results` and `≥ 20,000
results (capped)` are different claims; rendering them identically is the surface inventing the
completeness the read could not establish — the same failure class as provenance laundering.

---

## Loomkeeper Observatory

### Direction brief

**User and state.** A multi-agent technical lead arrives with several repositories and terminals in
motion. They are time-constrained, skeptical of inferred claims, and looking for the one session or
learning decision that needs intervention.

**Job-to-be-done.** See which agent threads are healthy, what they share, how each served its stated
goal, what Loomkeeper could not observe, and which repeated patterns deserve review.

**Archetype.** G6 Multi-Panel Data Terminal, specialized to the existing AI-DE workbench:

`LoomkeeperObservatory { Type:DSS; Arch:SPA; Layout:MultiPanelWorkstation; Density:Compact; Nav:CommandPalette+Sidebar; Viewport:DesktopBound; Input:KeyboardFirst+PrecisionPointer; Color:DarkAdaptive; Type:MonospaceTechnical; Depth:SoftShadow; Sync:LocalFirst; Persistence:LocalDevice; Feedback:Instant+Confirmed; Motion:Micro; Pacing:Freeform; Transition:HardCut; A11y:WCAG_2.2_AA+HighLegibility; }`

**Defining qualities.**

- **Vigilant, not alarmist.** Attention comes from evidence-backed exceptions, never animated noise.
- **Forensic, not punitive.** Scores open into evidence and disputes; the surface never ranks people.
- **Dense, not cramped.** Linked panels expose many sessions while spacing still expresses groups.

**References.**

- Bloomberg/TradingView: linked multi-panel monitoring and tabular numerical scanning; not their
  financial color semantics.
- Linear: keyboard economy, quiet hierarchy, and fast focus movement; not its visual identity.
- Datadog: monitor-to-drill workflow and persistent system health; not equal-weight bento cards.
- AI-DE workbench: the existing activity rail, soft islands, confidence language, and local-first
  evidence contract.

**Anti-goals.** No leaderboard, gamified grade, crypto dashboard, equal KPI tiles, rainbow heatmap,
chat-first navigation, pulsing status wall, opaque "AI says" judgment, or happy-path-only mock data.

**Personality decisions.**

- **Type:** `{typography.ui}` for reading and `{typography.mono}` for paths, identities, timestamps,
  score points, versions, and units. The UI font keeps density legible; mono marks inspectable facts.
- **Color:** `{colors.accent}` is reserved for focus and selected context; `{colors.verified}`,
  `{colors.inferred}`, `{colors.unverified}`, and `{colors.danger}` retain their evidence meanings.
  Status always carries a glyph and word, so color never decides meaning.
- **Space:** compact `{spacing.scale}` rhythm: tight within a session/evidence group, wider between
  groups and panels. Borders are secondary to spacing and surface shifts.

### Trigger map

| Trigger | Applies | Consequence |
|---|---|---|
| UI-T1 expert quantitative | Yes | Tabular numerals, explicit units, uncertainty, provenance, virtualized large lists, no rainbow/jet. |
| UI-T2 generated assets | No | No generated imagery, personas, or motion are needed. |
| UI-T3 model-facing | Yes | Not Recorded, Advisory, Disputed, Quarantined, Blocked, and Retracted are first-class; evidence and oversight precede feedback/promotion. |
| UI-T4 native desktop | Yes | Windows/Fluent keyboard, focus, treegrid, pane, high-contrast, and reduced-motion conventions govern. |

### Surface hierarchy

The focal point is the **session needing attention**, not the aggregate score. The default composition:

1. **Scope and watcher posture** - repository selector, local-only policy, Watcher Health.
2. **Sessions treegrid** - repository/worktree grouping and the selected session.
3. **Session detail** - Activity, Trace, and Weave Scorecard for the selected Work Episode.
4. **Inspector** - evidence, trust, policy, and version for the selected item.
5. **Peer surfaces** - Message Board, Leaderboard, Daydreams, Configuration, Privacy & Capture, Watcher Health.

**Leaderboard and standing.** The Leaderboard ranks harness, model, and harness-model within one
task class and score schema version; every cell carries cohort size and Evidence Coverage, and a
below-minimum or single-human cell renders **Not Comparable**, never a rank. Ranks, cohorts, trends,
and coverage use `{typography.mono}` tabular numerals. Each watched agent's per-turn standing shows
rank, trend, and one evidence-backed reason per dimension, never a single optimizable target.

**Configuration and credentials.** Configuration sets watched harnesses, models, and repositories,
and the credentials the watcher uses. Credentials render only as masked references, never as plain
values, and never appear in logs, board, scores, or learning. The watcher is local-only by default;
a credential-backed egress path stays off until an explicit opt-in notice is accepted, and `Egress
blocked` is the default state.

**Why Trace remains separate from Activity.** Activity is a chronological, human-readable trajectory;
Trace is a causal parent/child span tree used to diagnose which tool or subagent produced an outcome.
They share source events and answer different questions. The separate tab earns its place by
preserving causality that a flat timeline hides.

**Why the review harness includes constrained viewports.** The production archetype remains
`Viewport:DesktopBound`. Mobile/tablet modes are review instruments that stress pane reflow, focus,
and overflow inside a constrained window; they are not a commitment to ship a mobile layout.

**Why a promoted-learning example appears beside a candidate.** The review artifact must expose both
the pre-promotion gate and the post-promotion Retract/Supersede path in one selectable Daydream state.
Production selection shows one detail at a time.

### Status language

| State | Glyph + word | Token role | Meaning |
|---|---|---|---|
| Verified / Alive | check / `Verified`, solid dot / `Alive` | `{colors.verified}` | Observed evidence or fresh liveness. |
| Advisory | tilde / `Advisory` | `{colors.accent}` | Qualitative assessment; never a correctness fact. |
| Inferred | tilde / `Inferred` | `{colors.inferred}` | Reasoned from evidence, not directly observed. |
| Stale | clock / `Stale` | `{colors.stale}` | Was observed, but the time boundary expired. |
| Not Recorded | question / `Not recorded` | `{colors.unverified}` | Evidence is absent or untrustworthy. |
| Disputed | split arrows / `Disputed` | `{colors.focus}` | A superseding adjudication is open or recorded. |
| Blocked | stop / `Blocked` | `{colors.danger}` | A hard floor failed; no numeric headline. |
| Quarantined | shield / `Quarantined` | `{colors.inferred}` | Untrusted or forged content cannot influence authority. |

Shared hue never carries the distinction: Inferred and Stale use different glyphs, words, and row
semantics even when both use amber.

### Sessions treegrid

One roving tab stop. Up/Down changes row; Left/Right collapses or expands repository/worktree groups;
Home/End moves to boundaries; type-ahead selects a matching identity. Virtualization preserves the
focused session identity and reports set size/position. Selection updates the detail pane without
moving focus.

### Scorecard

The hard-floor strip is first. A complete score reads `73 / 100`; incomplete evidence reads
`58 / 70 observed` and is never rescaled. **Evidence Coverage** is adjacent and independently
labelled. Every dimension row exposes source evidence within two actions. Advisory stability,
rubric/model/schema versions, task class, and residual uncertainty remain visible.

The headline has no pass threshold. `Blocked`, `Not scored`, and `Partial` are states, not low numbers.

### Component state matrix

| Component | Complete states |
|---|---|
| Observatory shell | loading, first-run, ready, watcher offline, partial ingest, error, overflow |
| Sessions treegrid | alive, idle, stale, ended, asserted, conflict, blind spot, shell/not scored, focused virtual row |
| Activity / trace | loading, empty, ready, truncated, quarantined, error |
| Scorecard | scoring, complete, partial, Not Scored, Blocked, Advisory, Disputed, stale-input/recomputing, stale-version |
| Message Board | empty, unanswered, acknowledged, quarantined, failed write/draft preserved, stale read, overflow |
| Daydreams | observation, candidate, needs disconfirm, disconfirmed, promotable, promoted, deferred, rejected, retracted, retraction failed |
| Privacy & Capture | notice, capture off/on, redaction failed/drop confirmed, egress blocked, deletion preview/in-progress/partial/complete |
| Watcher Health | healthy, ingest lag, event gap, adapter degraded, grader unavailable, storage pressure, learning-effect counter-metric, offline |
| Command palette / search | default, loading/slow, no results, error, results |

Every empty state uses the `state.not-declared` shape: one symbol, one true sentence, one first action.

### Motion and status announcements

| Moment | Duration | Purpose |
|---|---|---|
| Row selection/focus | `{motion.fast}` | Confirms context without moving layout. |
| Pane/tab switch | 0ms | Operational navigation should not wait. |
| Score recompute completion | `{motion.fast}` color/weight change only | Shows new evidence without counting-up theater. |
| Watcher-wide failure/recovery | 0ms visual state + polite announcement | The state matters; animation does not. |
| Score/rubric/guidance update notice | 0ms static dismissible notice | Prevents a second animated focal point. |

Watcher-wide failures and completed consequential actions announce once through a polite atomic live
region. Heartbeat ticks and routine row updates never announce individually; they are coalesced.
Reduced motion collapses all transitions to zero while preserving the announcement.

### Required copy

- `Watcher offline - sessions continue, observations are paused.`
- `Not recorded - this session did not publish a goal.`
- `Blocked - the correctness floor failed. Open the evidence before continuing.`
- `Advisory - qualitative assessment from rubric v3.`
- `Evidence coverage 78% - 2 required signals were unavailable.`
- `This score evaluates agent behavior for your improvement. It is not a personnel rating.`
- `Local-only - no work content leaves this device.`
- `Registration rejected - another process claimed this session identity. Review the source or start a new session generation.`
- `Message not posted - the repository board could not be written. Your draft is preserved.`
- `Redaction failed - the captured content was dropped before it was stored.`
- `Promotion needs a disconfirming check and your approval.`
- `Deletion is incomplete - 2 derived records remain. Retry the unfinished steps.`
- `Retraction failed - the prior guidance remains in force. Review the failed projection.`

### Performance and accessibility

The reference corpus and p95 budgets are in `spec-agentic-watcher-substrate`. Lists virtualize without
focus loss; state changes cause no layout shift. WCAG 2.2 AA applies to the Observatory, including
target size, focus not obscured, non-drag alternatives, correct treegrid roles/values, high-contrast
mode, and a table/list equivalent for any graph. All values in aligned columns use tabular figures
and explicit units.

---

## The front door — sheet, composer, canvas strip

*Added by `/ui-design` (elevate) from operator feedback on the running app; the review and its ranked
plan are [`docs/reviews/ui-operator-feedback.md`](docs/reviews/ui-operator-feedback.md) and the mockup
is [`docs/mockups/session-front-door.html`](docs/mockups/session-front-door.html). This section adds
**no new colour**. Every rule below is coverage, placement or copy, because the measurement said the
palette was never the defect.*

### Token coverage is opt-out, not opt-in (the rule this section exists for)

The shell themes its **containers** and leaves its **leaves** to the platform. WPF's platform default
is a light theme, so every control created without an explicit brush renders light-on-dark or
black-on-dark, and every newly added control regresses silently. Measured: seven sites of near-black
ink at **1.15:1** and **1.27:1** against a themed ground, and one site of light ink at **1.22:1** on a
platform-default white list.

| Rule | Statement |
|---|---|
| **TC1** | A theme is a set of **implicit (`TargetType`-only) styles** over the base control set, not a set of per-element brushes. The base set is: `TextBlock`, `TextBox`, `Button`, `ToggleButton`, `ComboBox`, `CheckBox`, `RadioButton`, `Label`, `ListBox`, `ListBoxItem`, `TreeView`, `TreeViewItem`, `TabItem`, `PasswordBox`, `RichTextBox`, `Expander`, `GroupBox`, `Window`. |
| **TC2** | **A partial pairing is worse than none.** Theming a foreground without its background, or the reverse, produces the inverse failure. The `ListBoxItem` foreground was themed and its `ListBox` background was not; the result is `{colors.text}` on platform white. Ink and ground are set together or neither is set. |
| **TC3** | A resource key that does not resolve **fails silently**. A resource reference to a missing key is a no-op: no exception, no log, no visual difference from "not themed yet". Every key a control names must exist, and that is a check, not a habit. |
| **TC4** | A window's **non-client area is not part of the app's theme**. Every top-level window opts its caption into the platform's dark mode explicitly, or it ships the OS scheme against the app's ground. |
| **TC5** | **One palette, one copy.** A value duplicated into a stylesheet, a web asset or a recolour map is a second palette that drifts. Hosted web surfaces receive the tokens; they do not restate them. |
| **TC6** | Contrast is **computed from the rendered pairing**, never asserted in prose. A design artifact that states a ratio it did not measure is the mechanism by which a design language can declare AA while the product ships text at 1.15:1. |

**Disabled is a state, not an opacity.** Compositing `{colors.text-muted}` at 50% over
`{colors.surface-sunken}` measures **2.73:1**, below the 3:1 floor for a meaningful graphic. A disabled
control carries its own token pairing that clears the floor, plus a reason on hover. An unreadable
control is not a gentler way of saying unavailable.

That pairing is `{colors.text-disabled}`, and it is a token because it was already a value: the same
grey appeared three times as a raw literal on the disabled menu-item foreground, which is one palette
copy per site waiting to drift (TC5). It measures **5.1:1 on `{colors.surface}`**, **4.6:1 on
`{colors.surface-raised}`** and **5.3:1 on `{colors.surface-sunken}`** — computed from the resolved
brushes by `ContrastFloorTests`, not asserted here (TC6). It is deliberately dimmer than
`{colors.text-muted}`, so *unavailable* and *secondary* remain different readings, and it clears the
**text** floor rather than merely the graphic one: an operator has to be able to read what it is they
cannot use.

### Required fields — a required answer is explained where it is asked

The session task class is required and has no default, and that is correct: it is the cohort key every
comparison is scoped by, and a guessed class is indistinguishable from a chosen one afterwards. The
failure was never the requirement. It was asking for a closed vocabulary through an open text box, and
explaining the rule in the vocabulary of the subsystem that needs it.

| Rule | Statement |
|---|---|
| **RQ1** | A value whose only use is **exact equality against a set** is entered by choosing from that set. A free-text box for such a value makes a typo indistinguishable from an answer, and a typo here is worse than a default: it forms a cohort of one, renders `Not Comparable`, and silently removes the episode from the cohort it belonged to. |
| **RQ2** | The explanation says **what the choice decides for this operator**, not what the mechanism is called. "A defaulted class ranks in the wrong cohort" names a mechanism. "A session's score is only ever compared against sessions of the same class" names a consequence. |
| **RQ3** | The explanation sits **at the field**, above the control, before the answer is needed. Not in a footnote under the buttons. |
| **RQ4** | **Required-and-undefaulted is a visible state**, `{colors.inferred}` with a glyph and the words *Required, no default*, flipping to `{colors.verified}` and *Answered*. It is never a bare asterisk, and never colour alone. |
| **RQ5** | A **disabled primary action states its reason adjacent to itself**, in the same row, naming the field: *Choose a task class to create the session.* An inert control never leaves the operator guessing. |
| **RQ6** | **Recall is not a default.** The operator's own last answer may be offered as a one-click chip, labelled as a suggestion. Nothing is pre-selected, so the type-level no-default contract and the reflective test that pins it both still hold. |

**Erratum after Ruling 72 (2026-09-11, node D2).** The sheet's task class is a **default task class**,
preselected **`free-form`** (an explicit, visible value: *"no class ranks the turn"*), changed per prompt
from the turn's decoration line (SC3). RQ1–RQ3 stand (a closed vocabulary chosen from its set, explained
at the field); **RQ4 and RQ5 no longer have a case**: there is no required-and-undefaulted state and no
disabled Create waiting on a class; **RQ6 reads**: the last session's class is offered as a one-click
chip that makes it *this session's* default, and `free-form` is what is preselected. The budget is no
longer a prefilled number (PS-S1 erratum below). `new-session-sheet.html` renders both.

### The composer is a document, not a text box

The session pane is a **serial-entry task inside a parallel-reading surface**. Reading is parallel and
entering is serial, so the composer needs a focal point of its own. The shipped surface gave its
largest, brightest element to a **read-only** compiled view, which is why the operator reported no
editor. The reference the operator named is the Claude application, and the shape the spec already
asks for is a notebook of blocks.

| Region | Rule |
|---|---|
| **Session header** | 28px. Name, workspace, the answered task class as a chip, backend health. The chip is where the sheet's required answer goes on being useful. |
| **The Score** | Prior blocks, each with its id in `{typography.mono}`, its shape (message or goal block plus tier), its confidence as glyph and word and colour, its event count, and its per-block actions. It scrolls; it is the reading half. |
| **The composer card** | An island at `{rounded.island}` with `{elevation.resting}`, pinned below the Score, bordered in `{colors.accent}` while focused. It owns the submission-shape tabs, the editor, the context recipe, and one primary action. |
| **The editor** | The **largest element in the pane**, on a `{colors.surface-sunken}` ground, with a visible caret, focus on session open, and a placeholder that teaches the first action rather than naming the field. |
| **The context recipe** | Mentions render as removable chips in `{typography.mono}` carrying their pin. What the operator sees is what the conductor receives; an invisible recipe is an unverifiable one. |
| **Compiled view** | A **disclosure inside the card footer**, collapsed by default, on `{colors.surface-sunken}` in `{typography.mono}`. It is read-only, so it is never the most prominent field on the surface. |
| **The send row** | One accent primary carrying its chord. Disabled, it states its reason beside it in `{colors.inferred}`. The lease sentence is that reason, not a free-floating line. |

**Complete states for the composer** *(superseded by the perspective-shell section's state set and
`conversation-composer.html`; kept for the front-door mockup's record)*: first-run, drafting,
staged, sending, streaming, refused / wrong answer, error with recovery, overflow.

### The canvas mode strip — one mode now, N later

| Rule | Statement |
|---|---|
| **MS1** | The strip is **one 28px row whose geometry never changes**. Only its population changes, driven by the mode catalog's size. |
| **MS2** | At **one** mode it renders the **pane title**: 12px, `{typography.weight-medium}`, 0.04em, `{colors.text-muted}`. That is the form every other pane uses, so it reads as native rather than as a tab bar with one tab. |
| **MS3** | At **two or more** it renders the workbench's 28px tab strip, and the **split control appears**, bound to catalog size rather than hard-coded. Registering a mode is adding a row; nothing else edits. |
| **MS4** | Neither form is a degraded version of the other, and the transition is a population change, not a layout change. |
| **MS5** | **This does not contradict "single-surface stacks keep their tab strip".** That rule governs **dock stacks**, where the tab carries the surface's name, its close control and its drag handle. A canvas mode carries none of those; it is a view selector inside one surface, so at one mode the pane title is the honest form. |

### The activity rail — destinations, and one action

| Rule | Statement |
|---|---|
| **AR1** | The rail's group holds **destinations**. A verb does not join it. |
| **AR2** | The **one primary action** sits above the group, separated by a divider, in the accent fill. That is the one place the accent is reserved for a primary action. |
| **AR3** | **A rail item is present only if it does something.** A disabled placeholder announcing a mode that does not exist is dead UI, and at rest it is indistinguishable from the one item that works. |
| **AR4** | **Focus is a ring that is actually drawn.** A focus trigger that changes a border *colour* on a control with zero border *thickness* renders nothing. The ring is its own 2px outline, not a recoloured border. |
| **AR5** | No capability's **only** door is an icon in the rail. Every rail destination also has a catalog command, so it reaches the menu, the palette and a chord. |

### Copy added by this section

- `Required, no default`
- `Choose a task class to create the session.`
- `A session's score is only ever compared against sessions of the same class. Pick the one that matches the work.`
- `Your last session used ui-feedback. One click applies it. It is a suggestion, not a preselection.`
- `Describe the change. Press / for a skill, @ to attach context.` *(superseded by the perspective-shell section's placeholder)*
- `Draft staged, not sent`
- `This session has no blocks yet.`
- `Console is the only canvas mode in this phase.`
- `Understand: the graph and the tree`
- `Nothing has run yet. Send the first message and the merged stream appears here.`
- `Block b3 is waiting on a ready agent backend. The draft is preserved and was not sent.`
- `A session opens without a ready backend; a run needs one.`

### Recorded deviations (CD16)

| Deviation | Reason |
|---|---|
| `{colors.border}` measures **1.39:1** on `{colors.surface}`, below the 3:1 floor for a UI component boundary | Already declared in the palette table above: the border is decorative and **spacing carries the grouping**. It is never the only signal separating two regions. Re-stated here because a measurement that looks like a failure needs its disposition beside it. |
| The 28px dense strips trip the detector's *cramped padding* rule | 8px of vertical inset is arithmetically impossible inside a 28px row that also holds a 24px control. The density is the archetype's (`Density:Compact`) and the horizontal inset is a full `{spacing.scale}` step. |
| A composer island sits inside a bordered pane, tripping *nested cards* | The soft-islands register is exactly a card inside a pane. The nesting is one level and it is the facelift's stated direction. |

---

## The perspective shell — three benches, one conversation

*Added by `/ui-design` (elevate) for `spec-addendum-c-perspectives`; the review and its ranked plan are
[`docs/reviews/ui-perspective-shell.md`](docs/reviews/ui-perspective-shell.md) and the mockups are
[`docs/mockups/perspective-shell.html`](docs/mockups/perspective-shell.html),
[`docs/mockups/conversation-composer.html`](docs/mockups/conversation-composer.html) and
[`docs/mockups/new-session-sheet.html`](docs/mockups/new-session-sheet.html). This section adds
**one ink role** (`{colors.accent-contrast}`, now explicit as the only ink on the accent ground), **one boundary token** (`{colors.border-strong}`), **re-tones one** (`{colors.syntax-comment}`), and
declares the **light values** of every role. Its acceptance test is the runtime contrast census, `tests/AiDe.App.Tests/ShellContrastCensusTests.cs` (INV-0008), over the composed shell and the composer page in both themes (spec §C7). Everything else is pairing, placement, rhythm and copy.*

### Direction brief (DX5)

**Who, and in what state.** The operator: one technical lead, one screen, three jobs on one repository,
serially, many times a day. They arrive **in flow** (a terminal live, a console streaming, a permission
request due) and never browsing. Eighty percent of their time is in Factory, talking to a session.

**The job.** Be in **one use case at a time** with the surfaces, the menu and the default arrangement
fitted to it: **J1** drive agentic coding by talking to a session as in a chat; **J2** walk the graph;
**J3** understand the code broad-to-specific. The shell's own job is the switch between them, and the
switch must feel like *turning to a different bench in the same workshop*: instant, stated, lossless.

**Archetype.** The shell's signature is the frontmatter's `PerspectiveShell { … Arch:HubAndSpoke … }`
(spec §C1): the rail is the hub, each perspective a spoke; **the spokes are read in parallel** (three
destinations always visible with their state) **and entered serially** (exactly one body). Verified
against the shape of each task inside it: the Factory and Understand hosts are parallel-reading
`MultiPanelWorkstation`s; Review is an empty host until WL-5 admits its first kind (design D3); **the composer
is serial entry and takes D1 · Generative Stream Thread as its nearest row** (`Feedback:Generative`,
U13–U15 adopted; `Layout:StreamingThread` not adopted: the thread is the session document, composer
beside canvas, not an auto-scrolling column); the New Session sheet is one short form, `Pacing:UserDriven`
inside a modal, no wizard. The header's previous `Arch:Desktop` was not a grammar value and `Depth:Flat`
lagged the facelift; both corrected here (`docs/notes/addendum-c-design-signature.md`).

**Three adjectives, and their opposites.** **Fitted, not cluttered** (nothing on screen that is not
about the job the operator is in). **Conversational, not clerical** (the composer is a message you
write, whose structure appears beneath it; never a form you fill above a render). **Legible, not dim**
(every ink is a token pair that clears AA in both themes; the operator's directive, verbatim: *"stop
putting dark fonts on dark backgrounds"*). Inherited from the spec: *predictable, not surprising*;
*quiet, not decorated*.

**Named references, and what is taken.** **Eclipse perspectives**: a task-scoped view set with a menu
contribution, switched often; not its chrome (fetched, spec §A11). **VS Code's activity bar**: an
icon-only rail, one active item, tooltip + accessible name; not its colours (fetched, spec §A11).
**Outlook for Windows**: `Ctrl+1 … Ctrl+8` switch its top-level views (Mail, Calendar, People …), which
is the Fluent-side precedent for `Ctrl+1/2/3` as perspective gestures (support.microsoft.com, fetched
2026-09-11 **[Verified]**). **Cursor's chat input**: `@` typed in the one input attaches context with
suggestions as you type (cursor.com/docs, fetched 2026-09-11 **[Verified]**; how a selection renders is
not documented there, so chips are this design's choice **[Inferred]**). **The Claude application**: the
operator's own comparable (*"does not feel like a chat conversation"*): one editor, attachments beneath
the text, settings elsewhere; **not** bubbles, avatars or a centred column. The operator's verdict is the
evidence; the product was not fetched **[Flagged]**. **JetBrains New UI / Islands**: the facelift's
register, unchanged.

**Anti-goals.** Not a dashboard of equal tiles. Not a form of boxes above a render. Not a chat of
bubbles. Not a rail of placeholders (AR3: the 4-mode rail that was tried and deleted). Not dim-on-dark
or light-on-light, in any state, in either theme. Not a slide between destinations (three directions,
no meaning). Not a per-prompt settings field, ever (Ruling 56), and not a tier field anywhere the operator types (the operator's correction of 2026-09-11: tier is compiled, not typed). Not the accent as decoration.

**Constraints.** WPF on Windows (.NET 10), Fluent conventions, UI Automation names and states, a
high-contrast mode that maps to system colours; AvalonDock hosts and the named-zone model unchanged; the
composer editor is a WebView2 page (no effect over it, airspace; tokens reach it as CSS variables);
`Density:Compact` with 28px rows and strips; one screen, startup width; WCAG 2.2 AA is a hard floor with
the runtime census (§C7) as its acceptance test; no generated imagery.

### Personality in three moves (DX6)

- **Type.** `{typography.ui}` for chrome and the conversation; `{typography.mono}` for a path, a write
  scope, a compiled prompt: anything the operator must read character by character before an agent
  acts on it. The composer's editor is UI type, not mono: it is a message, not code.
- **Colour.** One accent, spent on exactly three things: the rail's primary action, the one active
  destination / selected-active tab (one of each on screen at any instant), and links + focus. Semantic
  hues only beside a glyph and a word. In light mode the accent darkens to `{colors.light-accent}` so
  the same three uses clear the floor; nothing is "lightened".
- **Space.** The compact rhythm: **4 within a line, 8 between lines, 12 between regions, 16 pane
  padding**, and within-group visibly tighter than between-group. Lines of text are grouped by spacing
  and a hairline, never by a box: the composer has zero bordered fields at rest.

### Trigger map (mapped at Stage 1)

| Trigger | Fires? | Consequence here |
|---|---|---|
| UI-T1 expert/quantitative | **Narrowly** | The routing shell is not a quantitative surface (its nearest rows are H1/G6 already). TQ2/TQ7 apply to every number it shows: `budget` with its unit and precision, `fan-out 3`, `showing 40 of 212`, `3 panes`: tabular numerals, unit-bearing, a lower bound rendered as one. |
| UI-T2 generated assets | **No** | Nothing under `docs/assets/` is produced; VA1–VA22 inert. |
| UI-T3 fronts a model | **Yes** | The composer fronts the assist deriver (D-5) and the conductor. Wrong derivation, refused send, lane refusal and "no provider" are first-class states; Governor / Trust-builder→Disclosure / Wayfinder named below. |
| UI-T4 native client | **Yes**: `native-desktop` · `windows` · `wpf` · distribution: local unsigned build · a11y API: UI Automation · HIG: Fluent | The HTML mockups are direction evidence only. Native PASS is the runtime Proof Pack (spec §A13 P-1…P-13), measured at the slice; the review lists every row as *not measured* rather than claiming it. |

### "Not chunky", measured (the density contract)

The operator's word is *chunky*; the diagnosis is a set of numbers the mockup meets and the slice must
meet at the shell's startup width (P-12):

| Property | Value | Why |
|---|---|---|
| Chrome above the editor's first line | **28px** (the session header) | One row. The shape control and the settings affordance live in it; nothing else sits above the message. |
| Editor share of the composer zone | **≥ 45 %** of the zone height; never below its declared minimum (5 lines, 130px) | The message is the focal point; everything beneath it is derived from it. |
| Rows beneath the editor | **4 at rest** (structure collapsed to one line · inherited settings · write scope · compiled summary), **7 with the structure expanded**, each **24px** | Lines of 12px type, not boxes. Expanding the structure adds three 24px lines beneath the editor and never moves its top edge. Measured at the shell's startup Center height (≈ 580px). |
| Bordered text fields at rest, other than the editor | **0** | A line of text is grouped by spacing and a hairline, never by a box (DX13). The editor carries a `{colors.border-strong}` boundary because it is an input (1.4.11); nothing beneath it does. |
| Type sizes in the composer | **3**: 13px editor · 12px lines and labels · 11px key labels (`Ctrl+Enter`) | Hierarchy by scale, not weight (DX12); the 15px empty-state heading belongs to the canvas beside it. |
| Animated moments in the composer | **2**: structure expand `{motion.base}`, derived-mark clear `{motion.fast}` | Plus the caret. Nothing else moves (DX19). |
| Per-prompt settings fields | **0** | Ruling 56 as corrected by the operator (2026-09-11): the fan-out **ceiling** and the budget are read from the session and shown as one muted line that links to their one home; **tier is not typed anywhere**: it is a decoration the compile step attaches to the compiled prompt, shown on the compiled disclosure as a derived value the operator sees and confirms at send. |

### The rail: one action, three destinations (AR1–AR5 kept; PS-R1–PS-R4 added)

| Rule | Statement |
|---|---|
| *(composition, active signal)* | The rail's composition (New session above the divider; Factory · Review · Understand; Tests reserved and absent) and the active signal (the 3px bar plus the accent glyph; the pill is decorative) are spec §B2 and §C3 and are not restated here. |
| **PS-R2** | The destinations are a **single-selection group with manual activation**: one selected item; **Up/Down move focus only** (nothing switches, nothing announces); **Space, Enter, the bound gesture, or a click switch**; Tab leaves the rail (roving tab-stop); activating the selected item is a no-op that emits nothing. Exposed to UIA as a vertical **tab list** (`TabItem` with `SelectionItemPattern`, `IsSelected` = active), not as radio buttons: a WPF `RadioButton` group selects on arrow, which would switch perspective on the first Down and make the *opening* state ("focus stays on the trigger") impossible. Deviation from spec §C4's "radio-group item", recorded with this rationale; the View menu keeps `menuitemradio`. |
| **PS-R4** | Every rail glyph is a registry entry (`IconAdd`, and three new ones, `IconFactory`, `IconReview` and `IconUnderstand`, drawn on the `{icon.md}` grid at `{icon.stroke}`), never inline path data. The tooltip is *"Factory — Ctrl+1"* with the keystroke **rendered from the bound `KeyGesture`'s display string**; no bound gesture, no keystroke shown. |
| **PS-R5** | **The rail follows the body; it never leads it.** The selection has one writer — the presenter's change event — so a destination can never read as selected while its body is not on screen; every other path a list selects on (a page key, a right-click, typeahead, the UIA `Select()`, a programmatic selection) is reverted and becomes an activation request; Tab enters the group on the selected destination and its container is never a one-stop (`TabNavigation=Once`) group. The window title reads *"<workspace> — <Perspective> — AI-DE"* and the status strip names *"<Perspective> perspective"* after every switch (spec §C6); the switch itself is one `shell.mode` line (from · to · trigger · `first_entry` · `outcome` · `error_code`) and, at the new body's first layout pass, one `shell.mode.shown` line with `duration_ms` (US-C12). |

| Rail item state | Ink | Ground | Extra signal |
|---|---|---|---|
| rest | `{colors.text-muted}` | `{colors.surface-sunken}` | none |
| hover | `{colors.text}` | `{colors.surface-raised}` | tooltip |
| focus | as rest/hover | as rest/hover | 2px `{colors.focus}` **outer** ring (`{colors.focus}` on the accent-filled New session item is 1.5:1, so the ring is never inset there) |
| **selected (active)** | `{colors.accent}` | `{colors.surface-raised}` | 3px `{colors.accent}` bar, `aria-selected` / `IsSelected` exposed (SelectionItemPattern) |
| **opening** (first entry) | `{colors.text-muted}` | `{colors.surface-raised}` | progress ring on the glyph; status *"Opening Understand…"*; focus stays on the trigger |
| **error** (body failed to build) | `{colors.text-muted}` | `{colors.surface-sunken}` | `{colors.danger}` badge glyph; tooltip and `ItemStatus`: *"Couldn't open Understand: <reason>. Activate to try again."* |
| disabled | *does not exist* | none | AR3: a destination that cannot be entered is removed |
| **New session** rest / hover / focus / pressed | `{colors.accent-contrast}` | `{colors.accent}` (hover: same, `brightness 1.12`) | never disabled: with no workspace the chooser interposes |

### The dock tab strip: the states the census found (PS-T1–PS-T3)

The runtime census measured every selected-active tab caption at **2.37:1** (`text` on `accent`,
an implicit `TextBlock` style overriding the container's ink) and the selected-*inactive* tab at
**1.45:1** (sunken ink on `{colors.border}` used as a ground). Both are the same defect: a state that
named a ground without naming its ink, or an ink without its ground.

| Rule | Statement |
|---|---|
| **PS-T1** | **Every tab state names both an ink and a ground from the matrix above.** A leaf text element never states its own ink: the container pairs, the leaf inherits (INV-0008's Fix A, now merged). **No local ink is ever set under an accent trigger**: when a trigger paints `{colors.accent}` as the ground, the only ink it may name is `{colors.accent-contrast}`, and no child sets one of its own. |
| **PS-T2** | Exactly **one** selected-active tab exists on screen: the tab of the stack that holds focus. It is the only accent-filled tab, and that is what makes it the focused-pane indicator (Premiere's blue line, kept). |
| **PS-T3** | A selected-inactive tab is the document's own ground (`{colors.surface}`) under the strip's raised ground, **with a 2px `{colors.text-muted}` top edge as its ≥ 3:1 state indicator** (6.48 / 6.39:1 on the strip) — the ground shift alone is 1.08:1 and the ink shift 2.09:1, neither of which identifies the state (1.4.11); it never borrows a line token as a ground. |

| Tab state | Ink | Ground | Extra signal |
|---|---|---|---|
| rest | `{colors.text-muted}` | `{colors.surface-raised}` (the strip) | none |
| hover | `{colors.text}` | `{colors.surface-raised}` | close control appears |
| **selected-active** | `{colors.accent-contrast}` | `{colors.accent}` | 6.6 / 6.2:1; one on screen |
| **selected-inactive** | `{colors.text}` | `{colors.surface}` | 2px `{colors.text-muted}` top edge (the `ui` indicator, 6.48 / 6.39:1); 15.0 / 15.3:1 for the caption |
| focus (keyboard) | as state | as state | 2px `{colors.focus}` outer ring |
| dragging | `{colors.text}` | `{colors.float-chrome}` | `{elevation.raised}`; drop target per the layout tokens |
| disabled | *does not exist* | none | a tab you cannot select is a surface that should not be in the stack |

### The menu bar and palette: derived, named, honest (PS-M1–PS-M4)

| Rule | Statement |
|---|---|
| **PS-M1** | Top-level names are **File · Edit · View · Window · Prompt · Help**. Five are the code's names, kept; the sixth was the code's *Terminal*, renamed **Prompt** because, with `terminal.new` and the harness rows moved to File as entry verbs (US-C11), it holds only *Dispatch prompt…* and *New prompt draft* — a Terminal menu with no terminal verb teaches the operator to distrust the menu. The earlier *Graph · Model · Agents* set is retired: the derivation rule (spec §B3) places every allow-list entry under **View**, so a Model menu would need a second placement rule, and harness sessions are entry verbs under File, so an Agents menu would offer what File already does (`docs/notes/addendum-c-design-menu-names.md`). Which menus each perspective has is spec §B3 (derived from each perspective's rows by `PerspectiveMenu.For`, never stored per perspective). |
| **PS-M3** | Structurally inapplicable → **absent**; transiently unavailable → **disabled with a reason** on hover — and a disabled row never takes the hover ground (its ink fails 4.5:1 on `float-chrome`). New session is never disabled. The File menu's harness rows sit under a group caption *Terminal sessions*, so the two nouns the operator meets there (a *session* document; a Claude Code *terminal session*) are told apart by the group, not by the row title the profiles derive. |
| **PS-M4** | An item shows a keystroke only when one is **bound**, rendered from the binding's display string. An unbound chord (`Ctrl+K, X`) is shown and spoken nowhere until a chord handler exists. The palette row for such a command reads its title alone. |

| Menu item state | Ink | Ground |
|---|---|---|
| menu ground / rest | `{colors.text}` | `{colors.surface-raised}` (1px `{colors.border}` frame, `{elevation.raised}`) |
| pointer hover | `{colors.text}` | `{colors.float-chrome}`, the lifted ground (a 1.14 / 1.10:1 step: a courtesy for the pointer, never an indicator) |
| **keyboard-highlighted / focused row** | `{colors.text}` | `{colors.surface-raised}` + a **2px `{colors.focus}` ring drawn inset on the row** (8.59 / 8.51:1) — the ground step is sub-3:1 in both themes, so the ring is the indicator (SC 1.4.11, 2.4.7); the same rule for the palette's and the mention picker's active row, and the design never relies on a Fluent template adding a focus visual of its own |
| **disabled, with reason** | `{colors.text-disabled}` (4.59 / 5.57:1) | `{colors.surface-raised}`; the reason in `{colors.text-muted}` on hover |
| **checked** (the active perspective) | `{colors.text}` + `{colors.accent}` check glyph | `{colors.surface-raised}` |
| keystroke column | `{colors.text-muted}`, `{typography.mono}`, tabular | as row |

### The switch, and what it says

`Transition:HardCut`: the body is the same rectangle; a slide across three destinations reads as travel
that did not happen. The active bar and glyph change over `{motion.fast}`. **The announcement is a
mechanism, not an ordering:** the shell raises a UIA notification
(`AutomationPeer.RaiseNotificationEvent(ActionCompleted, ImportantAll, "<Perspective> perspective…")`)
**before** it calls `Focus()` on the new body's first focusable (Factory: the active document's editor, else
the Left zone's active tab; Understand: the Center's active
tab), and each body carries the constant name *"<Perspective> perspective body"* so the focus move is a
second carrier. A polite live region beside an immediate focus move is exactly the case where a screen
reader speaks the target first and drops the text; P-9 is the falsifier. A routed kind-open announces
*"Opened Class diagram in Understand"*; its failure announces the failure string and moves nothing.
The window title reads *"<workspace> — <Perspective> — AI-DE"*. The status strip's **message is the live
region** (`role=status` on the text, not on the strip, so the health chip and the Dismiss control never
announce); a long report wraps to two lines and is focusable, never trapped in a tooltip; the count chip
is `{typography.weight-medium}`; Dismiss is keyboard-reachable.

### The two default layouts and their empty states

The layouts are spec §B4 and their copy is spec §C4, rendered verbatim by `perspective-shell.html`;
neither is restated here. The design adds one rule: every empty state is the `state.not-declared`
shape — `{icon.lg}` glyph, one true sentence, one first action — never a heading over a muted
paragraph, and never a second explanatory sentence in front of the first action. Its ink is a
deliberate disposition, not a default: the heading and the first action in `{colors.text}`, the one
sentence in `{colors.text-muted}` (7.16 / 5.90:1 on `surface`) so the action reads first; a label
whose only job is to be read (a line label, a section header) is `{colors.text-muted}` on a ground
where the matrix clears 4.5:1, and `{colors.text}` everywhere else. A disallowed kind
restored from a saved layout is **dropped and reported**, never silently, in the plural forms the spec
fixes; a newer-schema envelope is refused with a report and the file kept; a duplicate one-instance
kind keeps its first copy and reports the second.

### The composer is a conversation (PS-C1–PS-C6)

The front-door section above made the composer *a document, not a text box*. Ruling 57 goes one step
further: **a conversation, not a form.** One editor, structure derived beneath it, the compiled prompt on
demand, settings elsewhere.

| Region (top → bottom) | Height | Ink / ground | Rule |
|---|---|---|---|
| **Session header** | 28px | `{colors.text}` on `{colors.surface-raised}` | Name · task-class chip · **shape control** (Free-form ▾ / template picker, kept from Addendum B `:181`) · the **session-settings affordance** (*Session settings*) · backend health. |
| **Editor** | fills; min 5 lines | `{colors.text}` on `{colors.surface-sunken}` inside the raised island, bounded by 1px `{colors.border-strong}`; placeholder `{colors.text-muted}` | The **largest element in the pane, with the highest-contrast ink** (15.6:1); caret visible; focus on open; placeholder in voice. `@` opens the mention picker at the caret (a listbox of options, a sibling of the editor, never inside it); a mention renders as a `{typography.mono}` chip in the text. Never a system-default white `TextBox`. Spec §C3 says *on `{colors.surface-raised}` (the island)*; the front-door section put the editor on the sunken ground inside the island so the island and the field read as two things — kept, recorded as a deviation for the spec's owner. |
| **Derived structure** | 24px collapsed → 3 × 24px | labels `{colors.text-muted}`, values `{colors.text}`, both on `{colors.surface-raised}` | *Goal · Done when · Not in scope* as editable lines, not boxes; a line the model suggested carries the *suggested* mark, `{colors.inferred}`: the `?` glyph + the word *suggested* (`StructureLine.ModelLineMark` = `? suggested`; UIA ItemStatus *suggested*), which clears to *✓ kept* or *✓ edited* (Ruling 180 (3)). **A prepare that suggested lines opens the fold**, leaves focus in the editor, and announces the count once, as a status: `{n} suggested lines. Review them before you send.` (`1 suggested line. Review it before you send.`; `ComposerSurface.SuggestedLinesAnnouncement`); a suggested line's UIA Name is `? suggested {Goal / Done when / Not in scope}`, and Tab from the editor reaches each one. Closing the fold again is the user's act, never the app's (T30 n5). An *invalid* mark is `{colors.danger}` glyph + one-line reason. Expands beneath the editor over `{motion.base}`; **the editor's top edge never moves.** |
| **Inherited settings line** | 24px | `{colors.text-muted}` on raised; the link `{colors.accent}` | *"fan-out ≤ 3 · budget 40,000 tokens — from session settings"*. The text is the link. **No per-prompt override, and no tier here.** The fan-out value is the session's **ceiling**; the effective cap is the compiled tier's cap within it (0 at T0, 2 at T1, the GO7 cap at T2) **[Inferred: the conductor's reconciliation of CT19 with the operator's correction, not yet the operator's word]**. |
| **Write scope line** | 24px (one per pattern) | `{colors.text-muted}`; the pattern in `{typography.mono}` `{colors.text}` | *"Write scope: src/AiDe.Core/Workbench/** — from your mention"*; none: *"Write scope: none yet — mention the files this run may write as @path"*. |
| **Compiled prompt** | 24px collapsed | summary `{colors.text-muted}`; the tier decoration `{colors.inferred}` glyph + word (derived) or `{colors.text}` (confirmed); body `{typography.mono}` `{colors.text}` on `{colors.surface-sunken}` | An `Expander` named *"Compiled prompt"*; collapsed by default; exactly the outgoing text — after a submit, the text just sent, named as sent (next row); **no diff, no summary**; header says *updated* when stale. **The tier is a decoration the compile step attaches**: the header reads *"Compiled prompt · T1 derived"* (or *"tier not derived yet"* before the draft settles); the operator sees it and confirms it by sending. How the tier is derived, and the compile step itself, are **not designed here**: the operator will specify them separately. |
| **Compiled prompt — after a submit** (Ruling 181) | as above | as above | After a submit the field keeps showing the turn just sent, headed *"Compiled prompt — sent as b{n}"* — the header, the field's UIA name and the disclosure's ItemStatus, one const (`ComposerSurface.SentHeadingFormat`) — until the next keystroke in the editor, which returns it to the live view of the new draft. **Display-only:** the shown text never reaches the gate's view, so a press with no keystroke sends the empty draft and is refused (*"an empty prompt is not a task"*), never b{n} again. A queued turn (Ruling 95) is a submit too, in the row below. A turn held by the restart read-back (Ruling 175) keeps its words in the editor and the field shows their live compile; it reads *sent as* only once admitted. |
| **Compiled prompt — after a queued send** (Ruling 181 (1), Ruling 95; T28 n3) | as above | as above | A send taken as *Wait — send after b1* while b1 runs is a submit: the field shows that turn's compiled text, headed *"Compiled prompt — queued as b{n}"* — the header, the field's UIA name and the disclosure's ItemStatus, one const (`ComposerSurface.QueuedHeadingFormat`) — until the next keystroke in the editor, which returns it to the live view of the new draft. The status line still says *"b2 queued — sends after b1"*. **Display-only:** a press with no keystroke queues nothing and sends nothing (Ruling 95's *"b2 is queued; cancel it or wait."*), and once the queue has drained it is refused as *"an empty prompt is not a task"*, never b{n} again. |
| **Compiled prompt — a restored turn** (Ruling 182 (4); T30 n3) | as above | as above | After a restart, a turn row's *compiled prompt* disclosure shows the bytes that turn sent, rebuilt from its envelope and shown only when their sha256 equals the send's own (`submitted.text_sha256`); otherwise it reads *"Compiled prompt not recorded: this turn's sent bytes could not be rebuilt and verified after the restart."* — never a plausible wrong text. The text is its UIA name. |
| **Send row** | 36px | Send: `{colors.accent-contrast}` on `{colors.accent}` | Send (Ctrl+Enter) · shape badge · a refusal reason beside a disabled Send, in `{colors.inferred}`. |

| Rule | Statement |
|---|---|
| **PS-C1** | **One editor, zero field boxes, zero compiled text at rest.** The composer's visual tree contains no `TextBox` for compiled text and no field widgets until the structure expands, and the expanded structure is lines, not boxes. |
| **PS-C2** | **Send is the confirmation.** A derived line is confirmed by sending or by editing it; there is no separate confirm act, so a prompt at defaults is one action. |
| **PS-C3** | **A refusal marks the gap** inline, with one line of reason, names the fix, and never names a tier — the one content-gap refusal is tier-blind (Ruling 75): *"This prompt is a goal block and needs Not in scope."*; a blank Goal or Done when is never refused (the prompt is a Message, spoken at Send). A missing write scope says what derives one and offers the picker: *"Send needs a write scope. Mention the files or folders this run may write, as @path (for example @src/AiDe.Core/) — the lease is derived from your mentions."* **After any refusal Send is disabled with the reason beside it** until the gap is filled — one refusal grammar, not two. The rule that decides which tier a prompt compiles to is the operator's compile-step specification (not yet written); until it exists the refusal path's slice is gated on it. |
| **PS-C4** | **The page draws from the theme's tokens.** The host pushes, on `host.init`, exactly these eleven CSS custom properties from `Application.Resources` (`ComposerPageTheme.Roles`, merged with INV-0008): `--surface`, `--surface-raised`, `--surface-sunken`, `--text`, `--text-muted`, `--text-disabled`, `--accent`, `--accent-contrast`, `--border`, `--danger`, `--focus`; the stylesheet reads each with the token's declared value as its fallback for the pre-push frame and carries no second palette (TC5). A role the page needs beyond these is one additive row in `Roles`, never a literal — and **three are declared now, as rows of this contract** (the Shell lane's seam to the Conversation lane, ADR-0031's plan §Seams): **`--inferred`** → `{colors.inferred}` (`InferredBrush`) for the derived mark, **`--verified`** → `{colors.verified}` (`VerifiedBrush`) for the edited mark, **`--border-strong`** → `{colors.border-strong}` (`BorderStrongBrush`; App.xaml carries no brush of that key yet — the row lands with its brush) for the editor's boundary. Fourteen roles once the page reads them; the pinned-role test grows by exactly these three. The census (`EveryTextPairingInTheComposerPageClearsItsFloor`, `TheComposerPageDrawsWithTheTokensTheShellPushed`) walks the page's DOM. |
| **PS-C5** | **No provider, no pretence.** With no assist provider the three lines are empty and editable and say *"fill in, or add an assist provider in settings"*; with a provider deriving, the structure shows a one-line skeleton, never a spinner over the editor; a wrong derivation is corrected in place (HAX G9). |
| **PS-C6** | Focus order across the WebView2 boundary, in DOM order: shape control → session settings → **editor** → the structure header (an Expander) → Goal → Done when → Not in scope (each an editable line) → the settings link → the compiled prompt's header → Attach → Mention → **Send**, and back with Shift+Tab. The write-scope line is derived text, not a stop. Escape inside the page never leaves the document (P-13). Each editable line's **accessible name is constant** (*Goal*, *Done when*, *Not in scope*); its state (*derived* / *edited* / *missing*) is `AutomationProperties.ItemStatus` (WPF) / `aria-describedby` → the mark (page); a refusal reason is `HelpText` / `aria-errormessage`; the placeholder *fill in, or add an assist provider in settings* is a watermark, never the value. |
| **PS-C7** | **Tier is compiled, not typed.** No field, chip or setting anywhere lets the operator type a tier. The compiled disclosure carries the derived tier as a decoration with three states: *not derived yet* (before the draft settles, `{colors.text-muted}`), *derived* (`{colors.inferred}` glyph + *T1 derived*), *confirmed* (cleared on send, `{colors.text}`). A T0 derivation in a session whose fan-out ceiling is non-zero says *"T0 derived · no fan-out"* on the line, with the full sentence *"this run uses no fan-out (session ceiling 3)"* in its description. **Exposure:** the expander's accessible name stays *"Compiled prompt"*; the tier state and *updated* are its `AutomationProperties.ItemStatus` (WPF) / `aria-describedby` (page), and the tier is spoken at the confirmation point — the in-flight announcement (*"Sending block b3 as a goal block, tier T1"*; the refusal announcement names no tier — Ruling 75: *"This prompt is a goal block and needs Not in scope"*) — so a screen-reader operator hears the decoration before and at the send, not after it. The tier decoration is **never styled as a control**. |

**Complete states.** Spec §C4 names them and `conversation-composer.html` renders them (its State
control); this section adds only what the spec does not have: the editor's **attaching** (a drop
target over the editor, *"Drop to attach"*) and **attaching-off** (*"Attaching files is off for this
session."*, `{colors.text-muted}` on the island — the census's `#drop-hint` site, now a token pair)
states; the compiled prompt's **tier not derived yet · tier derived · tier confirmed**; a
**template** state (the shape control picked *change-order*, its fields rendered as the same derived
lines: prefilled where the text supplies a value, empty-editable where it does not); and a **session
settings** state (the header's affordance opens the sheet's *Session settings* row in a popover — one
control, two doors). The inherited-settings line has **no warning state**: the T0 reading lives on the
compiled header (PS-C7).

### The New Session sheet carries the session settings (PS-S1–PS-S4)

| Rule | Statement |
|---|---|
| **PS-S1** | The **fan-out ceiling** and the **budget** are session settings with defaults, prefilled from workspace policy, editable in the sheet and later from the session header. **Tier is not a session setting and has no field**: the operator's correction of 2026-09-11 (*"shouldn't tier be decided by the compilation of the prompt?"*) overrides Ruling 56's tier clause; tier is a decoration the compile step attaches (PS-C7). The sheet still creates with one click on the defaults; the only undefaulted field remains the task class (RQ1–RQ6). |
| **PS-S2** | The two settings are one **row of two controls** under the heading *Session settings*, each with its unit and its source (*"workspace default"*), never a field per line. Fan-out is labelled as a ceiling (*"Fan-out ceiling"*, *"most sub-agents any turn may convene"*); budget is numeric with tabular figures and a unit suffix (TQ2). |
| **PS-S3** | Derive, don't store: the effective cap of a run is the compiled tier's cap (0 at T0, 2 at T1, the GO7 cap at T2) **bounded by the session's ceiling** **[Inferred: the conductor's reconciliation, awaiting the operator's compile-step specification]**. The sheet therefore explains the ceiling in those words and carries no tier warning; the *"T0 derived: this run uses no fan-out"* line lives on the compiled disclosure, where the tier is known (PS-C7). |
| **PS-S4** | The sheet's non-client caption opts into the platform's dark mode (TC4); every control in it carries a token pairing (TC1–TC2), and every text or numeric field carries a `{colors.border-strong}` boundary so an editable setting is identifiable at rest (1.4.11). Create failure keeps the sheet's values and states the reason beside Create. There is no note explaining the absent tier field: the fan-out ceiling's own sentence says what decides the tier, and explaining an absence is a placeholder in prose. |

**Erratum after Ruling 72 (2026-09-11, node D2).** The **budget is an optional cap**: its default state
reads *Bounded by your subscription* (a sentence, never a number), with a checkbox *Enforce a cap for
this session* that reveals the numeric field only when the operator opens it; the `invalid` state is a
cap enforced at 0 (*"A cap of 0 tokens can't run anything. Enter at least 1,000, or turn the cap off."*).
PS-S1's *"the only undefaulted field remains the task class"* is superseded: the sheet has **zero required
inputs** and Create is available on open; PS-S2's numeric budget applies only when a cap is enforced;
PS-S3 stands. The session-settings popover and the settings line read the same words (*budget: bounded by
your subscription — from session settings*). If the product cannot read the subscription's own limit,
the state reads *bounded by your subscription — not measured here* (Ruling 72, condition 1), never a
plausible number.

**Erratum after Rulings 104 and 105 (2026-09-14, lane `sessions-accounts`).** The sheet's backend
list is a list of **accounts**, grouped under their provider with the engine as the sub-line, every
catalog provider present — a provider with no account is one row reading *no account — Configure…*,
never hidden. Each row's state is **derived at open** and carried by a word and its reason, never by
colour alone: *ready* · *needs sign-in* · *not configured* `(<the launch refusal's own sentence>)` —
the weaker of (launch path observed and installed?, account health as recorded). A selected ready row
offers *Default for this session* (one radio group); a needs-sign-in claude-code row keeps its
**Sign in** (Ruling 20). **Create is never disabled by readiness**: with nothing ready the footer
reads, in `{colors.inferred}`, *"No backend is ready. The session will open; a run will not start until
one is configured."* — a state, not a refusal. **Configure…** per provider opens one dialog, not a
wizard: the prerequisite rows (tool · version · where, or the cited install instruction with the
observed known-good version), the adapter root (editable; a path inside a git checkout is refused with
the reason beside the field), **Install** (the exact npm line shown before it runs, its log streamed
into a read-only mono block, the exit code and duration on the result line, or *not recorded* when the
bound expires), **Sign in** (engine-native, re-probe on return), the account label, and **Write** —
the sentence *"providers.json written: <path>"* names the file. The composer's decoration line gains
**account** beside class and tier: *This turn · account: max ▾* lists the session's accounts, a
non-ready one **disabled with its state word** (never hidden); a choice is an operator row at Send. The
provenance (*chosen for this turn* / *session default*) is the control's help text and rides the
settings line in words — *· account: max (session default)* — so the decoration line keeps its one
24 px row at rest (the writer-keeps-its-room budget); with no account to pick from, the settings line
alone carries the value and the decoration line shows no picker. The session-settings popover
gains *Default account* (a picker over the session's accounts; *no default account — choose one* when
none) and applies to new turns only. Copy added: see the list at the end of this section.

### Motion inventory (DX19)

| Moment | Duration | Why |
|---|---|---|
| Perspective body swap | **0ms** + announcement | `Transition:HardCut`; the region is the same rectangle. |
| Rail active bar + glyph | `{motion.fast}` | Confirms the switch without delaying it. |
| Derived structure expand / collapse | `{motion.base}` | Continuity: the lines grow from beneath the editor; the editor never moves. |
| Derived-mark clear on edit/send | `{motion.fast}` colour/weight only | Feedback that the operator's word replaced the system's. |
| Compiled prompt disclose | `{motion.fast}` | Same as every expander in the shell. |
| Menu open, tooltip appear | `{motion.fast}` opacity | Fluent's own timing. |
| Everything else (tab switch, layout, drop-with-report chip) | **0ms** | Layout is structure, not narrative. |

Under reduced motion every row is 0ms and every announcement still fires.

### Copy added by this section

- `Factory — Ctrl+1` · `Review — Ctrl+2` · `Understand — Ctrl+3` *(tooltips; the keystroke from the binding)*
- `Factory perspective` · `Review perspective` · `Understand perspective` *(accessible names)*
- `Understand perspective — 4 panes` · `Opened Class diagram in Understand` · `Factory perspective — session payments extraction opened` *(announcements)*
- `Opening Understand…` · `Opening Understand… (still building).`
- `Couldn't open Understand — the graph service did not answer in 10 s. Activate to try again.`
- `Couldn't open Class diagram — Understand failed to open: the graph service did not answer in 10 s.`
- `No session open.` · `Or open a recent one from File → Recent sessions.`
- `No view open.` · `Or open Domain, Contexts or Joins from the View menu.`
- `Select an evidence row to see its provenance.` · `Nothing indexed yet. Run Index from the File menu.` · `This row's provenance couldn't be read.`
- `3 panes from your saved layout aren't available in Factory — Domain (class diagram), Graph, Contexts. Understand opens with Graph, Domain, Contexts and Joins; open anything else from its View menu.`
- `1 pane from your saved layout isn't available in Factory — Graph. Understand opens with Graph, Domain, Contexts and Joins; open anything else from its View menu.`
- `Your saved layout had no panes Factory can show, so Factory opened with its default layout.`
- `What should this session do? Mention the files it may write as @path.` *(editor placeholder)*
- `Goal · Done when · Not in scope — will appear as you write`
- `fill in, or add an assist provider in settings`
- `fan-out ≤ 3 · budget 40,000 tokens — from session settings`
- `Compiled prompt · ~ T1 derived` · `Compiled prompt · tier not derived yet` · `Compiled prompt — updated · T1 confirmed` · `~ T0 derived · no fan-out` *(description: this run uses no fan-out — session ceiling 3)*
- `Write scope: src/AiDe.Core/Workbench/** — from your mention`
- `Write scope: none yet — mention the files this run may write as @path`
- `Send needs a write scope. Mention the files or folders this run may write, as @path (for example @src/AiDe.Core/) — the lease is derived from your mentions.`
- `This prompt is a goal block and needs Not in scope.` *(the one content-gap refusal, tier-blind — Ruling 75; a blank Goal or Done when makes a Message, never a refusal, and is spoken at Send)*
- `Compiled prompt` · `Compiled prompt — updated` · `Drop to attach` · `Attaching files is off for this session.`
- `Accounts` · `no account — Configure…` · `ready` / `needs sign-in` / `not configured` · `as you recorded it, not probed` · `Default for this session` · `No backend is ready. The session will open; a run will not start until one is configured.`
- `Configure…` · `Configure <provider>` · `Prerequisites` · `<tool>: <version> at <path>` / `<tool>: not on PATH. Install: <instruction> — known-good <version> (<citation>)` / `<tool>: on PATH at <path>; --version did not answer (not recorded)` · `Adapter root` · `<path> is inside the git checkout at <path>; an adapter install belongs under ~/.aide/adapters, never in a repository` · `Install` · `npm exited <n> in <s> s; installed: <entry>` / `not installed: <entry> is not on disk` / `exit code not recorded (bound <n> s exceeded after <s> s)` · `Sign in` · `Account label` · `Write providers.json` · `providers.json written: <path>` · `Configure a backend from New Session.` *(the binder's refusal names the action)*
- `account` · `This turn · account: <label>` · `chosen for this turn` / `session default` · `· account: <label> (<provenance>)` *(the settings line)* · `<label> — <state word>` *(a disabled picker row)* · `Default account` · `no default account — choose one`
- `Editor starting…` · `Editor couldn't start — WebView2 runtime not found.` + `Retry`
- `Couldn't send — the conductor closed the connection. Your draft is kept.` + `Try again`
- `Sending block b3 as a goal block, tier T1.` *(announcement)*
- `Session settings` · `workspace default` · `Fan-out ceiling` · `Most sub-agents any turn may convene. The compiled tier decides how many it uses, up to this.` · `Budget` · `tokens per session` · `Choose a workspace first` · `Pick a workspace; the New Session sheet follows.`
- `Couldn't create the session — the workspace daemon is not running. Your answers are kept.`
- Budget is always written `40,000 tokens` — thousands separator, unit, one precision everywhere (TQ2).

### AI-UX (U13–U15; the composer only)

**Shape of AI:** the derived structure is a **Governor** (the plan the operator reviews before the action);
the *derived* mark and the **tier decoration on the compiled prompt** are **Trust builders → Disclosure** (what the system produced versus what the operator wrote, and what the compile step attached); the placeholder and the collapsed structure line are **Wayfinders**. **HAX:** G1/G2 (the marks say
what was derived and that it may be wrong), **G9** efficient correction (edit in place, never a modal),
**G11** (with D-5: each derived line names the sentence it came from, on hover/focus). A wrong derivation
is a first-class state; the send is always the operator's explicit act; the compiled disclosure is the
trust builder: no hidden prompt assembly.

### Performance budget (U17)

Retained perspective switch p95 ≤ 150ms (P-8), first entry recorded and reported; no graph query
re-issued, no process restarted, no document re-created on a switch; the derived structure's derivation
runs off the UI thread and never blocks typing; the drop-with-report path delays first paint by no more
than its string formatting; no layout shift when the structure expands (the editor is above it, the
send row is pinned).

### Recorded deviations (CD16)

| Deviation | Reason |
|---|---|
| `{colors.focus}` on `{colors.accent}` is 1.5:1 (dark) / 1.37:1 (light) | The ring is drawn **outside** the accent-filled item, against the rail's sunken ground (9.9 / 7.1:1). A ring inset on the accent item would fail 1.4.11; the outer ring is the rule, not an exception. |
| `{colors.text-disabled}` on `{colors.float-chrome}` (dark) is 4.01:1 | A disabled menu row never takes the lifted hover ground; it stays on `surface-raised` (4.59:1) and shows its reason. |
| `{colors.light-border}` on `{colors.light-surface}` is 1.45:1 | The same decorative deviation as the dark border: spacing carries the grouping; the border is never the only signal. Controls do not rely on it: they carry `{colors.border-strong}`. |
| *Nested cards* and *cramped padding* on the 28px strips | The front-door section's two recorded deviations, unchanged. |
| A hovered accent fill is `brightness(1.12)`, not a token | The value is derived from `{colors.accent}` and clears 8.24 / 5.22:1 with `accent-contrast`; the WPF slice uses the Fluent accent-light brush. Recorded so the non-token ground is a decision. |
| The composer's editor is a WebView2 page and the census cannot walk it yet | Reported as *not measured*, never as a pass (§C7). The mockup's live audit measures the design's pairs; the page's real pairs are measured when the census walks the DOM. |
| `IconFactory` and `IconUnderstand` are resources of `MainWindow.xaml`, not of `App.xaml`'s registry (PS-R4) | The Shell lane's SH-2 slice does not own `App.xaml`; the two geometries are keyed resources resolved by the rail exactly as registry entries are, and move to the registry by a two-line seam request. Recorded so the split registry is a decision, not drift. |
| The drop-with-report sentence's second half reads *"<Perspective> admits them; open them from its View menu."* rather than spec §C4's *"Understand opens with Graph, Domain, Contexts and Joins; open anything else from its View menu."* | The spec's sentence names §B4's Understand default, which lands with SH-3 (`WorkbenchLayout.Default(perspective)`); until it does, naming the admitting perspective is the true sentence. The first half (count, captions, kinds, plural forms) is the spec's verbatim. |
| The rail's **opening** state (progress ring on the glyph, *"Opening Understand…"*, focus held on the trigger) is not built | Both hosts are composed at construction and every body is retained, so a switch is synchronous and the state has no interval to show; focus stays on the trigger until the body's first layout pass by construction (`PerspectiveShell.EntryFocus` runs on `Loaded`). The row stays in the table for the day a body builds asynchronously; the spec's owner strikes or keeps it (US-C1's rationale for manual activation is unaffected). |
| The switch is two log lines (`shell.mode`, then `shell.mode.shown`), not US-C12's one | The switch line is written synchronously — INV-0009's readers and the headless presenter tests depend on it — and the stop edge (the body's first `Loaded`) is asynchronous and absent in a headless run. Two lines joined by `mode` and `trigger` keep the duration measured, never modelled, and never make the synchronous line wait. |

> **Superseded in naming (WL-S, ADR-0045 §1).** The errata below are a dated record and keep the rows of their day: Coding is now Factory, Architecture is Understand, Explore was retired, and Coordination was folded into Factory. See `docs/design/workbench-loops-wl-s.md`.

### Errata after Rulings 83–84 (2026-09-13, node D3): a fourth perspective, and Coding's default re-cut

*Node D3 (`docs/reviews/ui-operator-findings-2026-09-13.md`); the rows above are read as amended here; the mockup is `docs/mockups/perspective-shell.html`; no colour role is added.*

| Row above | Was | Now (the ruling, and D3's rendering of it) |
|---|---|---|
| Direction brief — *"three jobs"*, *"each perspective a spoke"* | Coding · Explore · Architecture; J1–J3 | **Four spokes.** Coordination is the bench for **J4: observe the fleet** — the Loomkeeper watcher's Terminal sessions, Message board, Leaderboard, Ledger and Daydreams, **read in parallel; no composer on that bench** (a dispute takes a reason; a session's turns are typed in Coding). `Arch:HubAndSpoke` is unchanged; the hub has one more spoke (Ruling 84). |
| The rail — composition row | New session; Coding · Explore · Architecture; Tests reserved | New session; Coding · Explore · Architecture · **Coordination** (`("coordination", "Coordination", 4, DockHost, "perspective.coordination")`, **Ctrl+4**, host C). Tests stays reserved and absent (AR3). The glyph is a new registry entry, **`IconCoordination`**: a ring with three nodes on it (a round table) on the `{icon.md}` grid at `{icon.stroke}` — round where Architecture's blocks are square and Explore's folder is a tab; the fleet as sessions in one circle. Tooltip *"Coordination — Ctrl+4"* rendered from the bound gesture (PS-R4); accessible name *"Coordination perspective"*. |
| PS-M1 — which menus each perspective has | Coding: all six · Explore: File · View · Help · Architecture: all but Prompt | **Coordination: File · Edit · View · Window · Help** (a host; Prompt is Coding's, spec §B3 rule 3). View → Perspective gains *Coordination Ctrl+4*. View's derived group **Coordination surfaces** reads *Show Terminal sessions · Show Message board · Show Leaderboard · Show Ledger · Show Daydreams*, then *Raise dispute on the latest scored episode* (a ledger verb follows the ledger). **Coding's View group loses those six rows** and keeps *New Search · New Code viewer · Show Diagnostics*. |
| The two default layouts and their empty states — Coding | Left = Terminal sessions · Center = empty · Bottom = one terminal · Right = empty (Ruling 60) | **Coding, re-cut (Rulings 83 and 88):** Left = **session documents** — the `session-document` zone rule is **Left** (the kind row's `Zone` column); a new session opens there **docked, `Maximized == null`**; the zone is empty until one opens and renders as its collapsed rail; `NewSessionPlacement` retired (SH-4.2) · Center = the empty state · Bottom = **one terminal, collapsed** — the operator's *Bottom (1)*; the terminal is one gesture away and is not started until the rail is expanded (`CollapsedBottomTests`) · Right = empty. **Coding's Left extent is 1.3 of the Center** (`WorkbenchLayout.CodingLeftExtent` = 1.3 ⁄ 2.3), **measured on the composed tree** (`CodingsLeftExtentTests`, SH-4.2): at 1440 × 900 the body is 1369 px, the Left pane 771, the document 751, the words' column 693 — the 96ch measure (672.6 px at 13 px) plus its margin fits, and the words wrap at the measure; at the largest window the measuring display gives — 1728 × 1117 DIPs, a 2560 × 1600 panel at 150 % scaling (the same panel class as the operator's; whether theirs runs at 150 % is an attended question) — the Left pane is 931 and the column 853; a 2560-DIP window (a 2560 × 1600 panel at 100 %) is not reachable here and is an attended row. `Ctrl+K, Z` (`workbench.maximizePane`) remains the on-demand whole tree. |
| The two default layouts — a third host | *(none)* | **Coordination (host C; Ruling 84's default, Inferred; D3 keeps the Owner's arrangement):** Left = Terminal sessions (the master list; the switch lands here) · Center = **Ledger · Leaderboard · Message board** as three tabs, Ledger first (its rows are the widest) · Right = empty · Bottom = collapsed · Daydreams from the View menu. The operator's screenshots 4 and 5 show the four read as one Center tab strip inside Coding — the same reading shape, now on its own bench. Slot file `<layout>.coordination.zones.json` (ADR-0032 rule 1). |
| The empty states — the Center's copy in Coding | *"No session open."* + **New session** | Two true sentences, by state (Ruling 83 condition 2): **no session in the layout** — *"No session open."* + **New session** (Ctrl+N) + *"Or open a recent one from File → Recent sessions."* · **a session open at Left** — *"The session is docked at the left."* + *"Code viewers, prompt drafts and search open here, from the View menu."* (true by the allow-list: `codeviewer`, `prompt`, `search` are Coding's Center kinds) — **no first action**: the first action is the editor at Left, where focus lands (the thread's own empty-state exception); a *Maximize* here would hide the zone that offers it and re-install the maximized state whose reconcile blindness is the open defect. The session pane's tab strip keeps its maximize / restore control (D2's design, Ctrl+K, Z). The Center never says *No session open* while one is open at Left. |
| The empty states — Coordination | *(none)* | `state.not-declared` shape, one per kind: Ledger *"No episodes scored yet."* / *"The ledger fills as observed sessions close episodes."* · Leaderboard *"No scores yet."* / *"Scores appear once an episode is scored."* · Message board *"No board posts yet."* (the product's string, kept) · Terminal sessions: the product's own (spec §A7) · Daydreams *"No daydreams yet."* / *"Patterns appear once the watcher has seen enough episodes."* No first action: these fill from observation, never from a click. |
| The switch, and what it says — the landing | Coding: the active document's editor, else the Left zone's active tab | Coding: the active session document's editor (**now in the Left zone**), else the Center empty state's first action · **Coordination: the Left zone's active tab (Terminal sessions)** — a reading host lands on its master list, as Architecture lands on Graph. Announcement *"Coordination perspective — 4 panes"*; title *"<workspace> — Coordination — AI-DE"*. |
| Copy — the drop-with-report | *"3 panes from your saved layout aren't available in Coding — Domain (class diagram), Graph, Contexts. …"* | Adds the form the Loomkeeper kinds take when a pre-C Coding envelope carries them (ADR-0032 rule 2; Ruling 84 — reported, **naming Coordination**, in spec §C4's form, with the saved caption and the kind title where they differ — `LayoutPersistence.Caption`): the operator's own 2026-09-13 layout reports *"4 panes from your saved layout aren't available in Coding — Ledger, Leaderboard, Sessions (terminal sessions), Board (message board). They live in Coordination (Ctrl+4); open them from its View menu."* (the kind title lower-cased in the parenthesis, as `LayoutPersistence.Caption` prints it — the review's P6 oracle, the form that shipped; *"opens with them"* asserted the contents of Coordination's default, which is Inferred and false for Daydreams, where *"live in"* is true by the allow-list for every admitted kind — DC-196, reconciled by SH-4.2); the pre-C default reports the same four by their registry captions. Singular: *"1 pane from your saved layout isn't available in Coding — Daydreams. It lives in Coordination (Ctrl+4); open it from its View menu."* **A session document saved in the Center is restored where it was saved** — the Left zone rule governs *opening*, never a restore *(Inferred; Ruling 83: "reopen is unchanged")*. This report class dwells until superseded, not for Ruling 86's 10 s — at first launch the operator is looking at the session, not the strip *(a finding for X-3)*. |
| Copy added by this section | — | `Coordination — Ctrl+4` · `Coordination perspective` · `Coordination perspective — 4 panes` · `Coordination surfaces` · `Nothing open here.` / `The session at the left could not be restored. Reopen it from File → Recent sessions, or close its tab.` *(the Center while the session fails to restore — names the way out the island offers; SH-4.2's UX review struck "its recovery is on the left", a recovery the island did not offer)* · `“<session>” could not be restored — its files are missing or unreadable. Reopen it from File → Recent sessions, or close this tab.` *(the island at Left for that session; never "No session is open" one pane over)* · `The session is docked at the left.` / `The sessions are docked at the left.` / `… at the left and the bottom.` *(the zone named from where the sessions are)* · `The session is docked at the left, collapsed — expand the rail to reach it.` *(the Left rail holding it)* · `Code viewers, prompt drafts and search open here, from the View menu.` · `Nothing open here.` / `Open a view from the View menu.` *(an empty Center in Architecture or Coordination)* · `New session` + the `Ctrl+N` chip *(the catalog's gesture, visible; the accessible name is the caption alone, the gesture its accelerator)* · `Console — open as a document in the Center` / `Opens the Console as a document in the Center; press again, or close its tab, to close it.` *(the session header's Console toggle, once hosted — its state is the document's open state)* · `Console open, <status>.` / `Console shown, <status>.` / `Console closed.` · `Session console` *(the View menu's row)* · `Maximize the session (Ctrl+K, Z)` *(the session pane's tab-strip control)* · `No episodes scored yet.` · `The ledger fills as observed sessions close episodes.` · `No scores yet.` · `Scores appear once an episode is scored.` · `No daydreams yet.` · `Patterns appear once the watcher has seen enough episodes.` |
| Recorded deviations | — | Coordination's default arrangement and Coding's Left extent are **Inferred** until the operator runs the next build (the attended rows in the review's §9). The reconcile's blindness under a maximized stack (`RefusedReconcileAnnouncement`) is a Shell-lane defect class the re-cut removes the trigger of, not the cause (Ruling 83's filing note). |

## The session is a conversation — n turns, one editor (SC1–SC10)

*Added by `/ui-design` (elevate) at node D2 of `plan-addendum-c-modes` over the section above, whose
language the operator ratified on 2026-09-11 (*"looks great"*, Ruling 72). The review and its ranked
plan are [`docs/reviews/ui-session-conversation.md`](docs/reviews/ui-session-conversation.md); the
mockup is [`docs/mockups/session-conversation.html`](docs/mockups/session-conversation.html). This
section adds **no colour role**; it adds the turn's rhythm, the decoration line's grammar, the
thread's keyboard model and the rendering of Addendum D's Prepare, all on the roles the matrix already
measures in both themes. Rules, triggers, references and motion rows the section above already
states are not repeated here.*

### Direction brief (DX5): what changes when the composer becomes a session

**Who, and in what state.** The same operator as above, now over a session of *n* turns: a question,
an extraction, a defect, a UI change, a proof pack, in one afternoon (the operator's own words:
*"reflect on the diversity of things in this session"*). They arrive mid-thread, with a reply
streaming, and want to read what happened and say what is next without leaving the keyboard.

**The job.** Hold a **governed conversation**: *n* prompts, each compiled and decorated (class · tier
· lease · shape · template, each with its provenance), each answered by a lane whose reply sits under
the prompt that caused it, with the session taking the whole tree (Ruling 47) in the Coding
perspective and no graph beside it (Rulings 52, 61). The operator's verdicts are the evidence:
*"a session is a conversation"*, *"launching a session should use the whole real estate"*, *"it does
not feel like a chat conversation"*.

**Archetype.** The session document takes its own signature, paired with the shell's:

```
SessionConversation {
  Type:Conversational; Arch:Streaming; Layout:StreamingThread; Density:Compact;
  Nav:Sidebar; Viewport:DesktopBound; Input:KeyboardFirst+PrecisionPointer;
  Color:DarkAdaptive; Type:Utilitarian; Depth:SoftShadow; Sync:LocalFirst; Persistence:LocalDevice;
  Feedback:Generative+Confirmed; Motion:Micro; Pacing:Freeform; Transition:HardCut;
  A11y:WCAG_2.2_AA+ReducedMotion; x-platform:windows; x-framework:wpf;
}
```

Nearest row **D1 · Generative Stream Thread**. **Three facets change against the section above's
signature, each with its reason (G9):** `Layout:StreamingThread` is **adopted** (the thread is the
session document and the editor its last region; the section above and spec §C1 declined it, and
the Console *beside* the composer was that design's own flagged residual — the operator's verdict
settles it); `Feedback:+Confirmed`, never D1's `Optimistic` (a turn joins the thread when the
conductor accepts it, not when Send is pressed); `Pacing:Freeform` (the operator types the next turn
while a reply streams; sending waits). Every other facet is the section above's, for the same
reasons. One descriptor deviation from D1's row: the thread **follows only while pinned at its
end**; a reader mid-thread is never scrolled. **Verified against the shape of the task:** reading
the thread is parallel (a scan of outcomes and decorations), entering is serial (one editor).

**Three adjectives, and their opposites.** **Threaded, not paned** (turns in time order in one
column, the editor beneath; not a composer pane beside a console pane). **Governed, not bubbled**
(every turn carries its envelope in one line with provenance on demand and the lane's evidence
beneath; no bubbles, avatars or centred column). **Continuous, not chunky** (a turn is grouped by
spacing and a hairline; the editor's top edge never moves; the thread scrolls, the editor does not).

**References added to the section above's.** **A REPL transcript** (the shell's own terminal pane
renders one): prompt line and output block in one column, in time order, told apart by a gutter
marker rather than a box **[Verified: `perspective-shell.html` `.term`]**. **The WAI-ARIA APG Feed
pattern**: `feed` / `article` with `aria-posinset` / `aria-setsize`, `aria-busy` while turns arrive,
PageDown / PageUp between articles, Ctrl+End to the first focusable after the feed
(w3.org/WAI/ARIA/apg/patterns/feed, fetched 2026-09-11 **[Verified]**).

**Anti-goals added.** Not a diff view. Not a per-prompt tier, cap or budget *field* (the class and
the tier are choices over derived values, with provenance). Not a graph or a terminal beside the
session. Not an auto-scroll that steals the reading position. Not a silent class (the default is an
explicit value, *free-form*). Not a typing indicator, a regenerate button or a per-message copy
control.

**Constraints added.** The session document is the **maximized Center stack** (Ruling 47;
`StackState.Maximized`, siblings minimized and remembered; the way back is the strip's restore
control, `Ctrl+K, Z` **[Inferred: `workbench.maximizePane` toggles]**); the thread is WPF (an
`ItemsControl` of turns exposed as a list), the editor the WebView2 page; the contract below is
measured at the shell's startup size, 1440 × 900.

### Personality in three moves (DX6)

- **Type.** `{typography.ui}` for the operator's words and the lane's reply (13px, the evidence);
  12px for everything derived about them (the decoration line, the outcome line, event lines); 11px
  only for a keystroke. `{typography.mono}` for what is compared character by character: the turn
  ordinal `b2`, a lease, a lane name, a sha, a timestamp, the compiled prompt.
- **Colour.** The accent is spent on the lane name, the provenance and compiled-prompt links, the
  opened turn's heading in the Console split, and Send; the outcome word carries `{colors.verified}`
  (completed, answered), `{colors.danger}` (lane exited), `{colors.inferred}` (waiting), `{colors.text}`
  (running), `{colors.text-muted}` (stopped), always beside a glyph and a word. The current turn is
  distinguished by position (last) and by the editor's boundary, never by a coloured band.
- **Space.** The turn rhythm: **4 within a line · 4 between the words and their decoration line · 8
  between the prompt side and the reply side · 20 between turns (12 above, 8 below, one hairline)**,
  so within-turn is visibly tighter than between-turn. A 40px gutter carries the ordinal; every
  turn's text, reply and outcome share **one left edge**. Prose (the words, the reply) wraps at a
  96ch measure; evidence lines run the width.
- **The minimum window holds the measure (Ruling 170).** `MainWindow` `MinWidth` is **840**, derived, never
  chosen: 71 px activity bar and window frame + 43 px pane chrome + 672.6 px measure (96ch at 13 px) + 40 px
  gutter + 12 px body padding = 838.6 px, rounded up. At 820 the turn's row was 706 px against the 724.6 it needs.
  `TheThreadMeasureMovesWithTheNotebookTests.TheWindowsMinWidth_IsDerivedFromTheChromeAndTheMeasure_AndHoldsTheThreadThere`
  measures the chrome at the startup size, reads `MinWidth` from the window, and re-measures the row there.
  `MinHeight` stays 520.

### Trigger map (delta from the section above)

| Trigger | Fires? | Consequence here |
|---|---|---|
| UI-T1 expert/quantitative | **Narrowly** | Every number the thread shows is unit-bearing at one precision, tabular: `12,400 tokens`, `4 min 12 s`, `41 s elapsed`, `142 events`, `fan-out cap 2 (ceiling 3)`, `38,900 of 40,000` (TQ2/TQ7). |
| UI-T3 fronts a model | **Yes** | The compile step (Addendum D) fronts the session's bound model and the lane's reply is a model's. First-class wrong-answer states: the nine compile-line strings (SC5), *suspect* on every proposed value, the refused send, the lane error, the refusal before start (U15a: the budget is the subscription's limit by default, Ruling 72, so the metered state is the window, named with its reset time). |

### "Chat-like", measured (the thread contract)

The operator's word is a feeling; the diagnosis is a set of numbers the mockup reads from its
rendered layout on every change (its verdict strip) and the slice must meet at the startup size with
the session maximized (P-12's successor). A row that reads back its own CSS constant is not a
measurement, so the rows below read rendered geometry, and one of them re-renders the thread at
three counts inside one audit pass.

| Property | Value | Why |
|---|---|---|
| Chrome above the thread | **28px**, one row, and its content fits it (24px controls, no overflow) | Name · template · session settings · Console · the turn count (the jump list) · the budget state (*12,400 tokens this session · bounded by your subscription* / *38,900 of 40,000 · cap enforced* — per-session spend, derived, never stored; Ruling 78) · health. **No class chip**: the class is per turn (Ruling 70). |
| The editor's top edge | **equal at 1, 5 and 40 turns**, read in one pass; the thread scrolls at 40 | Rhythm: the thread grows upward and scrolls; the composer is pinned. |
| Left edges | **1** for every turn's words, reply and outcome | Alignment: one gutter, no alternation, no bubbles. |
| Turns at least half visible | **A per-viewport measured threshold (Ruling 88 condition 3; SH-4.2's L6, `CodingsLeftExtentTests`):** the session docked at Left, the Bottom collapsed, the editor at its 280 px rest. **At 1440 × 900: ≥ 1** — measured 1 of 2 realized with the review's fixture (b4 carries 77 tool calls: 2018 px, 0 shown; b5 345 px, 237 shown in a 237 px thread viewport) and 1 of 3 with five plain-prose turns (205 px each; b5 fully shown). **At 2560 × 1600: ≥ 1 measured, ≥ 2 Inferred** — the measuring display (a 2560 × 1600 panel at 150 % scaling, 1707 × 1067 DIPs) gives at most a 1728 × 1117 window, where the thread viewport is 421 px and the counts are 1 of 3 (the fixture) and 2 of 4 (prose); these ARE the operator's-panel numbers at 150 %, and a 2560-DIP window (100 % scaling) is an attended row. The ≥ 2 / ≥ 1 sub-cases (structure expanded, a refusal, a last turn that failed, waits or runs; the Console open — now a Center document, Ruling 89 — or *what was read* open) hold at ≥ 1. The row prints the viewport, the threshold and every realized turn's height and shown pixels. | Density: the tree shows a conversation, not one exchange — and a number that was measured, never the mockup's. |
| Boxes around turns | **0** (no border, ground or shadow) | A turn is grouped by spacing and a hairline (DX13). |
| Bordered text fields other than the editor | **0** | The section above, kept. |
| Per-prompt tier / cap / budget fields | **0** | Rulings 56, 63, 64, 72: choices over derived values, with provenance; never a box. |
| Rows beneath the editor | **4 at rest** (structure collapsed · this turn · settings · compiled prompt), **+1** with a compile line (an envelope exists), **+3** with the structure expanded; each 24px | The section above's 4, with the write-scope line folded into the decoration line's lease segment and Addendum D's compile line added only when it has something to say. |
| Controls visible per turn at rest | completed **≤ 3** (provenance · compiled prompt · events); failed, stopped, waiting or running **≤ 6** (the same, plus up to three recovery actions) | Evidence on demand; the thread stays scannable at 40; a failed *past* turn folds like a completed one (no actions). |
| Dangling `aria-describedby` / `aria-errormessage` / `aria-labelledby` / `aria-controls` references | **0**, walked over the rendered DOM in every state | A state a screen reader cannot reach is not a state. |
| Type sizes in the thread and composer | **3** (13 · 12 · 11) | Hierarchy by scale; the empty state's 15px heading is the `state.not-declared` shape. |
| Editor height | **≥ 130px**, ≤ 280px then scrolls (a regression guard on the CSS floor) | The message stays the focal point without pushing the send row off the tree. |

### The turn (SC1–SC10)

**One store per turn: the envelope** (Addendum D §A12, the fold of its decoration rows). The
decoration line, the provenance disclosure and the compiled prompt are three **renders** of it:
the line shows the current values; the provenance disclosure shows each row with its `source`
(*session-default · operator · rule · derived · mechanical · projection · called · submitted*) and
its reason; the compiled prompt shows the **sent bytes only** — no comments, no diff. Nothing is
authored twice.

| Region (top → bottom) | Height | Ink / ground | Rule |
|---|---|---|---|
| **Gutter** | 40px column | `{typography.mono}` `{colors.text-muted}` on `{colors.surface-raised}` | The ordinal `b<n>`. Never an avatar. |
| **The words** | as written; 13px, 1.5 | `{colors.text}` on raised | The operator's source text verbatim, mentions as `{typography.mono}` chips; wraps at 96ch. |
| **Decoration line** | 24px (wraps at 1024) | labels `{colors.text-muted}`, values `{colors.text}` | `class <value>` · `tier <value>` · `lease <pattern> [+n more]` · `<shape>` [· `template <id> v<n>`] · **provenance** · **compiled prompt** · `<hh:mm>` right-aligned. On a **past** turn every segment is compact text; provenance is one disclosure away. On the **current** turn the class and the tier are menu controls with their provenance inline (the operator confirms it at the send), every lease pattern is rendered in full, and the compile line sits above. |
| **Provenance** (on demand) | one row per decoration | `{colors.text-muted}` keys, `{colors.text}` values | `name · value · source · reason`, from the envelope; ends with *Use as the next draft*. |
| **Compiled prompt** (on demand) | ≤ 200px, scrolls | `{typography.mono}` `{colors.text}` on `{colors.surface-sunken}` | Exactly the sent bytes. |
| **Reply side: outcome line** | 24px | the word beside a glyph, coloured as above; the lane `{colors.accent}` mono; counts `{colors.text}` mono tabular | *answered* · *completed* · *running* · *lane exited 1* · *stopped by you* · *waiting for you*, then lane · counts with units · duration · **N events** (a disclosure whose tail is *the other N, in the Console*, which opens the split at that turn). |
| **Reply side: the reply** | as written; 13px | `{colors.text}` | The conductor's report or the lane's summary, plain text (no link activation from model-authored content). |
| **Reply side: events** | 20px lines | ts `{colors.text-muted}` · lane `{colors.accent}` · message `{colors.text}` (`{colors.danger}` for stderr) | Folded on a completed turn; the **running** turn shows its last four lines live with **Stop this turn**; a **failed**, **stopped** or **waiting** last turn shows its last four lines, a boxed reason (`{colors.danger}` / `{colors.border-strong}` / `{colors.inferred}` 1px) and its actions inline; a failed **past** turn folds like a completed one. |

| Rule | Statement |
|---|---|
| **SC1** | **One thread, one editor, one left edge.** The session document is a feed of turns with the composer as its last region; no pane sits beside it at rest. The Console split (Ruling 21) is **on demand** from the header, a view of the same stream unfolded in time with a heading per turn, following the running turn or opened at the turn the operator asked for: derived, never a second store. |
| **SC2** | **One decoration grammar for every turn.** `class · tier · lease · shape [· template]`, each decoration a row of the envelope with its source. A past turn renders the values and keeps the provenance one disclosure away; the current turn renders the same values with the class and tier as controls and their provenance inline, because the send confirms them. The write-scope line of the section above **is the lease segment**: every pattern in full on the current turn (*none yet — mention the files this run may write as @path* when absent), `+n more` with the full list in the description on a past turn. |
| **SC3** | **Task class is per prompt, defaulted, never absent.** A menu control on the decoration line; the session's default is **`free-form`** on open (Ruling 72: an explicit value, *"no class ranks this turn"*), changeable in session settings; choosing a class marks the decoration *chosen for this prompt*; *"Use the chosen class as the session default"* is a separate row in the same menu (Ruling 70, condition 3). There is **no refusal for a missing class**. The header carries no class chip. |
| **SC4** | **Tier is a choice over a projection, on the decoration line, beside its provenance.** The rationale sentence (*the model filled Goal and Done when; one lease*) is rendered **once**: on the compile line when one exists (Addendum D's own string), where the tier control's description reads it; on the control's provenance otherwise. Renderings: *T0 · no goal block yet* (`{colors.text-muted}`), *~ T1 · derived: the model filled Goal and Done when; one lease* (`{colors.inferred}`), *T1 · confirmed* (on send), *T2 · operator (rule said T1)*, *~ T1 · derived by a suspect compile* (`{colors.danger}`), and *choose* (`{colors.danger}`, `aria-invalid`) when `tier_prompt: forced` could not decide, with Send refused *Choose a tier for this prompt.* The menu offers T0 / T1 / T2 with each cap and *Restore the rule's value* one row away; the settings line derives the effective cap live (*fan-out cap 2 (ceiling 3)*; *T0 — the ceiling of 3 does not apply to this turn*). *Stale* has **one carrier, the compile line**; the tier shows the rule's live value. |
| **SC5** | **The compile line exists only when an envelope does.** Under `mechanical-only` with no template it is absent (four rows at rest) — Addendum D's *mode: mechanical-only* string is therefore not rendered (recorded below). It carries one of: *Structure supplied by template* · *Structure supplied by you · no request made* · *Preparing on <model> (up to 60 s) · Cancel* · *Compiled on <model> · <profile> · read <k> turns · <rationale> · <n> request · <tokens> · what was read* · *… reused, no new request* · *Cancelled — draft edited. The envelope was abandoned; nothing was applied. · Prepare again* (a tenth string Addendum D's nine lack; recorded below) · *Compiled mechanically — <reason>. <fix>, or send as is. · Prepare again* (reasons: *needs-login* · *not a subscription* · *the 60 s compile bound passed with no answer* · *the model's output failed the schema; nothing was applied*) · *Suspect — the model made <n> tool call(s); read the lines before you send · Prepare again* · *No goal block proposed; sends as a message* · *Your draft / Session settings changed since it was prepared — press again to prepare it*. **What was read** lists turns as ids and outcomes, the constitution by manifest with its token count, the profile and its sha, the source's sha, and the cost (in / cached / out · requests · seconds) — never contents. |
| **SC6** | **The button says what the gesture does, and the help says it too.** Under an agentic rung: **Prepare** (no fresh envelope) → **Send** (prepared; the confirmation) → **Prepare** again when stale; **Try again** after a failed send; under `mechanical-only` always **Send**; the editor's description carries the same verb. One key, Ctrl+Enter, throughout (Ruling 67; the same-key choice stays Inferred). A gesture that is ignored — during *preparing*, while a turn runs or waits — is **announced as a status** with its reason, never silent. On a mention-less draft, before the first gesture, the send row says *If Prepare derives a goal block, it can't be sent without an @path mention.* A gesture refused because a turn runs or waits names the turn, and the ordinal is a link to it. Under **agentic-advisory** a derived line carries *keep* and counts only once kept or edited; the send row says how many are not kept and that they send empty. **A kept line is the user's (Ruling 180 (3), C1):** Keep writes it into the draft, so a re-prepare never asks the model for it again; *keep*'s description says the line is a suggestion until kept. **New sessions open in agentic-advisory when Gate 1 admits it**, mechanical-only otherwise (Ruling 180 (1), amending Ruling 68's default only; never `agentic` by default). |
| **SC7** | **The reply side is the Console, folded per turn, and a failure lives where it happened.** A completed turn: outcome line, reply, *N events* collapsed. Running: the last four lines live, **Stop this turn** (its description: edits so far stay on disk and are listed on the turn). *Lane exited 1*: the last four lines, what did not happen, **Send again as a new turn** (it prepares again: one request) · **Open the log**. *Stopped by you*: edits so far, tokens, the partial file named, the same two recoveries. *Waiting for you*: the permission request, or the cap the operator enforced, in the turn that raised it — **Deny** first, then **Allow once** (or **Allow this turn** · **Open session settings** · **Stop this turn**), as an alert that never takes focus. A **refusal before start** (the subscription window) is **composer-side**: no turn joined the thread (Feedback:+Confirmed), the reason sits beside **Try again** with its reset time (a retry before it is refused again and spends nothing), the draft and its envelope are kept, and the recovery names session settings, which carry the backends. An enforced cap never refuses: it **asks, in the thread**, before the lane starts. Never a modal. |
| **SC8** | **Keyboard.** Focus lands in the editor on open. **F6** cycles header → thread → composer (→ the Console split when open). The thread is an APG **feed**: PageDown / PageUp move between turns, Ctrl+End reaches the editor, Ctrl+Home the header; inside a turn, Tab reaches provenance · compiled prompt · events · the turn's actions and Shift+Tab returns; Escape never leaves the document (P-13). The turn count in the header is the **jump list** (Addendum B's Score outline as an on-demand view): ordinal · the words · the outcome word, type-ahead on the ordinal, Enter focuses the turn. The mention picker is a listbox the editor controls (`aria-controls` · `aria-activedescendant`): Down / Up move, Enter inserts, Escape closes. Exposed to UIA as a `List` of `ListItem`s named *"b2, Refactor the layout store's…"* with the decoration line as `ItemStatus`. |
| **SC9** | **Announcements.** A turn's outcome is announced **once**, as a status (*Turn b2 completed: 3 edits, 12,400 tokens, 4 minutes 12 seconds*); a lane error, a refusal and a permission request are assertive; **event lines are never announced**; the Prepare states are announced with the verb Ctrl+Enter now performs; the class and the tier are spoken at the send (*Sending block b6 as a goal block, tier T1, class free-form* · *…as a message, tier T0…*). The feed carries `aria-busy` while a turn streams or the session restores. |
| **SC10** | **Names and states are real, not styled.** A structure line's name is constant (*Goal*); its mark is its `ItemStatus` / `aria-describedby` target and a refusal reason its `HelpText` / `aria-errormessage`, every reference resolving (the contract's dangling-reference row); an empty line's watermark is a placeholder, never its value; the class and tier controls are named *class free-form* / *tier T1*; provenance and compiled-prompt disclosures are named for their turn (*Provenance of b2*); a read-only editor says so (`aria-readonly`); the reply side's glyph is decoration beside its word. The disabled Send under high contrast maps to `GrayText`, never a coloured stand-in. |

### Motion inventory (DX19; additions to the section above)

| Moment | Duration | Why |
|---|---|---|
| A turn joins the thread (on the conductor's accept) | **0ms**; the thread follows only while pinned at its end | Layout is structure; a reader mid-thread is never moved. |
| Reply lines arriving on the running turn | **0ms** | Evidence appears; nothing slides. |
| The outcome word settles (running → completed / failed / stopped) | `{motion.fast}` colour and weight only | Feedback that the turn ended. |
| The running ring | continuous spin; under reduced motion a static ring beside the word *running* | The one moving element in a running turn. |
| The Console split, the jump list open | **0ms** | A population change (MS4), not a slide. |

### Copy added by this section (strings not already in a rule above or in Addendum D)

- `Nothing has run yet.` · `Write the first message below; every turn and its reply appear here, above the editor.` *(the thread's empty state; the first action is the focused editor)*
- `Write the next message. Mention the files it may write as @path.` *(placeholder after the first turn)*
- `This turn` · `session default` · `chosen for this prompt` · `Task class for this prompt` · `free-form — session default · no class ranks this turn` · `Use the chosen class as the session default — a separate act; never silent` · `Tier for this prompt · the rule said T1` · `Tier for this prompt · the rule could not decide` · `Restore the rule's value (T1)`
- `lease none yet — mention the files this run may write as @path` · `+1 more`
- `fan-out cap 2 (ceiling 3) · budget: bounded by your subscription · from session settings` · `T0 — the ceiling of 3 does not apply to this turn` · `fan-out cap: choose a tier (ceiling 3)`
- `Preparing… press again when prepared.` · `b1 is running. Wait — send after b1, or start a parallel session.` · `b5 is waiting for you. Wait — send after b5, or start a parallel session.` · `b2 queued — sends after b1` · `b1 stopped by you; b2 is waiting — Send it or cancel it` · `b2 is queued; cancel it or wait.` · `sent as the first turn of a parallel session` · `Refused before it started; a retry before 16:00 is refused again and spends nothing.` · `2 derived lines are not kept; they send empty.` · `b2 cancelled by you before it was sent.` *(a queued turn cancelled or withdrawn before it was sent; the turn's own label; the row's UIA help text)* · `Sent from revision 3 · request ab12cd3 · via claude-code` · `Attempt not recorded` *(the turn row's provenance disclosure and its UIA help text; Rulings 161, 162: the revision, the first 7 of the request's projection sha, and the route as the New session sheet shows the engine, `Terminal` for a terminal row; a field the attempt does not carry reads `not recorded`)*
- `Restoring this notebook's turns. Your message sends when they are back.` *(Ruling 175: the composer status, and the disabled Send's UIA help text, while a turn sent during a reopened notebook's read-back waits for it; the words stay in the editor until the turn is admitted after the restored turns)*
- `Restoring this notebook's turns failed: {cause}. Retry to restore them.` *(Ruling 175, the Owner's copy: the composer status, and the disabled Send's UIA help text, when a reopened notebook's read-back fails; `{cause}` is the failure's own message; the words stay in the editor; the Retry reads back again. A failed host open keeps Ruling 159's `Runs cannot be hosted in this window: {cause} Retry to open the host again.`)*
- `Goal · Done when · Not in scope — appear when you prepare (Ctrl+Enter)` · `fill in` *(watermark)* · `keep` · `restore`
- `the other 136, in the Console` · `Use as the next draft`
- `The lane exited 1 before any edit. Its last four lines are above; nothing under docs/proof/ changed. Send the same turn again as b6 (it prepares again: one request), or open the full log first.`
- `Stopped at 15:23:22 after 1 edit (docs/proof/pp-0142.md, partial, 3,900 tokens). The file stays as the lane left it. Send the same turn again as b6 (it prepares again), or open the log.`
- `Refused before it started — your subscription's window is exhausted until 16:00 (resets in 37 min). Nothing ran and nothing was spent; your draft and its prepared envelope are kept. Send it after 16:00, or change the session's backends in session settings.` + `Open session settings`
- `claude-code asks to write outside the declared scope: docs/audit/audit-log.jsonl. The lease is docs/proof/**. Allow once lets this one write through; Deny keeps the lease and the lane continues without it.`
- `Spend has reached the cap you set (40,120 of 40,000 tokens this session): allow this turn, raise the cap, or stop. Nothing has run.` *(Ruling 78 — a measurement, never a prediction; the cap asks in-thread before a turn starts and never stops a running turn, whose outcome line reports the overrun)*
- `not a subscription. The compile bills the window a lane does; bind a subscription account in providers.json, or send as is.` · `the 60 s compile bound passed with no answer. Prepare again, or send as is.` · `the model's output failed the schema; nothing was applied. Prepare again, or send as is.` *(the reasons SC5's degraded string takes)* · `Session settings changed since it was prepared (fan-out ceiling 3 → 1) — press again to prepare it.`
- `Budget` · `Bounded by your subscription` · `bounded by your subscription — not measured here` · `Enforce a cap for this session` · `Off: spend stops where your subscription stops. On: you set a number of tokens; a new turn will not start past it without asking; a running turn finishes.` · `Default task class` · `free-form on open` · `Every new prompt starts with this class. Change it on any prompt from its decoration line; that never changes this default.` · `Compile mode` · `mechanical-only` / `agentic-advisory` / `agentic` *(a combo box named Compile mode, changed by keyboard; a rung the gate refuses reads `<mode> — not available`, disabled, with the gate's reason as its description — Ruling 180 (2))* · the line beneath it states the mode in force and why (C3): `Agentic-advisory: the compile step suggests Goal, Done when and Not in scope; each counts only once you keep or edit it. Gate 1 admits it: the compile-pin spike matches the installed adapter.` · `<the mode's meaning> This session is set to <mode>, but the gate now refuses it: <the gate's reason>.` *(a session stored on an agentic rung the gate now refuses — a demotion is computed, never remembered; T30 n3)* · `Mechanical-only: one gesture, you fill the structure. Agentic-advisory is not available: <the gate's reason>.` · `Mechanical-only: one gesture, you fill the structure. Agentic-advisory is available; choose it to have the compile step suggest the lines.` · `Compile mode is now <mode> for new prompts.` · `Keep the suggested line as written. A suggestion counts only once you keep or edit it; a kept line stays in your draft until you send it. It is not yet kept when AI-DE restarts.` · `Backends`
- `template none` · `Console` *(the split toggle: "show the merged stream beside the thread")* · `following b5` · `at b2` · `Jump to a turn` · `Restore the layout (Ctrl+K, Z)`

### AI-UX (U13–U15; additions)

**Shape of AI:** the decoration line and its provenance are **Identifiers** (what the system decided,
and from what); the compile line and *what was read* are **Trust builders → Disclosure** (which model,
which profile, what it read, what it cost; *suspect* on the line and on every value when it acted);
the derived lines with *restore* (and *keep* under advisory) and Send-as-confirmation are
**Governors**; the thread's empty state, the jump list and the button's verb are **Wayfinders**.
**HAX:** G1/G2 (the tier's rationale names who filled the structure), G7 (the same gesture prepares
and sends), G8 (restore or empty a line in one act; the rule's tier one row away), G11 (a provenance
row per decoration), G18 (a stale envelope says so on the compile line; a reused one says no request
was made). The budget's metered state (U15a) is the subscription window with its reset time, or the
cap the operator enforced with its count, never a plausible number.

### Recorded deviations (CD16; additions)

| Deviation | Reason |
|---|---|
| `Layout:StreamingThread` **adopted** for the session document; spec `spec-addendum-c-perspectives` §C1 and §B2 say *not adopted* (composer beside canvas) | The operator's verdict and the whole-real-estate ask; the section above listed reply-beside-input as its own unvalidated residual. **Filed: Ruling 74** — Addendum C §C1/§B2 amended; Addendum A §A2/§A6/R16 by errata note; the specs agree. |
| The Console is the reply side of each turn; a Console pane beside the composer is not rendered at rest | Ruling 21's split survives as an on-demand view of the same stream (SC1). **Filed: Ruling 74** (Addendum A §A2/§A6/R16 via `note-conductor-spec-errata-session-thread`; C §B2 amended). |
| The thread follows only while pinned at its end (D1's row auto-scrolls) | A reader mid-thread is never moved; a turn joining announces itself (SC9). |
| The tier control sits on the **decoration line**, not on the compile line (Addendum D §B2, §B4) | One grammar for every turn (SC2): a past turn's tier and a current turn's tier read in the same place; the compile line keeps the provenance of the *compile*. **Filed: E2** — Addendum D §B2/§B4/§B5 and US-D6 amended; the tab order filed is this mockup's (compile line before the decoration line). |
| The write-scope line is the decoration line's **lease segment** (C §B2 lists it as its own region) | Derive, don't store: the lease *is* the write scope; one row fewer beneath the editor. A finding for the spec's owner. |
| The header's control reads **`template none` / `template change-order v2`**, not *Free-form* / *Template* (Addendum B `:181`, C §B2 "shape control") | *Free-form* is now the default task class (Ruling 72) and *shape* names the submission shape (Addendum A R15 b2: Message \| Goal-block) on every decoration line; a third meaning for either word is a vocabulary collision. The send row's shape badge of the section above is **deleted**: the decoration line's `<shape>` and `template` segments carry it 24px above. **Filed: E1** — Addendum B `:181`/`:186` by errata note, C §B2 `:971`/`:977`, US-C13 and the glossary amended: *shape* is Message \| Goal-block, *template* is `none \| id@version`, *class* is the task class. |
| Addendum D's *mode: mechanical-only* compile-line string is not rendered, and a tenth string, *Cancelled — draft edited*, is | Under `mechanical-only` with no template the compile line is absent (SC5: four rows at rest); the compile mode is a session setting the popover shows. An edit during *preparing* abandons an opened envelope, which Flow D-1 routes back to *draft* without a word; the design says so on the compile line. **Filed: E5** (the string is provenance, `opened.compile_mode`) and **E4** (`cancelled` stays the seventh outcome; *… reused, no new request* is the tenth string; Flow D-1's edge carries the cancelled string). |
| `template`, `suspect` and `gaps` refuse Send with *This prompt is a goal block and needs Not in scope.* — `gaps` carries exactly one gap; under `agentic-advisory` two unkept lines send blank with Send enabled, as Addendum D §A11 says | `SpawnContract.Validate` refuses a blank boundary tier-blind (C's own shape rule), so a goal block needs all three lines at any tier. **Ruled: Ruling 75** — the one true sentence, tier-blind; a blank Goal or Done when makes a Message (announced at Send), never a refusal; under advisory an unkept Goal or Done when → Message, an unkept Not in scope with both others confirmed → refused with *keep* offered; *they send empty* is true only for lines whose blankness yields a Message. |
| A Send while a turn runs or waits offers *"b1 is running. Wait — send after b1, or start a parallel session."* — a two-action status line, no dialog, no modifier key | **Ruled: Ruling 95**, reversing Ruling 77(b) as its condition 2 foresaw. *Wait* compiles now (the same gate, the same bytes, sha recorded) and queues **exactly one** turn — a thread row in state `queued` (*"b2 queued — sends after b1"*) whose only action is **Cancel** (its words return to the editor; editing is cancel-and-redraft). It sends automatically only when b1 ends Completed/Answered; after Stop or a failure it waits — *"b1 stopped by you; b2 is waiting — Send it or cancel it"* — with **Send now** on the row for that case only. A further Send while one is queued: *"b2 is queued; cancel it or wait."* *Start a parallel session* derives a sibling (same workspace, backends and config, `origin = parallel:<parent id>`, the name by Ruling 99's rule), docked in Coding's Left zone beside the parent (Ruling 83), the draft sent as its first turn through the sibling's own gate; the parent's draft is consumed only then. Measured first: two engine processes on one workspace run concurrently (Ruling 95 condition 1, `docs/proof/send-while-running.md`). Ruling 77(a) unchanged: no *Send now* during *preparing* — wait, or Cancel (*"Cancel — send without the model's lines"*). |
| `Ctrl+K, Z` on the restore control | `workbench.maximizePane` is bound to it (`WorkbenchCommands.cs:60`); that it *toggles* is **[Inferred]**. |
| The `hc` theme in the mockup is a stand-in palette | Kept so the harness can show which ground-only states carry a system pair (the finding class of A-7); its audit reports *not measured*, never a pass. |

### Errata after Rulings 80–82 and 87 (2026-09-13, node D3): the editor's rest, the Console's grain, the conversation

*Node D3 (`docs/reviews/ui-operator-findings-2026-09-13.md`); the rows above are read as amended here; the mockup is `docs/mockups/session-conversation.html`; no colour role is added.*

**The comparable is the CLI's transcript idiom** — rendered prose, a collapsed *thinking* line, one line per tool call with a disclosure, then the answer *(Inferred from use)*; what screenshot 3 showed instead, counted, is the review's §2b. The rows below make the thread render the fold it already holds.

| Row above | Was | Now (the ruling, and D3's rendering of it) |
|---|---|---|
| Direction brief — constraints, *"the maximized Center stack (Ruling 47)"* | the session takes the whole tree | The session document is **docked in Factory's Left zone** (Ruling 83; the shell section's errata); `Ctrl+K, Z` is the on-demand whole tree. The contract below is measured at 1440 × 900 with the session **docked at Left, extent 1.3** — the 96ch measure must still fit (Ruling 83 condition 1). |
| *"Not chunky"* — editor share (the front-door row this section inherits) | ≥ 45 % of the zone height; never below 130px | **Derived from the thread's need (Ruling 80).** **0 turns:** the thread is its two-line caption and the editor takes the rest of the body — no vertical scrollbar before the operator types. **≥ 1 turn:** the editor **rests at 280px** and scrolls only past it; the thread takes the remainder. **130px is the floor** under a small window — **one constant**, `ComposerSurface.EditorFloor`, read by the host and pushed to the page (`composer.html`'s own `min-height: 110px` is a second definition of one floor, DM-A: the page reads the pushed value). `SessionDocumentSurface.ComposerShare` retires. |
| "Chat-like" — the editor's top edge | equal at 1, 5 and 40 turns, read in one pass | Equal at 1, 5 and 40 turns; **at 0 turns the editor's bottom edge is the composer's and its height is `body − header − caption − chrome`**; one audit pass reads all four. |
| "Chat-like" — editor height | ≥ 130px, ≤ 280px then scrolls | **280px at rest with turns** (≥ 130 only when the window cannot give 280); **fills the body at 0 turns**; a scrollbar appears only when the text exceeds the rest height. |
| The turn — reply side: outcome line | first on the reply side; *N events* folds every event | **Last on the reply side** — the conversation ends with its outcome (Ruling 82's order: prose · reasoning · tool call+result · outcome). *N events* folds **only the non-conversation rows** (`acp.*`, the conductor's accept / complete lines, stderr): Ruling 74's one fold, re-pointed to `Coalesce` (Ruling 81). The failure box and its actions follow the outcome line. |
| The turn — reply side: the reply | plain text, one blob | **The conversation, in event order**, rendered from **`Coalesce(turn.Events)`** — the same pure function the Console split reads (Ruling 81; one derivation, two readers, DM7): **prose** — `agent.msg` coalesced, **rendered markdown** (headings 13px `{typography.weight-medium}` — one size, weight carries the level; lists; `{typography.mono}` code on `{colors.surface-sunken}`; tables by hairline, never a box) with **no link activation** (a link is its text followed by its URL, visible, in `{typography.mono}` `{colors.text-muted}` — never a control, never hover-only) and **UTF-8 throughout** — `—` and `§` render as themselves (Ruling 87) · **reasoning** — `agent.thought` coalesced · **tool call + result** — one item per `tool.call`, its `tool.result` rows attached by `toolCallId` · the outcome line. `acp.*` frames (`usage_update`, `available_commands_update`, `acp.result`) are **Console evidence, never conversation**; usage feeds Spend (Ruling 78). |
| The turn — reply side: events | 20px lines; folded on a completed turn; the running turn shows its last four live | **Tool item** — a 24px line inline: one neutral decorative marker (the CLI's bullet) · **the kind as a muted word from the frame's `kind`** (`read` · `edit` · `execute` · `search` — text, never a per-kind icon: 1.1.1) · the title in `{typography.mono}` `{colors.text}` · the status word (the ring *running*, `{colors.verified}` *done*, `{colors.danger}` *failed*, `{colors.text-muted}` *interrupted*) · **detail ▸** — a disclosure that opens the input and the result as 12px `{typography.mono}` on `{colors.surface-sunken}`, ≤ 200px then scrolls. **Reasoning item** — the CLI's collapsed-thinking idiom (the Owner's filing note, D3's call within Ruling 82's bounds): one 24px line *Thinking* in `{colors.text-muted}` beside a three-dot glyph (no duration: the fold carries the first chunk's timestamp only, and time-to-the-next-event is a plausible wrong number), a disclosure that opens the coalesced thought as 12px `{colors.text-muted}` **plain text** at 96ch (no markdown, no links — it is not the lane's answer); **collapsed by default, never announced** (SC9), `aria-live="off"`, no per-session "always open" setting (a next step, not scope). The **running** turn renders its items live, the last one growing; **Stop this turn** stays on the outcome line. Non-conversation rows keep the 20px event-line form inside *N events*. A `tool.call` with **no result on a turn that is no longer live** (stopped, exited) reads ***interrupted*** in `{colors.text-muted}`, static — never *running* with a ring. A failed **past** turn renders its conversation like any other; only its actions fold (SC7). |
| SC7 | outcome line, reply, *N events* collapsed | A completed turn: the conversation's items, then the outcome line carrying *N events* (non-conversation rows only); the failure box and its actions after it. |
| SC8 | inside a turn, Tab reaches provenance · compiled prompt · events · the turn's actions | … provenance · compiled prompt · **each reasoning disclosure · each tool item's detail** · events · the turn's actions, in DOM order — **except on a running, waiting, failed or stopped last turn, whose entry stop is its first action** (*Stop this turn* · *Deny* …), and **Shift+Tab from the editor lands on that action** (the composer follows the thread). An opened detail or compiled prompt is a keyboard-scrollable region (a stop of its own while open; PageDown inside it scrolls it, never jumps turns). A status change **updates the item in place** — focus inside a turn survives every snapshot (DS-1 Q10's rule, restated for items). |
| SC9 | event lines are never announced | … **reasoning and tool items are never announced** (they are event-derived; the outcome is announced once); prose is not announced while it streams. |
| SC1 — the Console split | a view of the same stream unfolded in time, one line per event, beside the thread | **With the session docked at Left the split opens in the Center zone** — a *Console — <session>* document beside the session, the natural occupant of *"code viewers, prompt drafts and search open here"* — never inside the Left pane, whose 673px cannot hold a thread and a Console side by side *(Inferred: Ruling 21/74 say "on demand", not where; a question for the conductor)*. **One row per message (Ruling 81):** `hh:mm:ss · lane · message · <the joined text> · n chunks`; a **thought** row the same, dim; `tool.call` · `tool.result` · `permission.request` · `acp.*` stay **one row per event**. A message interrupted by a tool call is two rows — the boundary is the interleaving. The chunk count is rendered from the fold, never asserted. **The split's rows equal `Coalesce(turn.Events)` of every turn, in order, and the thread's reply side renders the same `Coalesce` output** (Ruling 74 condition 1 as amended). |
| "Chat-like" — new rows | — | *Console rows = `Coalesce(events)` of every turn, in order* (an identity read from the rendered DOM) · *Reasoning rows announced: 0* · *0 turns: no vertical scrollbar in the editor; editor height = body − header − caption − chrome* · *the editor rests at 280 at 1 / 5 / 40 turns with the structure collapsed* · *geometry (document · composer · thread · editor), reported*. The **≥ 3 turns half visible** row is read at 1440 × 900 and at the operator's 2560 × 1600 — the review's §2c carries what each layout gives. |
| Motion inventory | — | A reasoning or detail disclosure: **0ms** (a population change, MS4). A tool item's status settling: `{motion.fast}` colour and weight only. The running item's ring: the one moving element; static under reduced motion. |
| Copy added by this section | — | `Thinking` · `detail` · `running` · `done` · `failed` · `interrupted` · `41 chunks` · `message` · `thought` · `Console — payments extraction` *(the split's Center tab)* · `Console: every wire frame, one row per message` *(the split toggle's description)* |
| Recorded deviations | — | The `agent.thought` row's shape is **Inferred** until a frame is captured (Ruling 82 condition 1 — the corpus has none). The reply's markdown renderer is the WPF thread's — which subset it renders (headings, lists, code, tables) is CV-5's design-slice question; the mockup renders that subset. The split's home in the Center at Left is Inferred (above). **Density at the startup size is not met** — with the session at Left and the startup default's terminal across the bottom the thread is 0px at 1440 × 900; the review's §7 puts the options to the conductor (the operator's screenshots show the Bottom collapsed). |

---

## Solution tree (D-0, Understand navigator)

N8 `/ui-design` create. Mockup: `docs/mockups/solution-tree.html`. Spec: `spec-understanding-views` Part B/C. Toolkit: WPF `TreeView` (`docs/spikes/d0-tree-toolkit/RESULT.md`). **No new colour token.** Unindexed uses `{colors.unverified}`. HTML is direction; native PASS is the proof pack.

### Direction brief (DX5)

**Who and state.** Architect / reviewer already in Understand, expert, keyboard-first, distrusts a clean empty pane. Same person arriving from Factory is looking for a navigator beside the graph, not a second Explorer.

**Job-to-be-done.** See what the index covered, what it did not, and jump to the file or the graph without taking silence for coverage.

**Archetype.** B1 Keyboard-Velocity composed onto `PerspectiveShell` (spec Part C). Signature:

```
KeyboardVelocity { Type:OLTP; Arch:SPA; Layout:MasterDetail; Density:Compact; Nav:CommandPalette+Sidebar; Viewport:DesktopBound; Input:KeyboardFirst+PrecisionPointer; Color:DarkAdaptive; Type:Utilitarian; Depth:Flat; Sync:ServerStrict; Persistence:Session; Feedback:Confirmed; Motion:Micro; Pacing:Freeform; Transition:HardCut; A11y:WCAG_2.2_AA+HighLegibility; x-platform:windows; x-framework:wpf; }
```

Verified against the task: browsing the tree is serial (one focused row); reading coverage marks is parallel on the visible rows. Not H2 (no file CRUD). Not C1 (the graph already is the canvas). Not B2 (not an admin table).

**Three adjectives.** Dense, not cramped. Honest, not optimistic. Calm, not ornamental.

**Named references.** JetBrains Rider Project tool window: unindexed as a labelled state, never a silent hide (pattern; not yellow-as-only-signal). VS Code Explorer `files.exclude`: omission without a glyph — **do not copy** (skip-listed dirs have no row; chrome carries the count). Windows File Explorer / WPF `TreeView`: Tree/TreeItem, arrows, 16px expander slot. AI-DE Understand host: tokens, 28px compact rows, confidence as glyph + word + colour.

**Anti-goals.** Not Explorer. Not Atlas. Not a file-manager toolbar. Not a `bin` row, greyed or otherwise. Not colour-only Unindexed. Not `{colors.inferred}` or `{colors.stale}` for Unindexed. Not 44px rail rows. Not a skeleton that looks like a complete tree.

**Constraints.** Native WPF on Windows; compact 28px rows, 24×24 minimum hit, `{icon.sm}` 16px inside the row; WCAG 2.2 AA; dual-activate Enter = View source, Ctrl+Enter = Reveal in graph; tree focused so Factory's composer chord is not stolen.

### Personality (DX6)

- **Type.** `{typography.ui}` at 13px for node names; 12px `{typography.weight-medium}` for chrome disclosures; `{typography.mono}` only when a path is shown as a path.
- **Colour.** `{colors.accent}` + `{colors.accent-contrast}` for the selected row only. `{colors.unverified}` is the third signal for Unindexed and Not recorded. `{colors.text-muted}` for skip-count and `Omitted (N)`. `{colors.stale}` + word `Stale` for refresh-in-flight. `{colors.danger}` for errors.
- **Space.** 8px inside a row, 12px between chrome and tree, 16px pane padding. Tighter within a parent group (indent) than between chrome and rows.

### Copy added by this section (DC-196; quoted by the mockup)

- `Solution tree`
- `Unindexed`
- `Not recorded`
- `Omitted (N)`
- `N skip-listed directories omitted`
- `Open a workspace to see its solution tree.`
- `Reading the workspace tree…`
- `Stale`
- `No indexed artifacts or folders to show.`
- `Show Graph`
- `Could not read the workspace tree.`
- `Could not open source.`
- `Could not reveal in graph.`
- `Retry`
- `Python and TypeScript files are not listed individually. The scope folder is indexed.`
- `View source`
- `Reveal in graph`

Copy added by this section, as id rows (review oracles quote these strings):

| ID | Canonical copy |
|---|---|
| ST1 | Not recorded — the disclosure on a folder the census could not read (I/O, permission or reparse point) |
| ST2 | Python and TypeScript files are not listed individually. The scope folder is indexed. |

Do not label skip-listed directories hidden or excluded. Do not say indexed folder.

### Motion inventory

| Moment | Duration | Why |
|---|---|---|
| Loading to result | **0ms** (`Transition:HardCut`) | A census is a fact, not a scene. |
| Indexed-parent expand/collapse | `{motion.fast}` height of children only; **0ms** under reduced motion | Confirms the folder opened. Unindexed rows do not animate. |
| Selection | `{motion.fast}` colour only | The focused path is the focal point. |
| Skip-count / Disclosure appear | **0ms** | Chrome is structure. |

### Recorded deviations (CD16)

| Deviation | Reason |
|---|---|
| HTML mockup is direction, not native PASS | UI-T4: UIA, keyboard, DPI, High Contrast need runtime proof (`docs/proof/native-ui-solution-tree.md`). |
| High-contrast harness uses stand-in values | Same class as the shell mockup; the audit reports *not measured* on `hc`. |
| Default zone is Left beside Graph | Spec left this to design-slice; comparables put the tree left (**Inferred**). UX-1 still holds via View → Show Solution tree. |
| Reveal in graph sits on the existing node menu for pointer users | N4 UX residual. Keyboard stays Ctrl+Enter. Primary pointer activate is double-click = View source (Enter). |
| `ui-craft-gate.py` `cramped-padding` Minor on tree rows (left inset) | Compact WPF TreeView keeps a 16px expander slot (spike F9: Hidden, not absent). Inflating left padding to please the web detector would desync the mockup from the native indent. 28px row height is UI-10. |

## October 18 exploration — the notebook and execution workbench

This extension governs the exploratory `factory-workbench.html`, not accepted production behavior.
Its UX layer is [workbench-loops-ux](docs/specs/workbench-loops-ux.md). It reuses the existing token
frontmatter and contrast matrix. The shell keeps `PerspectiveShell / MultiPanelWorkstation`; the
authoring pane adds G3 `ComputationalNotebook`, with local persistence, explicit execution and
separately dockable output. The editor is continuous prose/code on the pane's surface. The run
surface is a peer, not a subordinate console. Factory / Review / Understand and their feature
children live in the left navigation. Open document identities may have document tabs; feature tabs
across the right pane are prohibited in this iteration.

The expert is immersive, deliberate and inspectable in the work; fragmented, obstructive and
theatrical are the opposites. Segoe UI carries prose and chrome; Cascadia Mono carries code and
exact identifiers. Existing neutral surfaces and one accent protect the document's focal point.
Compact chrome surrounds a 15px prose editor with 1.65 line height; the 22px title and 18px section
headings establish hierarchy. A margin gutter carries section/run affordances without boxing each
paragraph. No rounded card grid, gradients, decorative icons or generated assets are introduced.

| Surface | Ready | Empty/loading | Error/partial/stale | Focus/overflow |
|---|---|---|---|---|
| Notebook | Continuous prose, code and inline context; rich/source projection | Teaching first paragraph; content-shaped loading placeholder | Draft survives; previous output labeled stale; retry never discards edits | Explicit focus outline; internal scrolling; long paths wrap |
| Execution | Approach summaries, tool events, output and evaluation | Named queued/starting states | Stop requested differs from interrupted; denied tools and unknown outcome explicit | Follow-latest can pause; pane remains independently scrollable |
| Visualizer | Diagram with text/table equivalent; source and metadata views | Scope-specific empty explanation | Missing/omitted edges named; stale baseline visible | Keyboard node selection and zoom; selected object can become a question |
| Checklist | Proposed obligation, evidence state and acknowledgment separately | Create from a question or review packet | Acknowledgment never marks a test passed | Long obligation labels wrap; counts show a denominator |
| Connections | Product, transport, account, entitlement and capability separately | Discover/sign-in/qualify sequence | Approval-required, unknown billing, quota and unsupported actions explained | Six provider families remain inspectable; no API-key setup form |
| Coordination | Relationship + harness + contract + progress + presence | No registered work, or loading observation | Stalled despite fresh heartbeat; stale ACK; unknown leader; interrupted attempt | Table alternative; human consent distinct from Owner-model ruling |

Copy added by this section (review oracles quote these strings):

| ID | Canonical copy |
|---|---|
| NB1 | *(not built, owed by WL-2's draft store (ADR-0043): no code in src renders this sentence (0 hits, copy-pin/n2/N2-NB1.txt); returns to a pin when that slice lands it (Owner, 2026-10-20))* Draft saved on this device. |
| NB2 | This output belongs to an earlier draft. Run again to refresh it. |
| NB3 | notebook revisions are not recorded: the workspace refused to open this notebook ({reason}) — the notebook's revision state when the workspace refuses to open it (`DaemonNotebookRevisions.OpenRefusedCopy`) |
| RUN1 | *(not built, owed by WL-4 (docs/specs/workbench-loops-ux.md:686, docs/architecture.md:1509): no code in src renders this sentence (0 hits, copy-pin/n2/N2-RUN1.txt); returns to a pin when that slice lands it (Owner, 2026-10-20))* No reasoning summary supplied. |
| RUN2 | Stop requested. Waiting for the harness to acknowledge. |
| RUN3 | *(design-only, no owning story: no code in src renders this sentence (0 hits, copy-pin/n2/N2-RUN3.txt); kept for review by the next slice that touches runs, never retired (Owner, 2026-10-20))* Response complete. Evidence still needs review. |
| RUN4 | *(superseded by TurnCopy.ReasonSentence: no code in src renders this sentence (0 hits, copy-pin/n2/N2-RUN4.txt); the DeliveryUnknown state now reads "Delivery is unknown: the harness may or may not have received this turn." (src/AiDe.Core/Presentation/Sessions/SessionThread.cs:348) (Owner, 2026-10-20))* Connection lost. The run outcome is unknown. |
| RUN4a | Last event received: #{seq} at {HH:mm:ss}. — or, with no event: Last event received: not recorded. (Ruling 164: only on a DeliveryUnknown row, after its reason sentence; the HelpText repeats it.) |
| TURN1 | running · waiting for you · completed · answered · lane exited {n} · failed · stopped by you · preparing · stop requested · delivery unknown · rejected · denied · over limit · outcome not recorded · queued · cancelled by you (`TurnCopy.OutcomeWord`: the outcome word of a turn state; SC7 names the outcome line) |
| TURN2 | {ordinal}, {words} — the turn's UIA name: the ordinal, then the first 120 characters of what the operator typed, … when truncated (SC10) |
| TURN3 | class free-form · tier T0 · lease src/** · goal block (`TurnCopy.DecorationLine`: the decoration line, name and value joined by ·, the shape by its value alone) |
| TURN4 | {n} edits · 1 edit · edits not recorded (`TurnCopy.EditsText`) |
| TURN5 | {n} tokens · tokens not recorded (`TurnCopy.SpendText`: never 0 for absent usage, Ruling 78) |
| TURN6 | {n} events · 1 event (`TurnCopy.EventsText`) |
| TURN7 | 4 min 12 s · 41 s · 1 h 02 min (`TurnCopy.DurationText`, at one precision) |
| TURN8 | 4 minutes 12 seconds · 41 seconds (`TurnCopy.SpokenDuration`: the spoken form of a duration, SC9) |
| TURN9 | {sum} tokens this session · bounded by your subscription — or spend not recorded · bounded by your subscription; {sum} tokens this session ({k} not recorded) · bounded by your subscription; with a cap: {sum} of {cap} · cap enforced (`TurnCopy.SessionSpend`: the header's budget state, Ruling 78) |
| TURN10 | {queued} queued — or {queued} queued — sends after {behind}; when the queued turn waits on the operator: {behind} stopped by you; {queued} is waiting — Send it or cancel it (`TurnCopy.QueuedSentence`, Ruling 95; the outcome word is the behind turn's, here stopped by you) |
| CHECK1 | *(superseded by CHK2: no code in src renders this sentence (0 hits, copy-pin/n2/N2-CHECK1.txt); ChecklistCopy.Acknowledged now reads "Acknowledged — not satisfied. Acknowledging is not evidence." (src/AiDe.App/Workbench/Checklist/ChecklistCopy.cs:19) (Owner, 2026-10-20))* Acknowledged by you. Execution evidence is still missing. |
| CHK1 | No obligations yet. Add the conditions this work must meet. (WL-1b checklist, empty; `ChecklistCopy` holds every CHK string) |
| CHK2 | Evidence missing. — the row's evidence label with no link; the human state is a separate label (Not reviewed. · Acknowledged — not satisfied. Acknowledging is not evidence. · Deferred — acceptance stays blocked. · Needs a decision.) |
| CHK3 | Satisfied by run {7-char key} (intent revision {n}). |
| CHK4 | The evidence belongs to an earlier draft. Link evidence from the current draft. |
| CHK5 | Evidence currentness is not recorded, so this does not count as current. |
| CHK6 | Ready to accept. — or the first blocking gap, as the Core fold writes it (Blocked — “{obligation}” has no current evidence. · Blocked — intent revision {n} is not accepted. · Blocked — no obligations are declared for this work. · Blocked — the intent notebook has no saved revision. · Blocked — “{obligation}” has only evidence from an earlier draft. · Blocked — whether the evidence for “{obligation}” is current is not recorded. · Blocked — “{obligation}” needs a decision.) |
| CHK7 | Accepted: the declared deliverable at intent revision {n}. This records acceptance of the deliverable only. It does not say the work is implemented or merged. (Ruling 179: the only string that may say "implemented" or "merged") |
| CHK8 | Not accepted. {the gap sentences} — read out in the polite live region when *Accept deliverable* is pressed while blocked; the button is never disabled for a gap |
| CHK9 | This notebook has no work journey. It was made before work journeys existed. Obligations need a work journey. |
| CHK10 | This checklist belongs to work journey {journey}. Its notebook is not open. Reopen it from File → Recent sessions to review this checklist. |
| CHK11 | No notebook is focused. Open a notebook in Factory, then open its checklist. |
| CHK12 | Accept intent (revision {n}) · Intent revision {n} is accepted. · Accept deliverable |
| CHK13 | Accepted at an earlier intent revision. The intent has changed since, so this acceptance does not cover the current revision. (`ChecklistCopy.AcceptedEarlier`: the stale-acceptance sentence) |
| CHK14 | Acknowledge — the row's button that records an acknowledgment (CHK2: it is not evidence) |
| CHK15 | Add obligation — the button that adds a row to the checklist |
| CHK16 | Defer — the row's button that defers the obligation (CHK2: acceptance stays blocked) |
| CHK17 | Link the latest run — the row's button that links the session's latest run as evidence |
| CHK18 | Loading the checklist… — shown while the obligations are read |
| CHK19 | Mandatory — the label on an obligation that blocks acceptance |
| CHK20 | Needs decision — the row's button that marks the obligation as needing a decision (CHK2: the state reads Needs a decision.) |
| CHK21 | New obligation — the name a freshly added obligation starts with |
| CHK22 | The workspace service is not connected, so obligations cannot be read or recorded. |
| DOCK1 | Pane hidden. The run continues. |
| DOCK4 | Kept 1 prompt draft as it was: prompt drafts do not become notebooks. — plural: Kept {N} prompt drafts as they were: prompt drafts do not become notebooks. (Ruling 173: said once, on the restore that migrates a slot) |
| AUTH1 | *(design-only, no owning story: no code in src renders this sentence (0 hits, copy-pin/n2/N2-AUTH1.txt); kept for review by the next slice that touches route auth, never retired (Owner, 2026-10-20))* Signed in does not mean this route is qualified. |
| DEMO1 | *(superseded by mockup-only: no code in src renders this sentence (0 hits, copy-pin/n2/N2-DEMO1.txt); it is mockup-only text, prototype only, never product copy (Owner, 2026-10-20))* Interactive prototype. Runs, accounts and evidence are simulated. |

Motion inventory: focus/selection changes are immediate; optional status transitions use
`{motion.fast}` and `{motion.ease}`; no animated layout, pulsing status or artificial typing.
Reduced motion disables the optional transition with identical state announcements. Model activity
is represented by reported events and readable summaries only; hidden reasoning is never invented.
Wrong answers expose correction and checklist actions. HAX control, correction and expectation
guidance and Shape-of-AI Governors/Trust builders apply. Missing usage remains `Not recorded`.

Pointer docking has move-menu and keyboard resize equivalents. Float in HTML is explicitly an
in-window approximation; native windows, UIA, IME, mixed-DPI restoration and WebView focus handoff
remain native proof obligations. A dock header identifies content, scope linkage and close/restore;
hiding a pane does not terminate its work. Preset changes preserve the draft, immutable run snapshot
and selected evidence. Budgets (proposed, not measured runtime claims): local edit input p95 under
50ms for a 100k-character document, pane selection under 100ms, event batches bounded and virtualized;
large-document IME/undo/selection and slow-stream tests gate production adoption.

Editor intelligence is a core acceptance floor: `@` / slash / Ctrl+Space completion, keyboard
selection and dismissal, source-aware help, signature information, diagnostics and previewed
multi-edit with undo. The suggestion list is a transient editor accessory, not a permanent side
panel. Deterministic repository/skill completions are distinct from optional model-generated
suggestions. Native sign-in is explicit and harness-owned; the app never silently changes the
authentication or billing route. These additions are traced in UX13–UX16 of the prototype contract.
