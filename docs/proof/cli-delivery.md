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

The developer package is a Windows x64 build. Keep all six executables together. Extract the archive into a trusted directory. Open PowerShell 7.2 or later in the repository you intend to inspect. Replace the example path with the location of the extracted workbench folder.

```powershell
& 'C:\Tools\workbench\aide-desktop.exe'
```

PowerShell owns the first input. Use **Alt+F12** when available to enter Tools without submitting your current line. `quit` returns to the original line and cursor. The explicit fallback is `aide`. To keep working in the shell while Tools runs, type `aide-tools --side`. For a developer shell, machine-wide Git, Node and .NET are available when the validated installs exist. `aide-dev` opts into discovery of your Rust toolchain for this session only. The isolated shell does not inherit personal profiles or Cargo credentials. Tools and comparison keep their own restricted environments.

## Run the isolated exercise

In the extracted Windows x64 portable folder, run the following in PowerShell 7.2 or later. The exercise uses the adjacent trusted binaries and makes a fresh directory in your Windows temporary folder. It does not need a provider, network connection or legacy store.

```powershell
.\Start-WorkbenchExercise.ps1
```

For an automated local check, run `.\Start-WorkbenchExercise.ps1 -Validate`. It executes the 15 keyboard commands and reopens the saved review assignment and notebook in a second process. `-PrepareOnly` creates the fixture without starting the CLI.

The exercise prints the keyboard commands and a path for reopening your session. Try `understand inspect` and `understand source latest e1`. Expect a Rust call to `increment` in the two-file example. With `review evidence demo worthiness worth`, look for a failed test followed by a passing retry and a missing overflow consideration. With `review evidence demo readiness pr`, check why judgment is still required. All reports in this exercise are synthetic. The workbench keeps separate historical state for each run.

## Work on your own repository

Type `aide` in the hosted shell for temporary notebook and investigation history. The session survives a return to PowerShell and another visit to Tools. **Exiting the desktop removes its temporary history.** Inline and side sessions have separate stores. To retain history across restarts, set `--entries DIR` explicitly. Use `--data DIR` for notes and layout. Passing `--data` alone disables the temporary notebook store. Pass both `--data` and `--entries` for persistence. The direct CLI still requires `--entries` for saved work.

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

### Author, navigate and review

| Task | Keys and expected result |
|---|---|
| Start a governed work item | Use `work open ID`, then `intent template`. Fill the notebook fields, save, and use `intent prepare`. The checklist keeps unmet conditions visible. Preparing sends nothing. |
| Edit a notebook | Use `notebook view rich` or `notebook view source`, `notebook outline`, `notebook goto LINE:COL`, `notebook fold LINE`, and `notebook search "text"`. Addresses are one-based. |
| Replace text | Use `notebook preview "old" "new"` or `notebook ranges 1:1..1:4 2:1..2:4 \| "new"`. Inspect the byte ranges before `notebook apply NUMBER`. End positions are exclusive. One `notebook undo` restores the prior document and caret. It cannot undo a dispatched action. |
| Paste multiple lines | `notebook paste text` explicitly reads Unicode text in an interactive Windows terminal. Review the plain-text preview and apply it by number. Other clipboard formats remain in the original clipboard. Avoid pasting multiline commands directly into a command prompt. |
| Complete a reference | After `understand inspect PATH`, use `suggest find QUERY`, `suggest inspect N`, then `suggest insert N` or `suggest dismiss`. Missing symbols and multiple sources remain explicit. |
| Select input | Save first. Use `notebook prepare section LINE` for a heading or code block, or `notebook prepare range FROM TO` for an exact selection. Links are literal text. Select files separately with `compare context PATH`. |
| Return to work | Use `context pin REV BASELINE COMPARISON` with a dash for each absent optional value. After `investigate open ID`, use `back`. A pin never restores a grant. A historical operator association cannot prove origin. |
| Preserve findings | Use `inquiry help` for questions, source citations, findings, challenges and bounded conclusions. With a work item active, `inquiry attach INVESTIGATION FINDING` adds selected evidence without changing intent. |
| Review a packet | `review evidence BASELINE packet REPORT` opens it without creating work. With a journey active, `review assign ID BASELINE REPORT` creates a separate work item. Reopen it and use `review assignment` to check for a changed packet. |
| Organize views | `view help` covers focus, order, rows, visibility, pinning and layout restoration. A Source pin needs its matching capture in the session. `terminal open [PATH]` opens an independent PowerShell console. `terminal hide` hides the status card only. `terminal close confirm` ends that shell. |
| Keep a historical copy | `retention help` lists export, inspect and clear. An export is an entry snapshot. Notebook revisions and the attempt journal are excluded. Only an unchanged export owned by the current session can be cleared. |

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

Use `compare follow PREVIEW` for a bounded update without background scrolling. A queued follow-up (`compare queue PREVIEW ROUTE`) must wait for its parent to end. An explicit retry (`compare retry PREVIEW ROUTE`) is a separate preparation of the live input. Review possible prior effects. Both require a fresh grant and an explicit run. Local routes do not support steering.

`profiles list` inventories Claude Code, Codex, Copilot, Muse Code, Grok Build and Antigravity. Select a listed candidate with `profiles select FAMILY CANDIDATE`. Use `profiles check` for the supported local observations. `profiles check-native` explains when a vendor status command could contact the service or update a native cache. Only `profiles check-native --allow-network` requests that separate check. A timed-out check remains supervised. Normal exit waits for the native process and may be delayed indefinitely if it hangs. Installation and sign-in do not prove entitlement to a particular model. No write approval or automatic native dispatch follows.

For coordination, `coord leader` and `coord status SESSION` show recorded authority, presence and progress separately. The inspector describes which system owns an action. It cannot create leadership or issue a Stop on behalf of another owner.

### Review and decisions

Use `review evidence trx FILE` for an explicitly selected TRX. Append the case ID for its attempts and assertion. For versioned evidence use `review evidence help` to inspect the manifest contract. Select tests, coverage, evals and proofs independently. Acknowledgments and model output do not establish verification. The following preview requires a current manifest named b1.json and Work 1.

```text
disposition preview 1 b1 HOLD missing test | collect report
disposition cancel
disposition list 1
```

Only use `disposition confirm` when you intend to record the decision. Confirmation requires an interactive Windows terminal and a current basis. Hold and Defer retain scoped actor and reason fingerprints. Neither resolves missing mandatory proof. Keep credentials out of all inputs.

The isolated `local-review-v1` policy covers a declared decision about an evidence gap. Use `disposition help` and `disposition decision-template BASELINE GAP` for the exact notebook fields. Recording and accepting that decision require distinct interactive confirmations. The implementation remains unaccepted, the evidence gap remains open, and no remote approval, merge or release occurs.

`review evidence BASELINE drift REPORT`, `risks REPORT` and `summary REPORT` use the same evidence command prefix. They distinguish producer mappings, omissions, literal differences and historical assessments. A matching test ID alone cannot establish that an assertion ran. Assertion traces require the matching producer, invocation, test, source, environment and window.

### Services and recovery

- `mcp tools` reads the five-tool inventory. Use `mcp help` for attachment to an explicitly initialized isolated MCP store. The CLI adapter is read-only. Standalone write mode requires separate explicit authority.
- `daemon help` describes the authenticated endpoint, status, exact notebook and receipt readbacks. The daemon operates on a disposable recovery copy. Its command receipt and revision share one transaction.
- Use `aide-recover.exe --help` and `aide-daemon.exe --help` for supported commands. The copy workflow accepts closed synthetic v2 stores under a private temporary root. It protects the original and fences writes after rollback. Never treat the recovery token as authentication.

## Rebuild the portable workbench

From the repository root, install the Rust target `x86_64-pc-windows-msvc` and fetch the locked dependencies once. Then run the offline validation.

```powershell
rustup target add x86_64-pc-windows-msvc
cargo fetch --locked --manifest-path rust/Cargo.toml
$receipt = & .\rust\packaging\validate-cli.ps1
$receipt.Archive
$receipt.ArchiveSHA256
$receipt.Exercise
```

The command builds six binaries for Windows x64 and checks Cargo actual artifact paths. It packages the exercise and both guide formats, checks every extracted byte, rejects modified copies, and tests the default and automated startup paths. Use the new archive path returned by the command. For a cross-check against the development MSIX, run `.\rust\packaging\qualification\Test-WorkbenchBuild.ps1` on a host with the Windows SDK.

## Earlier Windows x64 developer build · 16 December 2026

This is an unsigned local validation build. Keep the six executables together. No live transfer, remote approval, automatic model dispatch or installer registration is part of this exercise. The portable folder adds the guide and the synthetic exercise script to the executable payload.

| Observation | Result |
|---|---|
| Source identity | Git Rust tree `677f11e4b80d8cbdeba8657025757218c60aa469` |
| CLI SHA-256 | `339D6079B542BDE7E60E6614CB3C084FD1EB03FDFB5C5BE959AE518E5454C6CE` |
| Development MSIX | 7,907,337 bytes · `FA242FF3365C10D0C0878BC7A3D96415B768A7EB1A165D7A4D5BFF8F95CA8013` |
| Offline synthetic exercise | All 15 commands passed. One bound Rust caller. Failed-first retry retained. The overflow consideration remained uncovered. |
| On-device routes | Qwen 2.5 Coder 7B and Llama 3.2 3B reported identical effective input SHA-256 and 70 bytes each. Both slots reopened as completed on revision 2. |
| Profile recovery | Seven installation candidates across six targets. Selecting a missing replacement cleared the old destination. The next check required a new selection. A timed-out native probe keeps running under supervision and can delay normal exit. |
| Recovery | Mixed v2/v3 reads, v3 notebook creation and revision save on isolated upgraded copies, restart replay and original-reader rollback. The closed-store fixture replayed sequence 10 without another effect. |
| Development install | MakeAppx unpack, portable upgrade, rollback, tamper rejection and removal passed. The publisher check rejected this unsigned package for production. |
| Remaining requirements | Trusted signing, clean-machine rehearsal, approved live handoff, broader provider qualification, representative paired evaluation and remaining physical Windows input and display tests. |

The final locked, offline Cargo run passed **466 tests** with zero failures. Of seven ignored entries, six are process helpers exercised by parent tests. The separate 3,123-case historical Core capture check passed. Formatting passed and Clippy completed with warnings. The Windows reference suite had one intermittent Open Log focus failure on an earlier run. The isolated App suite and fresh integration App run both passed all 1,275 executed cases, with four skipped.

The source measurement used an isolated export of `src` on Windows 11 Pro build 26300, Intel Core Ultra 9 275HX, 24 logical processors and 127.4 GiB visible RAM. Thirty independent visits gave the same snapshot, 350 parsed of 375 captured files, 2,401 bound calls, 14,085 unbound calls and 27 omissions. Each editor visit verified the exact saved hash after a Unicode insertion into a 100,000-character notebook. Handler times include buffered rendering and exclude terminal paint and transport. The terminal measurements used 30 new ConPTY sessions. OS caches were uncontrolled.

| Measurement | p50 ms | p95 ms |
|---|---:|---:|
| Desktop ready | 421.37 | 437.07 |
| Native echo | 8.10 | 10.32 |
| Tool focus | 6.22 | 6.37 |
| Initial source handler | 805.12 | 1,061.33 |
| Recapture | 804.92 | 1,129.30 |
| Source filter | 15.20 | 22.49 |
| Graph filter | 14.83 | 24.06 |
| Notebook insert | 4.57 | 6.57 |
| Notebook save | 7.44 | 11.07 |

These hashes identify that particular build. Rebuilds can differ. Use `retention status` to inspect local copies.

## Earlier Windows qualification at 09bf374e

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
