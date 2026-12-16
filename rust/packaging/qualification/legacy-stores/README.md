---
id: qualification-w5-legacy-stores
title: "W5 closed-copy store qualification"
type: doc
status: in-review
owner: "@timianmalloo"
tags: [rust, sqlite, qualification]
links:
  - { to: coordination-cli-interop, rel: implements }
review-by: "2027-01-11"
summary: "Build the original C# store libraries and compare closed synthetic stores across Rust recovery and original C# readback."
---

# W5 closed-copy store qualification

## Generate a fixture for peers

From the repository root on Windows with Python 3.12 or later, .NET SDK 10.0.303 and the pinned projects' NuGet packages already cached:

```powershell
python rust/packaging/qualification/legacy-stores/qualify.py fixture
```

The command prints one JSON object for local consumers. Its `root` is a fresh directory named `aide-recovery-*` directly under the Windows temporary directory. `root/legacy.db` is the closed schema-2 database. `workspace_path` is the original absolute ASCII identity used to derive `workspace_id`. Pass it exactly as returned. That path is an identity string for this rehearsal and is intentionally absent on disk. The database has no SQLite sidecars. The fixture's SHA-256 covers the returned database bytes. Remove the disposable root after its last reader exits.

The fixture is produced from a schema-1 store created by the wire-2 C# pin and migrated by the wire-3 C# pin. Both can be built from local Git objects when packaged historical binaries are unavailable. The generator exports only the pinned Core closure and its build files. It creates the fixture projects in temp, restores from the local NuGet cache against an empty source, and hashes each original `AiDe.Core.dll` loaded by the fixture. Each run gets its own workspace identity and timestamps.

| Fixture field | Value |
|---|---|
| Notebook identity and head | `w5-notebook`, revision 2 |
| Revision 1 | Sequence 2. Parent and body hash are null after the original migration. The body includes a blank line and non-ASCII text. |
| Revision 2 | Sequence 6. Parent is 1 and body hash is recorded. |
| Unresolved attempt | `w5-pending`, revision 1, sequence 3. Route and outcome are unrecorded. |
| Observed attempt | `w5-observed`, revision 2, sequence 7, route `pty`. Outcomes are `DeliveryUnknown` then `PtyWriteAccepted`. |
| Notebook owner | Unrecorded. The original C# migration marks this notebook as legacy. |

Use a separate fresh root per consumer and wait for the fixture process to exit before opening the database. For the wire-3 adapter, the read payloads are `{"notebookId":"w5-notebook"}` for `notebook.revision.latest` and `{"dispatchKey":"w5-pending"}` for `attempt.read`. Both operations are absent from the wire-2 pin. Wire numbers describe the IPC contracts. Store numbers describe SQLite schemas.

## Run the closed-copy comparison

With the local Rust 1.98 toolchain and cached Cargo dependencies:

```powershell
python rust/packaging/qualification/legacy-stores/qualify.py qualify
cargo test --manifest-path rust/Cargo.toml --locked --offline -p aide-desktop --test recovery --test daemon
```

The runner checks the original schema-1 receipt, runs the original C# migration and verifies the result with the schema-2 C# reader. It builds Rust offline, imports the closed input, reads the notebook and export, checks that the original C# head oracle rejects the pre-append copy, upgrades, appends and retries revision 3, rolls back, and reads the new head with the original C# API on a separate closed copy. The candidate append receipt, Rust export, and original C# readback agree on the committed sequence. The v1 daemon then reads revision 1 and the latest revision over a private pipe using the PID from its ready line. The runner prints a scrubbed receipt and removes its temporary root.

Original `WorkspaceStore.Open` advances the C# core epoch, so every original readback opens a separate disposable database. The schema-1 API exposes the dispatch receipt. Its revision and scope check uses independent read-only SQLite because the pin has no public notebook revision reader. All fixture writes use the original C# APIs. Every cross-store comparison uses the C# public record APIs.

### Recorded arguments

```text
git archive --format=tar -o <ARCHIVE> <PIN> -- global.json Directory.Build.props src/AiDe.Core [Directory.Build.rsp Directory.Packages.props]
dotnet --version
dotnet restore <FIXTURE_PROJECT> --source <EMPTY_SOURCE> --configfile <OFFLINE_CONFIG> -p:NuGetAudit=false -nodeReuse:false
dotnet build <FIXTURE_PROJECT> -c Release --no-restore -nodeReuse:false -p:PathMap=<EXPORTED_SOURCE>=/_/
dotnet <FIXTURE_DLL> seed schema1.db <WORKSPACE_PATH>
dotnet <FIXTURE_DLL> migrate legacy.db <WORKSPACE_PATH>
dotnet <FIXTURE_DLL> read <CLOSED_COPY_LEAF> <WORKSPACE_PATH>
cargo build --manifest-path rust/Cargo.toml --locked --offline -p aide-desktop --bin aide-recover --bin aide-daemon --target-dir <TARGET>
aide-recover import <ROOT> <WRONG_WORKSPACE_PATH>
aide-recover import <ROOT> <WORKSPACE_PATH>
aide-recover read <ROOT> <WORKSPACE_PATH> w5-notebook
aide-recover export <ROOT> <WORKSPACE_PATH>
aide-recover upgrade <ROOT> <WORKSPACE_PATH> <FENCE>
aide-recover append <ROOT> <WORKSPACE_PATH> <FENCE> w5-notebook 3 < <SYNTHETIC_UTF8>
aide-recover rollback <ROOT> <WORKSPACE_PATH> <FENCE>
aide-recover append <ROOT> <WORKSPACE_PATH> <OLD_OR_RECOVERED_FENCE> w5-notebook 4 < <SYNTHETIC_UTF8>
aide-daemon serve <ROOT> <WORKSPACE_PATH> <RANDOM_ENDPOINT>
aide-daemon client <RANDOM_ENDPOINT> <READY_PID> <WORKSPACE_PATH> notebook.open w5-notebook 1|latest
```

## Observed receipts

Windows, Rust 1.98.1, .NET SDK 10.0.303. Source baseline `e6089418`.

| Original pin | Wire / schema | Observed SHA-256 of `AiDe.Core.dll` |
|---|---|---|
| `f137c20e8b0840ead702005b0ebbf6f258f7f779` | 2 / 1 | `d0b0784eca6eb69e9121a311708a3403880608e7f6f8090fc6045ce71d568974` |
| `beae78d18daa6632374106b8905bb4ec1575963e` | 3 / 2 | `335b492cf8c4a397fc4130fa4957c4753584a95f1d1dff7ca17dc406ace8c03f` |

| Gate | Observed result |
|---|---|
| Red before import | Wrong scope returned exit 1 and `WRONG_WORKSPACE`. No recovery database was published. |
| Old copy | Rust and C# agreed on revisions 1 and 2, including full bodies, parent links, body hashes, attempts, unknowns and ingress order. |
| Red before append | Original C# readback of the imported copy failed the candidate-head oracle at the revision count. |
| Candidate | Appended revision 3 at sequence 10 with parent 2 and SHA-256 `8d5c100373d5aab3bb52e087ff58c2fc082cb25308e41ebd654bbc8242f462c4`. Exact retry returned sequence 10 with `replayed=true`. |
| Rollback | Epochs 1 → 2 → 3. Export counts 9 → 10 → 10. The imported prefix and candidate fact survived unchanged. The original database retained its SHA-256. |
| Fencing | Appending after rollback with the candidate fence returned exit 1 / `STALE_TOKEN`. The recovered fence returned exit 1 / `INVALID_PHASE`. |
| Independent readers | C# and Rust recovery read revisions 1, 2 and 3 at sequences 2, 6 and 10. Rust v1 `notebook.open` read exact revision 1 and latest revision 3. |
| Existing suites | 4 recovery tests and 10 daemon tests passed. |

The W2 mixed C#/Rust IPC matrix and the W0 peer process runs require their own receipts. The W5 daemon probe exercised the inherited v1 command interface. The tested store was the original C# schema-1 output migrated by the original C# schema-2 writer, followed by Rust recovery on a closed copy. Direct Rust import of an unmigrated schema-1 database was outside this matrix.
