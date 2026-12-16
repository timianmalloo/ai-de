---
id: qualification-legacy-peers
title: Pinned original C# interoperability fixtures
type: proof
status: in-review
owner: "@timianmalloo"
tags: [ipc, rust, qualification]
links:
  - { to: coordination-cli-interop, rel: implements }
review-by: "2027-01-11"
summary: Original C# peer builds, bounded private pipe tests, and closed-copy recovery readback. Mixed-process IPC remains an integration obligation.
---

Contract: peers W0, WI-0, T2, zero spawns. Authored files are confined to this directory. No product dependency or tracked fixture project is added. Primary owns audit, graph, integration, independent review, and delivery to the requested primary checkout.

Surface list: pinned Git archive → original Core assembly → fixture launcher → genuine IpcClient/DaemonEndpoint/IpcServer → JSON receipts; original NotebookService → closed legacy.db → Rust recovery.db → separately copied original C# reader. No product model or wire implementation changes.

Plan: export and build → same-major characterization → mixed matrix when the adapter exists. Recovery characterization is independent of IPC. Stdlib subprocess/zip/hash helpers and existing Core operations are reused. Processes have timeouts and are killed/reaped at the join. Retries: none. Variant: two pinned majors and finite read-operation sets. Oracle: actual response payloads, server PID refusal, and retained notebook revision after rollback.

Pins are independent of schema versions:

| Wire | Schema | Original commit |
|---|---|---|
| 2 | 1 | f137c20e8b0840ead702005b0ebbf6f258f7f779 |
| 3 | 2 | beae78d18daa6632374106b8905bb4ec1575963e |

Run from the assigned checkout with installed .NET 10.0.303. The script uses `git archive --format=zip -o TEMP/vMAJOR.zip PIN`, extracts into TEMP, and builds `TEMP/vMAJOR/peer/Peer.csproj -c Release --nologo -p:TreatWarningsAsErrors=false`. It leaves all exported original source unchanged. `hashes-vMAJOR.json` pins the built original AiDe.Core.dll, fixture, and managed dependencies by SHA-256. Build logs retain compiler results. Qualification does not assert original analyzer acceptance.

```powershell
python rust/packaging/qualification/legacy-peers/test_runner.py
python rust/packaging/qualification/legacy-peers/runner.py
python rust/packaging/qualification/legacy-peers/runner.py --rust-daemon ABSOLUTE_TRUSTED_AIDE_DAEMON_EXE --rust-recover ABSOLUTE_TRUSTED_AIDE_RECOVER_EXE
```

The optional mixed matrix first seeds and imports a closed original schema-2 fixture to admit recovery.db. It starts C# first and calls `legacy-client MAJOR PIPE_NAME SERVER_PID WORKSPACE_PATH OPERATION [JSON_PAYLOAD]`; it then starts `legacy-serve ROOT WORKSPACE_PATH ENDPOINT` and invokes the original C# client. ENDPOINT excludes the `aide-legacy-qa-` prefix. Rust readiness accepts its observed JSON PID/versions receipt; C# emits ready/PID. The private root is created directly under system temp. The exact PID is checked on the actual original C# client connection before opening. Original ACLs and endpoint authorization remain in force. Each suite opens once and invokes ping, epoch and describe sequentially. Responses must report `ok: true`; a successful open alone never passes the suite. V3 also characterizes absent notebook and attempt reads. V2 has no invented notebook or attempt operation. Full mutation and operation parity is not claimed.

Manual launcher grammar (all arguments are separate process arguments):

```text
dotnet TEMP/vMAJOR/peer/bin/Release/net10.0/Peer.dll serve aide-legacy-qa-SUFFIX OWNED_ROOT
dotnet TEMP/vMAJOR/peer/bin/Release/net10.0/Peer.dll client aide-legacy-qa-SUFFIX SERVER_PID WORKSPACE_PATH OPERATION [JSON_PAYLOAD]
```

The server root must carry `peer-owned`; only tests create this marker. Workspace identity uses original `IpcPipeName.ForWorkspace`. Only isolated pipe names are admitted. Ready output is flushed JSON containing ready and PID. Handshake payloads are never printed. The client allows only ping, epoch, describe, notebook.revision.latest and attempt.read. V3 fixture mutations are overridden with `peer.read_only`; no fallback is performed. These launchers are test tools, not production admission tools.

Closed schema-2 fixture and cross-store run:

```powershell
cargo test --manifest-path rust/Cargo.toml --locked --offline -p aide-desktop --test daemon
python rust/packaging/qualification/legacy-peers/cross_store.py --peer TEMP/v3/peer/bin/Release/net10.0/Peer.dll --recover ABSOLUTE_TRUSTED_AIDE_RECOVER_EXE
```

`cross_store.py` creates a fresh owned aide-recovery-* root and uses original NotebookService and StoreWriter to write notebook `peer-notebook`, revision 1, body `original peer revision`, and a synthetic workspace-bound receipt. After process exit, legacy.db has no sidecars. `fixture.json` records the original absolute ASCII workspace identity and expected original revision. Rust import/upgrade/append/read/rollback commands operate on recovery.db. The next body is `candidate peer revision`, revision 2. Fence tokens are retained in memory and omitted from saved Rust receipts. The original C# reader opens a separate closed copy and must return revision 2, parent 1, and the exact candidate body after rollback. Its open may advance that separate copy's epoch; it never opens recovery.db. No registration, production store, credential, or production pipe is used.

Actual receipts, 2026-12-16 UTC (Verified):

| Check | Result | Temporary output basename |
|---|---|---|
| Admission test red before implementation | FileNotFoundError, then 1 test passed | tool transcript |
| Original v2/v3 builds and three sequential reads each | 0 build warnings/errors; all six reads ok | aide-recovery-peers-cc20ff1ed5694fedaf1c8680b876a5eb |
| Exact server PID mismatch | Both majors refused PID 0 | wrong-pid-v2.json / wrong-pid-v3.json |
| V3 absent notebook / attempt | Explicit null revision / receipt | same-v3-notebook.revision.latest.json / same-v3-attempt.read.json |
| Real offline Cargo daemon suite | 10 passed, 0 failed; 5.39 s test runtime | tool transcript |
| Original C# → Rust copy → original C# | Revision 2, parent 1, expected body retained after rollback | aide-recovery-cross-0cd8e718a4ee47d5a209266f62d1e2c5 |

Committed assembly hashes and same-major responses are sibling JSON files. Temporary directories are directly under the current user's system temp; use these basenames to locate full compiler, server, PID and payload receipts. Command examples use placeholders to avoid committing private paths or tokens.

Gaps (Flagged): mixed IPC was not executed because legacy adapter commands were absent during qualification. Run the supplied optional matrix against the integrated Rust binary. V3 mixed notebook/attempt reads need separate integration calls with the documented client grammar. Schema-1 recovery is not claimed; schema-2 recovery is independent of wire-2 IPC. Live authority, release, signing, production cutover and full operation support are out of scope. Independent Test Architect/security review remains for primary; this author does not clear those vetoes. No docs/proof artifact was authored outside the assigned path; primary must link these receipts into its integration Proof Pack and capture episode evidence. Doctor exited 1: two derived artifacts owed, 859 historical untyped requests, no lease overlap; derived regeneration is primary-owned.

Plan versus actual: both pinned peer builds and same-major suites completed; cross-store readback also completed without waiting on other actors. Mixed IPC remains deferred at the adapter seam. The exact-connection PID check replaced a separate preflight probe to remove a replacement race before handshake. Its control is the real wrong-PID refusal in both original clients. Registry/lesson changes remain primary-owned; this report carries that class/control for integration.

Correction, class → sweep → derive → prevent: generic temporary-name generators may emit characters forbidden by a downstream admission grammar. An actual rerun failed on an underscore-bearing suffix before launching a peer. The sweep found both runner and cross-store roots used that generator. Both now construct exclusive directories with hexadecimal UUID suffixes, and the boundary check asserts the root-name grammar. The final same-major and cross-store runs above exercised the corrected constructors. Primary must record this class in its lesson register; this track does not own that register. The first attempted offline Cargo command targeted absent `legacy_ipc` and exited 1; the existing daemon target was then run without masking the failure. It does not substitute for mixed IPC verification.
