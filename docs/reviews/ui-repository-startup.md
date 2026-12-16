---
id: review-ui-repository-startup
title: "Repository startup: put the conversation first"
type: doc
status: proposed
owner: "@timianmalloo"
phase: workbench
tags: [ui, startup, harnesses]
links:
  - { to: spec-workbench-loops-ux, rel: relates-to }
  - { to: review-ui-explore-graph-and-tree, rel: relates-to }
  - { to: spec-repository-startup, rel: documents }
review-by: "2027-03-10"
summary: >-
  Reviews the first window after opening a repository. The conversation is the primary experience;
  files provide immediate orientation, and indexing prepares an optional pivot into Understand.
---

# Repository startup: put the conversation first

Opening a repository should make it possible to work, not ask the operator to define what kind of work they are about to do. Show the files as soon as the repository opens, put the caret in the conversation, and index in the background. **Understand is a pivot, not the default landing.** The earlier map-first critique still applies *inside Understand*; it no longer describes how the app opens.

| Location | Dimension / severity | Evidence and confidence | Change |
|---|---|---|---|
| Open repository | Wayfinding / critical | **Verified source:** `MainWindow.xaml.cs`, `OpenWorkspaceAtAsync`, attaches and ends by telling the operator to run the File menu index command. **Observed by operator:** exploration panes initially empty. | Land in the conversation with a usable Files pane. Start the normal incremental index without making the operator discover a command. |
| New session | Cognitive load / major | **Verified source:** `NewSessionFlow.StartAsync` shows a sheet even after it has a root; ADR-0033 already defaults the task class to free-form. | Keep extra settings available, but stop interposing them on repository open or ordinary New Session. |
| Prompt start | Input / critical | **Verified source:** `SessionComposerBinder.Bind` can return before `Configure`; on its successful path, it switches the draft to a goal block. The earlier runtime observation found a ready WebView with no mounted editor after a needs-login refusal. | Mount the editor independently of send eligibility. Let the operator type ordinary Markdown; surface the exact-input review and existing governed requirements at preparation, without inventing missing intent. |
| Transcript | Hierarchy / major | **Operator feedback:** composer still feels like a textbox. **Flagged:** no fresh native visual census. The existing AC-E01 and AC-R02 describe much more than a visually larger input. | One conversation timeline, one persistent input, inline tools/permissions/results, and optional detail. Escape, focus, clipboard, history and follow-latest are behavior, not decoration. |
| Native route | Trust / major | **Verified previous investigation:** Copilot resolved on PATH while the app setup copy said it was not installed by the product. `AC-H01b/c` and `AC-H02` already separate presence, profile and readiness. | Reuse a qualified native route by default, display the route beside the input, and make exceptions recoverable there without gating drafting. Do not create an API-key route as a substitute. |
| Pivot | Continuity / major | **Verified source:** `ZoneLayout.UnderstandDefault` opens Graph and Tree; prior review confirmed the count-unit defect and left blank-canvas cause unverified. | One named pivot; carry repo and, where supported, indexed selection into the grouped map. Keep Tree as the file route, preserve the draft and run on return, and do not claim a sequence mapping. |

## Design direction

Use the existing Windows workbench shell. Inside it use the D1 Generative Stream Thread pattern for the main reading/writing loop and the familiar native object list for Files. The conversation is **ready, not ceremonial; calm, not inert; explicit, not noisy**. Type follows the existing Segoe/mono split; color marks focus and actual state, not activity for its own sake. Keep empty transcript geometry and placement stable when the first turn arrives. Status goes in one line plus expandable evidence, not a second panel competing with the prompt.

Windows keyboard guidance informs predictable focus; the previously grounded VS Code breadcrumb and quick-open patterns inform Files. The user named Claude as the interaction reference: take direct free-form entry and a living transcript, not its branding or permission defaults. Do not build a wizard, replace the composer with a terminal emulator, or start a multi-provider setup dialog as the normal path.

## Critique gate

Priority is **first useful keystroke**, then native-route recovery/timeline quality and Understand continuity. Independently vary file inventory, indexing and authentication; any one may be slow or fail without blocking the other two. The companion mockup illustrates proposed states, not measured startup latency or native accessibility. The spec carries the acceptance matrix and open gates.
