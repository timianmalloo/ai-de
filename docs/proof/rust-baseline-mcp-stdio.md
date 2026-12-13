---
id: proof-rust-baseline-mcp-stdio
title: "Legacy MCP stdio discovery: source-run baseline"
type: proof-pack
status: current
owner: "@timianmalloo"
tags: [rust, windows, baseline, mcp]
links:
  - { to: proof-rust-workbench-entry, rel: relates-to }
review-by: "2027-01-11"
summary: "One Windows source-run observed the initialize reply, notification silence and five advertised tools. This is not a shipped or Rust parity result."
---

# Legacy MCP stdio discovery: source-run baseline

**Verified:** At `2026-12-11T02:16:38Z`, the existing Windows Debug build of `AiDe.Mcp.dll` answered two requests. It identified itself as `aide` version `0.1.0`, returned protocol `2024-11-05`, and advertised the five tools below. The child exited `0` in 93 ms. This was discovery without a registered session, not execution of an advertised tool.

## What ran

| Item | Observed identity |
|---|---|
| Admitted contract / checkout | `al-01M9HDN8Q3AYE44FZC5PRFY2T0` / `cf511322efa05dd11f1c04f4f5aa7f83b32584c5` |
| Legacy baseline | `beae78d18daa6632374106b8905bb4ec1575963e` |
| Entry assembly | `[REDACTED:checkout]`; SHA-256 `9c662397964dc243cc84026d9dcf7ba5ca5ffb1d714bb712a4e218b03004bfd1` |
| Adjacent `AiDe.Core.dll` | SHA-256 `312486861376516694c02fe9e771c9396e5985dc8270859c4b84879e718e116f` |
| Embedded product version, both DLLs | `1.0.0+148366dd4bd6cdbcd9f914c5448df093292ca79d` (distinct from the MCP server version) |
| Host | Private `dotnet-sdk-10.0.303\dotnet.exe`; `--list-sdks` reported `10.0.303`; host SHA-256 `ab1b71fd3dd71062e074c9fab8312081a81b7f2b3e0327c48c4d249c8d1a3135` |

`Get-FileHash` supplied the entry DLL digest. A separate Python client recomputed and asserted it immediately before and after the child ran. Git comparisons from the baseline to **each** of the embedded revision and admitted checkout returned no diff for `src`, `tests`, `global.json`, `Directory.Build.props`, `Directory.Build.rsp`, `Directory.Packages.props`, or the compared target, project, NuGet, lock and solution files. The full changed-path lists contained only `DESIGN.md`, files in `docs`, `previews` and `site`, and `tools/verify-prompt-shell.py`. `src/AiDe.Mcp/AiDe.Mcp.csproj` references `AiDe.Core`; both projects' tracked source and build inputs therefore match across the three revisions. This identifies the file tested and the matching Git inputs; it is **not** a reproducible-build attestation.

## Wire evidence and oracle

The private host launched the entry DLL with no server arguments from the neutral coordinator session directory, not from either worktree. Only `AIDE_*` variables were removed from the child environment. The client wrote these three UTF-8 JSON lines, then EOF, on redirected stdin:

```jsonl
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"w0-stdio-observer","version":"1"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
```

| Response | Independent client assertion |
|---|---|
| Integer ID `1` | JSON-RPC `2.0`, no `error`, `result.protocolVersion == "2024-11-05"`, and `result.serverInfo` exactly `{"name":"aide","version":"0.1.0"}`. |
| Notification (no ID) | Exactly two stdout lines total, both valid UTF-8 JSON replies with integer IDs `[1, 2]`, in that order. No notification reply or diagnostic appeared on stdout. |
| Integer ID `2` | JSON-RPC `2.0`, no `error`. In order, `result.tools[*].name` exactly equaled `["aide_whoami","aide_board_read","aide_board_post","aide_episode_open","aide_episode_close"]`; any missing, additional, duplicate or reordered name fails the comparison. |

Raw stdout: 3,045 bytes; SHA-256 `0261acaf9613871d7ebaed0cfdb8f31e79c32fab8afd58ed8ba00687536898a0`. This digest identifies the observation, not a schema golden. Stderr reported `aide-mcp: no session (None): This is not an AI-DE session. Open a terminal from AI-DE's Terminal menu.`

**Unverified:** shipped or installed discovery, registered-session permissions, tool invocation and writes, full tool schema goldens, and Rust or release parity (G0/G1/F8). No build, restore, native provider traffic, credential use, live workspace, or `tools/call` was needed.
