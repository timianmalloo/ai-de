---
id: proof-cli-windows-workbench
title: "Windows Rust workbench validation"
type: proof-pack
status: evidence-candidate-only
owner: "@timianmalloo"
tags: [rust, workbench, windows]
links:
  - { to: coordination-cli-completion, rel: relates-to }
  - { to: spec-rust-workbench-execution-goal, rel: relates-to }
review-by: "2027-01-11"
summary: >-
  Observations from the real Windows terminal, code and evidence readers, two on-device models, local tools and isolated data recovery.
---

# Run the Windows workbench

This development checkpoint starts with a Windows PowerShell terminal. Launch it from the checkout you intend to inspect. The terminal uses the installed PowerShell 7 under Program Files and a minimal process environment. It does not load your PowerShell profile. A session-only shortcut is installed only when unbound.

```powershell
cargo build --release --offline --locked --manifest-path rust/Cargo.toml --bins
.\rust\target\release\aide-desktop.exe
```

Use `cargo fetch --locked --manifest-path rust/Cargo.toml` first on a development machine without the required crates. The built application does not require Cargo. For direct command mode start `aide-cli.exe --workbench`.

In the new PowerShell session, type `aide` or use Alt+F12 to open Tools. Use `quit` to go back to the shell. For persistent sessions, provide separate trusted directories outside the checkout. Evidence files are read-only inputs and must already exist.

```powershell
aide --data D:\Demo\notes --entries D:\Demo\history --evidence D:\Demo\reports
```

At the workbench prompt:

```text
view source
. inspect src/AiDe.Core/Sessions
. edges latest
. graph latest
view back
view review
. trx AiDe.App.Tests.trx
view save
quit
```

Use the edge ID printed by the list in `understand source latest EDGE`. Use the printed snapshot ID instead of latest to navigate an older capture within the session. A new privacy marker blocks disclosure even for a cached capture. A saved view restores selection only. It never restores a grant. Existing work and investigation commands are in the [entry walkthrough](../../docs/coordination/rust-cli-entries.md).

## Local model comparison

The following commands are for a machine that already has the named models installed on the local Ollama runtime. `compare local` lists eligible installed models. There is no download or cloud fallback. Warm one model at a time. Wait for `status` to confirm exit before starting the next. Replace preview ID 1 with the ID printed by your session.

```text
compare local
compare warm qwen2.5-coder:7b
status
compare warm llama3.2:3b
status
compare local qwen qwen2.5-coder:7b
compare local llama llama3.2:3b
compare draft Explain this change.
compare append Identify one test that would disprove it.
compare preview qwen llama
compare grant 1 qwen
compare run 1 qwen
compare grant 1 llama
compare run 1 llama
compare status 1
```

Use `compare context PATH` before preview to select a workspace file deliberately. Inspect the exact body before granting access. Use `compare revoke 1 llama` to withdraw a pending grant and `compare stop 1 qwen` for an owned attempt. A stopped local process does not prove that a downstream server cancelled inference.

## Observations on 0e986aeb

The combined locked offline all-target suite passed **240 tests**. Two process fixtures are invoked by their parent tests. The independently invoked dated Core TRX test passed against a local scratch copy (3,123 cases, 3,122 passed and one not run). This is additional evidence outside the 240. No credentials or original workspace databases were collected.

| Test | Observed result | Limits |
|---|---|---|
| Native input | The desktop launched PowerShell before Tools. The first character echoed, correction and arithmetic worked, a resize changed the observed console width to 92, and the Unicode character λ evaluated to code point 955. | ConPTY injection, not physical typing or IME input |
| Focus | With an unfinished expression and the caret inside the line, Alt+F12 opened Tools. Source inspection and a multiline draft worked. A return and insertion produced 60 from the original expression. | The desktop requires a local workspace, trusted installed shell and interactive terminal |
| Contributions | Restoring a saved Review without evidence selected Factory and retained the saved choice. Reopening with evidence restored Review. | No public plugin ABI |
| Source | Static calls bound to the correct C# class in a two-namespace collision and to a cross-file Rust function. Graph and list used identical edge IDs. Edited files created fresh identities. | Bounded static analysis. Dynamic dispatch and unproven targets remain unbound. |
| Evidence | The hosted App TRX yielded 1,274 passed, three failed and two not run. Drill-down recovered the STA timeout and case attempt 1, originally mislabelled 246. | Counters do not establish acceptance. The reader distinguishes absent observations, missing branch metrics, ungraded evaluations and unverified proof. |
| Comparison | A cold simultaneous launch exceeded the 20-second request deadline. Both outcomes were unknown. A distinct separately authorized arithmetic prompt ran on Qwen 2.5 Coder 7B and Llama 3.2 3B after sequential loads. Both processed the same 76 bytes, with SHA-256 75e61d8e14fa8f463dad06240658dcc7a3581ac1859e609b4a4c93f2cbb2453c. | The answers were 42 and 720 for 18 + 24. Neither answer is an acceptance decision. Full provider qualification remains open. |
| Model identity | Local registry and residency digests began dae161e27b0e and a80c4f17acd5. The arithmetic run predated inclusion of the full model digest in the receipt. Fixture regressions subsequently proved the new digest field, duplicate rejection and conflict display. | A later combined launch command was blocked by execution policy. No live observation is claimed from that command. |
| MCP | Discovery matched protocol 2024-11-05 and all five advertised names. The standalone implementation tests check generation, scope, replay and denied writes across restart. Read-only calls left the inventory and bytes unchanged. | Separate opt-in local store. No implicit attachment to production tools. |
| Recovery | Fresh and upgraded v2 synthetic stores use the retained schema. Tests cover stale writers, competing processes, interrupted append, lost replies and readback of original and candidate revisions after rollback. | Closed disposable copies only. No authority transfer to a production store. |

### Terminal measurement

The test driver in `rust/packaging/qualification/measure-terminal.py` measured each condition in 30 new processes on Windows, with the OS file cache uncontrolled. Input and resize were sent through ConPTY. The desktop measurement includes the tools journey before sampling private bytes. The direct PowerShell reference does not include that journey. No relative memory claim follows.

| Metric | Direct pwsh p50 | Direct pwsh p95 | Desktop p50 | Desktop p95 |
|---|---:|---:|---:|---:|
| Prompt ready, ms | 192.46 | 200.87 | 420.85 | 443.86 |
| First echo, ms | 35.13 | 36.80 | 14.24 | 19.35 |
| Source view selection, ms | n/a | n/a | 4.73 | 6.35 |
| Process-tree private bytes | 34,496,512 | 35,237,888 | 48,197,632 | 48,914,432 |

The development MSIX measured 4,091,012 bytes. Its SHA-256 is D5BC09275BE4ED0C86C59F0A6EFCA1675DD5364C73C54535CE93E10AA723E90D. The SDK packed and unpacked five binaries, the manifest and three assets. Every payload digest matched. A signing attempt with a missing certificate stopped before signing. No production installation or trusted publisher is claimed.
