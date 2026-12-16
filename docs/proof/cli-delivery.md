---
id: proof-cli-delivery
title: "Rust CLI++ Windows developer guide and acceptance results"
type: proof-pack
status: evidence-candidate-only
owner: "@timianmalloo"
tags: [rust, workbench, windows, cli]
links:
  - { to: spec-rust-workbench-execution-goal, rel: relates-to }
  - { to: coordination-cli-live, rel: relates-to }
  - { to: coordination-cli-activity, rel: relates-to }
  - { to: proof-cli-windows-workbench, rel: relates-to }
review-by: "2027-01-11"
summary: >-
  Launch and test the native terminal, work history, source and evidence views, on-device comparison and offline development installer.
---

# Start in your working directory

The developer package is a Windows x64 build. Keep all six executables together. From the checkout, launch the desktop from an interactive Windows terminal with PowerShell 7 installed under Program Files.

```powershell
.\rust\target\release\aide-desktop.exe
```

PowerShell owns the first input. Use **Alt+F12** when available to enter Tools without submitting your current line. `quit` returns to the original line and cursor. The explicit fallback is `aide`. To keep working in the shell while Tools runs, type `aide-tools --side`. For a developer shell, machine-wide Git, Node and .NET are available when the validated installs exist. `aide-dev` opts into discovery of your Rust toolchain for this session only. The isolated shell does not inherit personal profiles or Cargo credentials. Tools and comparison keep their own restricted environments.

For persistence, choose two separate directories outside your checkout. The paths below are examples. Do not use your legacy database, a credential folder or an overlapping pair. Use only trusted local directories. The evidence root should contain reports you want to read.

```powershell
aide --data D:\Demo\notes --entries D:\Demo\work --evidence D:\Demo\reports
```

An equivalent direct entry point is `aide-cli.exe --workbench` with the same optional flags. Keep a closed backup before opening a prior development store. Older clients can refuse the newer event types. There is no silent data conversion.

## Try a complete local journey

Use fresh IDs in an empty history. The numbers in this example assume no previous events. A saved revision or preview returns the actual sequence to use, which can differ in a populated store.

```text
work new 1 Trace startup | Prove the selected source
work open 1
notebook new 1
notebook line Investigate the reader.
notebook line Report the first unsupported case.
notebook save
notebook show
notebook prepare
investigate new 3 Why was a relationship omitted?
investigate open 3
back
view source
. inspect src/AiDe.Core/Sessions
. edges latest
. graph latest
view back
watch status
```

Use `understand source latest EDGE` with a returned edge. Explicit IDs pin an earlier capture. After an edit, the workbench drains notifications at the next command boundary. Use `understand refresh` to recapture. Notifications never send a prompt. The manual `changes` command is an independent comparison against the last good scan. Unsupported bindings are reported as omissions.

Notebook save and prepare are distinct actions. Save records a version with its owner, parent and digest. Prepare copies the selected body into a draft. Neither command grants permission to run. Open an exact version using `notebook open 1 2`. Use `notebook branch` to fork a past revision explicitly.

### Compare on-device models

Run `compare local` to see available Ollama models. The installed validation machine had the following pair. No model download is performed. During a cold start load each model separately using `compare warm MODEL`, then check `status` until the child exits successfully. Replace PREVIEW with the number printed by preview.

```text
compare local code qwen2.5-coder:7b
compare local general llama3.2:3b
compare draft Return the uppercase version of the word workbench.
compare preview code general
compare grant PREVIEW code
compare run PREVIEW code
compare grant PREVIEW general
compare run PREVIEW general
compare status PREVIEW
review runs PREVIEW
```

Inspect the preview before each grant. Only attach a file deliberately with `compare context PATH`. An attempt can be stopped by `compare stop PREVIEW ROUTE`. Revoking an unused grant does not undo a delivered effect. An interrupted delivery can remain unknown. After restart, context-free history retains measurements and match indicators. No grant or executable process is restored. History involving attachments is withheld when their access cannot be rechecked. Raw content and model identifiers are not stored in the attempt journal.

### Review and decisions

Use `review evidence trx FILE` for an explicitly selected TRX. Append the case ID for its attempts and assertion. For versioned evidence use `review evidence help` to inspect the manifest contract. Select tests, coverage, evals and proofs independently. Acknowledgments and model output do not establish verification. The following preview requires a current manifest named b1.json and Work 1.

```text
disposition preview 1 b1 HOLD missing test | collect report
disposition cancel
disposition list 1
```

Only use `disposition confirm` when you intend to record the decision. Confirmation requires an interactive Windows terminal and a current basis. Hold and Defer retain scoped actor and reason fingerprints. Neither resolves missing mandatory proof. Keep credentials out of all inputs.

### Services and recovery

- `mcp tools` reads the five-tool inventory. Use `mcp help` for attachment to an explicitly initialized isolated MCP store. The CLI adapter is read-only. Standalone write mode requires separate explicit authority.
- `daemon help` describes the authenticated endpoint, status, exact notebook and receipt readbacks. The daemon operates on a disposable recovery copy. Its command receipt and revision share one transaction.
- Use `aide-recover.exe --help` and `aide-daemon.exe --help` for supported commands. The copy workflow accepts closed synthetic v2 stores under a private temporary root. It protects the original and fences writes after rollback. Never treat the recovery token as authentication.

## Windows evidence

Candidate `09bf374e28e4f94b40b9478199e18baf1010070b` has Rust tree `593221857b712200226c9d8143330d06c6df83ad`. The all-target offline suite passed 317 cases. Three OS-process helpers ran through parent tests. A fourth opt-in test, the dated 3,123-case Core receipt, passed separately. No write, selection or approval was inferred from a displayed label.

| Surface | Observation |
|---|---|
| Terminal | 30 new ConPTY processes all echoed the first character, accepted backspace, evaluated Unicode, observed a resize, opened Source, edited a multiline draft and preserved the unfinished native line and interior caret. |
| Source | 350 of 375 files parsed, 2,401 calls bound, 14,085 unbound and 27 reported omissions on an isolated export of src. The selected C# reference resolved to the same declaration across graph, list and recapture. Python, Rust, C#, TypeScript/TSX and XAML are scoped extractors. A NUL in the legacy C# input remains a syntax omission. |
| Comparison | Two distinct models on the local Ollama service processed exactly 89 bytes apiece on the activity build. The receiver reports matched input and weight digests. The observed process durations were 349 ms and 731 ms. Reopening recorded both completions and rejected use of the old preview. Both model responses included WORKBENCH but differed in formatting and extra text. |
| Authority | A real terminal recorded a Hold on a disposable item. Another process reopened it with acceptance blocked. Piped confirmation refused. A change in a protected ancestor blocked Files, search, snapshot reads, changes and MCP attachment. |
| Recovery | Command.get and retry returned the original receipt after interruption. Offline rollback retained candidate-era notebook revisions. Daemon requests from the wrong workspace, process or epoch were refused. Genuine foreign-account and remote-host verification remain open. |
| Packaging | Built and unpacked six executables and verified XML, aliases, payload and hash. A fresh portable installation completed the shell and Tools journey and was then removed. Another run proved upgrade, rollback, modified-file refusal, locked-file preservation and rejection of occupied directories. |

### Timings

The terminal and source tests each used 30 observations on Windows. The terminal ran in ConPTY starting at 120 by 30 cells, then resized to 92 by 33. The OS cache was not controlled. Source used an export of the exact committed src directory. An earlier live-checkout measurement was withheld because the snapshot did not stay constant during the build.

| Measurement | p50 | p95 |
|---|---:|---:|
| Native PowerShell prompt, ms | 429.11 | 458.37 |
| First character echo, ms | 9.60 | 11.44 |
| Source tool selection, ms | 6.33 | 7.69 |
| Total private bytes of host and children | 48,529,408 | 49,049,600 |
| Initial source handler, ms | 804.61 | 886.57 |
| Source recapture handler, ms | 800.28 | 855.75 |
| Source filter handler, ms | 14.95 | 17.41 |
| Graph handler, ms | 14.76 | 17.90 |
| 100k draft replacement handler, ms | 0.045 | 0.064 |
| Append after 100k characters, ms | 0.051 | 0.082 |

Handler durations exclude startup, console paint and input transport. These controls do not prove interactive editing latency on every host, native IME composition or a clean-machine release.

### Reproduce

```powershell
cargo fetch --locked --manifest-path rust/Cargo.toml
cargo test --offline --locked --workspace --all-targets --manifest-path rust/Cargo.toml
$receipt = & .\rust\packaging\New-WorkbenchPackage.ps1 -Development
$receipt | Format-List
$pin = Join-Path (Split-Path $receipt.Package) 'receipt.json'
.\rust\packaging\qualification\Test-Publisher.ps1 -DevelopmentReceipt $pin
```

The development MSIX was 6,068,923 bytes, SHA-256 `5361F0B78D809F73C37D6B662E9CD47A8385C40D1F021241255EE276E425D576`. The corresponding portable ZIP has SHA-256 `35EB41796185CD7FF5AE9D5CB0DCC8F7638205099C174D0910D24A624DDEBA87`. These hashes identify the local build only. The publisher verifier rejects it for production. An approved publisher identity, trusted signature, clean offline installation, user-authorized workspace cutover and broader release decision remain outstanding.
