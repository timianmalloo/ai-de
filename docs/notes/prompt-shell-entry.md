---
id: note-prompt-shell-entry
title: "Default to the native session; disclose workbench tools on demand"
type: decision-note
status: exploratory
owner: "@timianmalloo"
phase: proposal
tags: [terminal, prompt, decision, provenance]
links:
  - { to: mockup-prompt-shell, rel: documents }
  - { to: proposal-workbench-loops, rel: relates-to }
  - { to: spec-workbench-loops-ux, rel: depends-on }
review-by: "2027-01-10"
summary: The proposed prompt entry reverses the October default for a user arriving in an active repository, without altering the notebook or native authority boundary.
---

# Decision: Give the native session the first keystroke

The terminal is the normal arrival, not a detour from a notebook. This reverses “Terminal's
retained role” in the [October proposal](../../docs/proposals/local-software-factory-v2.html).
The notebook stays useful when deliberation needs a durable document beside execution and
evidence. Making it the first surface for a one-line question puts that structure on the
shortest task. Making it only a modal preview has the opposite problem: it blocks the terminal
when the developer wants to keep working and inspect a result later.

The **Tools** disclosure is a host action, not another native keybinding. A copied line is a
value, not a link to the terminal buffer. The tool draft has a revision; a comparison captures
that revision's exact input and two route identities at Run. A route is a qualified
harness/model binding, not the current native input owner. Opening and closing a pane never
changes execution or grants authority. A real compare still needs the applicable host prepare
and confirmation from the [governed journey](../../docs/specs/workbench-loops-ux.html).

**Deferred to component design:** what makes a native line available for opt-in copying depends
on the adapter. Do not rely on an undocumented terminal-buffer read or install a global prompt
hook to make it work; typed or pasted input is sufficient. Native host focus routing, multiline
and IME handling, permission and provider qualification, and unknown-outcome recovery require
real runtime proof. The mockup does not settle those contracts or select a UI framework.

The HTML lives under `previews` because the Docs Explorer HTML catalog was already at its
100-surface cap. The Markdown hub remains graph-indexed. The previous mockup and specification
are preserved as the governed notebook reference, not revised by implication.
