---
id: coordination-repository-startup
title: "Coordination plan - repository startup"
type: plan
status: proposed
owner: "@timianmalloo"
tags: [coordination, worktrees, startup]
links:
  - { to: spec-repository-startup, rel: implements }
  - { to: review-ui-repository-startup, rel: relates-to }
review-by: "2027-03-10"
summary: >-
  Delivers the conversation-first front door through one serial implementation track and an
  independent composition and native qualification gate.
---

# Coordination plan - repository startup

## Layer state

| check | result | meaning |
|---|---|---|
| Artifact registry | Existing `.agents/artifacts.yml` retained; `classify init` refused overwrite | Use the curated classes; do not force regeneration of the registry. |
| Installer | Installed once in primary; read back the hook and both local merge-driver config entries | Linked trees inherit config. The missing `workbench-loops-ux.html` attribute was added in primary; each track must still verify attributes and run `coord doctor` from its own tree before dispatch. |
| Dispatch preflight | **Blocked:** primary `coord doctor` exited 1 after install; startup tree also exited 1 | `COORD-DRIVER-NOT-EFFECTIVE` names `union` on 543 paths even though the two `coord-*` registrations read back. The doctor also reports two regeneration obligations. Do not assume effective or override the gate. |
| Worktree inventory | `coord session list` scanned 289 files and reported zero active sessions | Snapshot, not a lease or permission; refresh before writing or joining. |
| Native hook / doorbell | Not qualified for this harness build | Never substitute a historical hook result for current enforcement. Use explicit receipts and the commit floor; do not launch a workflow that needs stronger enforcement. |
| Leader | No `refs/coord/leader` observed at planning | S2 candidate. Re-read with `coord leader who` before joining, and stop if leadership is not checked. |

## Artifact classes

| path / pattern | class | mechanism | coordination needed |
|---|---|---|---|
| Owned production and test paths in the track below | authored | Existing Core / Design boundary, `session-contracts.md` §2; scope additions go through the Owner | One editor per path; claim shared files only for the edit. |
| `docs/specs/repository-startup.md`, `docs/reviews/ui-repository-startup.md`, `docs/mockups/repository-startup.md`, this plan and the implementation proof | authored | Canonical artifacts. The offline HTML views were supplied outside the repo; adding them under `docs` failed the Docs Explorer's 100-surface gate. | Coordinator owns this handoff; track owns its new proof, not this plan. |
| `docs/docs-index.js`, `docs/audit/audit-data.js` and other classified generated views | derived | `tools/regenerate-derived.py`; read back after audit and after join | No edit coordination; regenerate after merge. |
| `docs/audit/*.jsonl` | register | Append and union under `coord-register` | No file claim; preserve both contributions and check IDs before join. |
| `.agents/requests.jsonl`, `docs/notes/rulings.md` | authored to the merge layer; append-only by contract | No merge attribute or registry entry covers these paths. Do not assume automatic union. | Owner and Coordinator keep appends serial if either changes; validate ruling citations before joining. |

## Tracks

| track | owns (authored) | depends on | tier | fan-out cap | budget | exit evidence | harness |
|---|---|---|---|---|---|---|---|
| T1 Conversation-first repository entry | `src/AiDe.App/MainWindow.xaml.cs`, `src/AiDe.App/ViewModels/**`, `src/AiDe.App/Workbench/Sessions/**`, `src/AiDe.App/Workbench/Composer/**`, and startup-related code within `src/AiDe.Core/Extraction/**`, `src/AiDe.Core/Ipc/**`, `src/AiDe.Daemon/**`; corresponding existing `tests/AiDe.App.Tests/**` and `tests/AiDe.Core.Tests/**`, one new proof under `docs/proof/`. Claim only exact touched files. Respect existing Core/Design assignments; any additional shell, ownership-register or adapter edit requires a seam ruling. | Gate: spec oracles accepted, written trust and route design validated independently, qualified delegation and clean `coord doctor` in track tree | T2 | 0 | 45 calls / 160k tokens / 90 min; 400k context handoff ceiling; no automatic retry or scope increase | Red-first RE-01–06 proof through composed startup, then green with the same oracles; loopback/offline trust and route faults; measured native usability and baseline comparison attached separately | Copilot native task receipt observed-only for read-only reviewers; write containment not qualified. Isolated serial work or a brief until qualification is read back. |

**Owner and deadline.** The Owner seat must be named in `coord session start` before dispatch. Send decision requests to that recorded seat and cite its ruling in `docs/notes/rulings.md`; the track cannot rule on its own request. Deadline is dispatch + 90 min; at deadline return the last verified branch and specific blocker without joining. For a seam, a 15-minute deadline triggers the fallback: preserve the existing manual route and report the unresolved dependency; do not invent a capability or bypass a veto. Termination: all RE-01–06 release predicates have inspected evidence, or a recorded blocker plus recoverable state ends the track. Build and test headlessly in the track or on an authorized hosted runner; attended Windows checks are separate and must not take over the user's desktop.

## Serial spine

| item | why it cannot be parallel | who owns it |
|---|---|---|
| 1. Checkout admission and attachment | Files, index and draft all depend on a single resolved identity; trust revocation fences publication | Core, through the T1 contract |
| 2. Draft mount versus run binding | Editor initialization, restore, perspective focus and stale route all share the composer lifecycle | T1 across existing Core/Design contract; no simultaneous edit |
| 3. Index presentation and Understand | File list, index coverage and pivot must agree with the same resolved checkout and draft identity | T1 after the attachment and composer seams |
| 4. Proof, then join | Trust, focus, binding and switching can pass separately and fail together; integrated proof depends on the same composed behavior | Independent reviewer plus Coordinator join |

The changed surface is existing repository/session identity → current admission and draft → index and route commands → existing local and daemon index result plus route policy → application startup state → Files/Work/Understand → map and dispatch. No new durable schema or wire shape is authorized. T1 must compare in-process and daemon behavior if it changes the index command. Existing compose, preview and ledger readers keep their source of truth.

## Seams

| from -> to | the request | resolved by |
|---|---|---|
| App composition -> Core and daemon | Identify and demonstrate the host-side, parse-only index invocation in both composition modes. Provide one identity fence for duplicate opens, revocation and late completions. | Track design reviewed by Security and Test Architect before enabling automatic index |
| Composer -> native route policy | Separate editable draft readiness from dispatch readiness. Use passive evidence on open and fence exact adapter/profile/account/billing/permissions at send. No implicit native launch or fallback. | Track design reviewed by Security; provider qualification recorded per version |
| Work -> Understand | Expose matching ready/partial/stale coverage, name the index scope, and restore the exact prompt selection; do not claim unrelated Sequence availability. | Track composed A/B test and attended native check |

## Struck tracks

| track | why it was not worth its multiplier |
|---|---|
| Three independent Files, Composer and Understand workers | They would share attachment identity, window composition and focus state. Their decisions shape one another. Multiple isolated workers cannot disprove the composed A/B failure. |
| One worker for each provider | No common verified native qualification and no authority to ship a new credential or billing path. Preserve unsupported states rather than multiplying broad probes. |

The pack's reported 15× workflow fan-out cost is evidence about the pattern, not a measured price for this plan. In units of serial dependency stages, `T1 = T∞ = 4`; product fan-out saves zero stages. Separate reviewers buy independence, not a second implementation.

## Order of operations

| # | action | cost | why now |
|---|---|---|---|
| 1 | Land review, spec, and plan; settle trust and route design gates | One coordinator pass and independent reviews | Fixes the dispatchable contract and records the current layer state. |
| 2 | Recheck ownership, `coord doctor`, and harness containment in an isolated track tree. If a gate refuses, retain the brief and stop. | One bounded preflight | A working per-clone driver alone does not prove an effective tool or safe publication. |
| 3 | Run composed fault oracles red first. Build in order: admissible attach/Files, draft, index and route statuses, Understand. Keep explicit Index and advanced session setup. | One T2 track | Each stage consumes the preceding stage's identity or lifecycle. |
| 4 | Read the runtime proof and qualification. Verify ruling citations, run `coord leader who`, then use the conductor join with the integrated gate set. | One independent evidence review and one join | No source-only or simulated evidence is treated as product proof. |

## Pre-dispatch findings

- `MainWindow.OpenWorkspaceAtAsync` awaits `MainWindowViewModel.OpenAsync` before attaching anything. `OpenAsync` obtains the named-pipe client through `ShellBootstrap.ConnectOrLaunchAsync` and then awaits the initial evidence refresh. Moving only `IndexSolutionAsync` off the UI thread cannot prove RE-01's independent Files and draft.
- On the active daemon path both manual Index commands call the same `IWorkspaceCommands` interface, with no cancellation from the shell. The in-process convenience constructor wires refresh but no whole-index callback; `LocalWorkspaceCommands` then yields an empty summary. Reusing that constructor is not evidence of equivalent indexing. First qualify the daemon path; expose explicit unavailability where a mode has no whole-index writer.
- `CSharpProjectReader` documents and implements a project-as-data path, not MSBuild evaluation. That fact alone does not establish checkout trust, Windows link containment across all path inputs, or revocation at publication. `MainWindowViewModel.OpenAsync` checks existence, computes the workspace ID and connects or launches; this composition does not carry the RE-02 trust decision. Design and review that specific boundary before enabling automatic index.
- Spec reviewers accepted the security and interaction requirements and the falsifiability of the composed tests. No product write, dispatch or join has been observed. The mockup is a distinct proof surface.

## Execution readback (2026-12-10)

The Git configuration diagnostic was wrong: `union` is built into Git. A real Git fixture in
`tools/test_coord_driver_status.py` reported `binary`, `text`, and `union` as missing before the
fix, alongside the deliberately unavailable custom driver. After the fix it reported only the
unavailable custom driver and retained the custom registration separately. The fix does not
change attributes, merge semantics, or the regeneration check. See DC-228 for the failure class.

The primary checkout still owns `.agents/regen-owed.txt`, with entries for `docs/audit/audit-data.js`
and `docs/docs-index.js`. `docs-graph.py derive` directed its output outside that checkout and
reported missing frontmatter in the untracked `docs/daydream/index.md`; `docs-graph.py validate`
then returned exit 1 for that defect. Clearing the marker after derive's exit 0 would not prove
valid regeneration. A linked-tree `coord regen` would also mutate the primary marker (DC-153),
so neither the file nor the marker was changed.

**Planned vs actual:** one product track planned, zero dispatched; no seam request, product write,
or join. The startup branch carries the diagnostic repair, not the conversation-first feature.
The concrete trust and native route design, write containment, and composed/attended evidence
remain open; the earlier mockup and spec reviews do not clear them.

## Clean integration and release gates (2026-12-10)

The local Daydream index begins with the UTF-8 byte-order mark `EF BB BF`. It is written with
`Encoding.UTF8` by `DaydreamRepositoryRecord.EnsureIndex`. In a temporary copy, Docs Explorer
reported `no frontmatter` with those three bytes. Without them it parsed the same artifact
and reported `index-daydream-record` as an orphan: its `links` list is empty. This rules out
bad frontmatter fields as the reason for the first failure and shows that stripping the mark
alone is not a repair. The Daydream design calls for a graph artifact, so excluding the entire
directory from the graph would change the intended behavior. The active checkout's Daydream
index and local observation records were not modified or copied into the integration history.

An independent integration clone at `568985da`, with remote main at `beae78d1`, contained no
local Daydream data. Docs Explorer validated 668 artifacts with zero defects. `coord regen`
regenerated both tracked obligations; the ordered repository regeneration verified their
outputs and the marker was absent afterward. The clone's `coord doctor` exited zero. The
primary checkout's marker was not cleared from a linked worktree. This clears the Git/registry
preflight for the integration clone, not the application release gates. The clone's .NET
11.0.101 Release build completed with zero warnings and errors, without launching the app.
The repository's CI ruling-citation check (`tools/verify-ruling-citations.py`) also passed:
168 of 177 cited rulings resolve to notes, with nine frozen legacy exceptions. The vendored
pack check instead expects a single canonical ledger that is not tracked here. Its refusal is
not the result of the repository's CI check. Neither check supplies a new Owner ruling.

| Gate | Independent readback | What must change before release |
|---|---|---|
| Automatic indexing (RE-02) | **Blocked.** The picker grants access to the selected folder, not trust to run analysis; the parse-only reader has distinct source, project and assets inputs. | Define a host-owned grant and check it before every privileged phase, including publication. Demonstrate denial, revocation, project-input containment and zero implicit execution through startup. Do not equate opening a folder with granting trust. |
| Native binding and Send (RE-03/05) | **Blocked.** A generic engine fingerprint can identify the attempt's label; it is not evidence that the actual route is ready or unchanged. | Use positively verified exact native routes, recheck at explicit Send, and observe the sanitized environment at the launch boundary. A stale selection must never silently fall back. |
| Native Windows evidence (RE-01/04/06) | **Blocked.** Existing attended verification reads an older operator record. Windows CI provides build and automated tests, not isolated attended startup evidence; only the active desktop was available here. | Prove the composed product cases headlessly first, then obtain independent attended focus, Narrator, 200% scaling, high-contrast and cold-start timing evidence. Do not reuse the app mockup or take over the active desktop. |
| Remote baseline | **Red.** Run `48402509084` on `beae78d1` failed `core-tests` and `gates`; the Windows `build` job passed. | Diagnose the inherited failures separately. A clean local build cannot clear these recorded hosted failures or any startup acceptance gate. |

**Serial handoff, not release authorization.** The Owner review recommends a private editor-only
slice before integrating automatic indexing and native routing. Limit authored code to
`src/AiDe.App/Workbench/Sessions/SessionComposerBinder.cs` and
`src/AiDe.App/Workbench/Composer/ComposerSurface.cs`, with coverage in
`tests/AiDe.App.Tests/Composer/TheRunBindingComesFromTheProviderFileTests.cs` and one scoped proof.
The surface list is existing session identity and settings → existing editor draft → WebView
initialization and field-change routing. Keep the existing route, attachment, and send checks
independent and unchanged. Prove the actual editor initialization with unavailable route and retained
text, and show that this does not enable attachment, indexing, native launch or Send. If additional
paths become necessary or the route guards must change, stop for a seam ruling. Current Copilot
write containment was not qualified; no implementation was dispatched. This staging does not
supersede the whole-track design gate or authorize a partial release.

## Portable CI preflight repair (2026-12-10)

The Ubuntu test job on `beae78d1` ran 2,939 tests and failed nine. Each failed case
was annotated for Windows in C# but lacked the trait read by CI's test selector:
six census cases short-circuited before their injected process queries, and three
pipe round trips reached an unsupported Windows principal API. Before the fix,
the actual portable selector discovered all nine. The new Core lane invariant
failed on that assembly. With the existing Windows trait applied, all nine tests
and the invariant passed on Windows; the portable selector discovered none of the
nine. No test was skipped and no product, workflow or gate predicate changed.
This verifies the routing repair locally, not the next Ubuntu CI run or startup
acceptance. The separate hosted `gates` failures remain open.

The environment inventory found no configured self-hosted GitHub Actions runner
or usable Windows sandbox. Ubuntu can run Python through WSL but has no .NET SDK
installed and cannot provide attended WPF evidence. The active desktop and native
harness profiles were not used for testing.

| Status | Result |
|---|---|
| Completed | The isolated clone passed dispatch infrastructure preflight. The nine misrouted cases were restored to the Windows CI lane without reducing coverage. |
| Remaining | Product design vetoes, attended evidence, write qualification, the hosted `gates` job, and rerun of portable CI prevent merge and push. |
| Best next action | Qualify the isolated editor-only slice, then stage it without enabling new automatic actions or weakening the release gates. |
