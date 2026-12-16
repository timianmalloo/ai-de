---
id: coordination-rust-port-laptop-handoff
title: "Rust workbench: laptop handoff"
type: doc
status: current
owner: "@timianmalloo"
tags: [rust-port, coordination, qualification]
links:
  - { to: coordination-rust-port-resume, rel: relates-to }
  - { to: spec-rust-workbench-execution-goal, rel: relates-to }
review-by: "2027-01-11"
summary: "Resume the retained Rust port on an interactive Windows host without bypassing qualification."
---

# Rust workbench: laptop handoff

Start on `handoff/rust-port-w0-w5`. The branch carries the retained Rust
workspace, the programme, and the [resumption plan](rust-port-resume.md) with
the wave checkpoint. `handoff/rust-port-w0` is the separate W0 reference. It
does not carry the mixed Rust implementation. Neither branch is the formal
conductor join, a release candidate, or authorization to launch, write,
acquire, sign, or publish a release.

```powershell
git fetch origin refs/heads/handoff/rust-port-w0-w5:refs/remotes/origin/handoff/rust-port-w0-w5 refs/heads/handoff/rust-port-w0:refs/remotes/origin/handoff/rust-port-w0
git switch --create handoff/rust-port-w0-w5 --track origin/handoff/rust-port-w0-w5
```

The public branches are snapshots rebuilt from the published `spec/rust-port`
base. Historical commit IDs in the plan identify the original evidence, not
commits that these branches promise to make fetchable. The two branches carry
the same pinned W0 census Markdown. The source behind the headless Rust
checkpoint is retained under `rust/`. Raw session logs, the machine-bound
seal, private evidence and abandoned scratch lanes are not part of this
handoff. The original audit history stays local; the public snapshot records
the publication separately.

| Wave | Carry forward | Still open |
| --- | --- | --- |
| W0 | Independent census and discovery reference, separate from Rust implementation. | Run the configured real-input recount and the normal integration, not a substitute. |
| W1 | Headless startup refusal and R217 design review. Zero-argument product startup still refuses native launch. | Name the launch-policy owner and guest namespace custodian. Admit a production issuer/consumer and a disposable, qualified Windows guest with independent input and teardown observation. A desktop login alone is not that approval. |
| W2 | Offline assurance and selected historical Review projection. | Prove writer exclusion through commit and recovery, and use a separately admitted replay/disclosure fixture. Do not open the held fixture. |
| W3 | Offline protocol evidence from injected bytes and a cooperative clock. | Name accountable intake and quarantine operators; secure bounded intake approval, then prove real Stop acknowledgment and watcher behavior. |
| W4 | Offline exports, selected-slot red/green, and refusal without fallback. | Run the native F7/G2 journey with accepted W1–W3 producer receipts. |
| W5 | Unsigned archive and recovery readback only. | Obtain signer authority and G2, then demonstrate install, performance and bidirectional recovery on one exact signed candidate. |

Work in parallel where those dependencies permit. Use GPT-6.2 Astra at High
with long context for the Owner, GPT-6.2 Sol at High with long context for the
Coordinator, and GPT/MAI workers, preferring MAI Code 2 for implementation.
Reopen only the lane whose missing prerequisite has actually been provided.
The portable branch does not close G0–G3 or imply an ETA for external approvals.
