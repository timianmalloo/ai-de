---
id: coordination-rust-workbench-port
title: "Coordination plan - AI-DE Rust workbench port"
type: plan
status: proposed
owner: "@timianmalloo"
tags: [coordination, rust, worktrees]
links:
  - { to: arch-rust-workbench, rel: implements }
  - { to: spec-rust-workbench-execution-goal, rel: implements }
  - { to: proof-rust-workbench-entry, rel: depends-on }
review-by: "2027-01-11"
summary: "Take the Windows Rust workbench from baseline capture through isolated vertical slices to one signed candidate and a human-governed authority handoff."
---

# Coordination plan - AI-DE Rust workbench port

**Product dispatch: blocked.** This is the programme contract, not a launch receipt. G0 evidence and non-authoritative build/host probes are admitted; neither G0 nor G1 has passed. Do not start implementation tracks on the strength of the numbered waves below. The Owner reprioritizes at each wave boundary; no wave may widen authority or make a missing measurement green. See the [architecture](../../previews/workbench/rust-workbench-architecture.html) and [entry evidence](../../previews/workbench/rust-workbench-entry.html).

## Layer state

| check | result | meaning |
|---|---|---|
| Integration revision and remote | `spec/rust-port` at `148366dd` before this plan; remote ref matched; GitHub reported `ADMIN` | Push only to this programme branch with a normal fast-forward. `main` and other sessions' trees are outside scope. |
| Classification | 12 registry patterns; `coord-regen` and `coord-register` point to the primary tree | Drivers and hooks are per clone. Do not reinstall them in a linked tree. |
| `coord doctor` | Initial exit 1: built-in `union` falsely reported missing and two derived artifacts owed. Repaired doctor exited 0 with all three declared drivers effective and no regeneration debt reported. | No dummy config or skipped gate. Aging untyped requests still warn. A clean doctor does not qualify a harness or authorize product dispatch. |
| Fleet and leader | Session listing reported 0 active; leader lookup returned `absent` | No verified remote doorbell or live S3 leadership. Keep S2 by default; if S3 is needed, require a human-designated Coordinator, fence with the epoch, and carry deadline/fallback on every request. |
| Pack | 21 PASS, 3 WARN, 0 FAIL from `pack-doctor --json` | Pack readiness is not the author-dispatch gate. Python invocation, old untyped requests, and graph freshness are warnings; doorbell not recorded. |
| Copilot CLI 1.0.124 | Separate local ACP session creation returned the requested Astra/Sol model, High and selected `long_context` labelled `1.1M` for both. The Owner receipt independently shows dispatch on Astra, High, long context. | Use the advertised 1.1M window to meet the 1M requirement; the main session's last observed Sol picker setting was `xhigh`, `default`, so the main session is not the pinned Coordinator. ACP configuration readback does not establish worker containment or installation readiness. |
| Authoring path isolation | Git lists separate trees; actual Copilot 1.0.124 edit denial not qualified | Tree separation is not a sandbox. Receipt on the read-only Owner task is observed. Author scope is currently unsupported for enforcement and must not be treated as enforced. For observation-only work, use one writer and verify the whole diff; use `--brief` or stop where stronger containment is required. |

**Seat guard.** Owner: `gpt-6.2-astra`, High, 1M. Coordinator: `gpt-6.2-sol`, High, 1M. Select only **OpenAI or MAI** executors and reviewers; no automatic route that could choose another family. Use the smallest currently qualified exact model for mechanical characterization and narrow work; reserve higher-capability OpenAI models for semantic equivalence, authority invariants and difficult debugging. No silent downgrade, family substitution or privilege escalation. The Coordinator appoints exact per-track identities after recovering the entry gates. Owner rulings address scope, conflicts and candidate choices; human consent is required for release, retirement and real authority transfer.

## Artifact classes

| path / pattern | class | mechanism | coordination needed |
|---|---|---|---|
| `docs/design/rust-workbench-architecture.md`, decisions, this plan, track proofs and previews | authored | one named author per artifact; rendered companions under `previews/workbench/` to preserve the measured Docs Explorer HTML cap | yes |
| `rust/Cargo.toml`, `rust/Cargo.lock`, shared contracts, composition wiring and CI entry points | authored | serial spine only; executors submit seam requests rather than edit shared manifests | yes |
| `rust/crates/aide-core/**`, authority/contract and producer fixtures | authored | ownership split by aggregate/module only after seams are admitted | yes |
| `rust/crates/aide-desktop/**`, `rust/crates/aide-daemon/**`, `rust/crates/aide-mcp/**`, `rust/packaging/**` | authored | ownership below; serialization where native process and renderer focus are coupled | yes |
| `docs/audit/*.jsonl`, `.agents/log/*.jsonl`, `.agents/decisions/*.jsonl` | register | append only; join by contents; never claim | no |
| Docs Explorer index, audit views, API docs and viewer outputs in `.agents/artifacts.yml` | derived | regenerate from canonical sources at join; never resolve by hand | no |
| `docs/notes/rulings.md` | authored Markdown decision register | only the Owner writes numbered rulings; the coordinator cites verified numbers | yes |

New paths are proposed allocations, not an assertion that Rust code or empty modules already exist. Verify paths/classes at each dispatch, including prospective path prefixes. Anything outside a track's checked authored set remains forbidden.

## Tracks

| track | owns (authored) | depends on | tier | fan-out cap | budget | exit evidence | harness |
|---|---|---|---|---|---|---|---|
| W0 baseline | `docs/proof/rust-baseline-*`, `tests/fixtures/rust-port/legacy/**` | coordinator preflight for dispatch | T1 | 0 | 30 calls / 45 min / 35k tokens per fixture batch | Build identity, support matrix, one criterion/public seam row and named oracle each; versioned goldens/faults; distinguish shipped, source-only, and target-only. G0 review. | Copilot CLI, exact qualified OpenAI or MAI; no live provider effects |
| W1 Windows skeleton | `rust/crates/aide-desktop/**`, `rust/packaging/qualification/**`, `docs/proof/rust-host-*` | workspace/contract skeleton; W0 gives matched baseline for G1 verdict | T2 | 0 | 42 calls / 90 min / 55k per candidate | A real Windows child receives the first key during pending indexing. Offline Files and draft, local source/list, focus return, keyboard, Narrator, IME, restore and negative isolation all observed. No legacy writes. G1 review. | Copilot CLI, qualified OpenAI for platform reasoning; attended Windows checks |
| W2 records + daemon | `rust/crates/aide-core/src/{workspace,records,authority,journeys,authoring}/**`, `rust/crates/aide-daemon/**`, `tests/fixtures/rust-port/records/**`, `docs/proof/rust-records-*` | G0, G1, frozen grant and snapshot seam | T2 | 0 | 45 calls / 90 min / 60k per vertical increment | F6 domain behavior for separate Work and Investigation, explicit bridges, and durable notebook revisions; F8 exact replay/import/export of supported stores and wire; reject version, corrupt scope and competing writer; red-first authority and candidate-era recovery on copies. | Copilot CLI, qualified OpenAI for storage and authority |
| W2 source understanding | `rust/crates/aide-core/src/understand/**`, `tests/fixtures/rust-port/index/**`, `docs/proof/rust-index-*` | G0, G1, frozen read-only snapshot contract | T2 | 0 | 40 calls / 90 min / 55k per language/scale increment | F4 pinned legacy C# binding compared independently; supported and omitted scopes, dirty changes at same HEAD, graph/list/source agreement and A4 latency matrix on a representative corpus. | Copilot CLI, qualified OpenAI for semantic parity; MAI or OpenAI for bounded fixture work |
| W2 assurance readers | `rust/crates/aide-core/src/assurance/**`, `tests/fixtures/rust-port/assurance/**`, `docs/proof/rust-assurance-*` | G0, G1, frozen read-only identity and producer contracts | T2 | 0 | 35 calls / 75 min / 45k per compatible producer batch | F5 four separate oracle datasets: retry/skip, compatible coverage denominator, unadjudicated eval, unverified/stale proof. Baseline, evidence access and acceptance refusal proved. | Copilot CLI, qualified OpenAI or MAI; synthetic evidence only until producer qualification |
| W3 governed execution | `rust/crates/aide-core/src/execution/**`, `tests/fixtures/rust-port/routes/**`, `docs/proof/rust-execution-*` | W2 records/grants and index currency; route inventory disposition | T2 | 0 | 45 calls / 90 min / 60k per route/boundary batch | F2/F3 exact bytes and separate grants; dirty edit/revoke between sends, unknown outcomes, native Stop correlation, two positively observed distinct model routes, no terminal cross-effect. | Copilot CLI, qualified OpenAI; live provider tests separately admitted, no fallback |
| W3 MCP and watcher | `rust/crates/aide-mcp/**`, `rust/crates/aide-core/src/{watcher,coordination}/**`, `tests/fixtures/rust-port/tools/**`, `docs/proof/rust-tools-*` | W2 storage and daemon IPC; frozen tool and pack vocabulary | T2 | 0 | 35 calls / 75 min / 45k per protocol batch | F8 named exposed MCP tool and refusal inventory; out-of-scope requests refused; replay does not reseed effects; pack and watcher agree on observed liveness and evidence. | Copilot CLI, qualified OpenAI or MAI, versioned local fixtures |
| W4 composed experience | `rust/crates/aide-desktop/**`, `docs/proof/rust-experience-*` | W1 handoff; W2 views and W3 execution/tool receipts | T2 | 0 | 45 calls / 90 min / 60k per journey | F1–F7 routed on one native composition, including the two built-in contributions and their missing-contribution fallback; inherited stop, work/investigation return and assertion-level analysis cases. | Copilot CLI, qualified OpenAI for cross-surface work; independent accessibility check |
| W5 release candidate | `rust/packaging/**`, `docs/proof/rust-release-*` | G2 integrated evidence, signed-build identity and qualified recovery path | T2 | 0 | 35 calls / 90 min / 45k per rehearsal | F8/F9 on one signed candidate, startup/memory/install comparisons, no required .NET runtime or Roslyn, escrowed recovery evidence and human authority decisions. | Copilot CLI, qualified OpenAI plus human operator and approved signing workflow |

**Track contract:** The Coordinator binds each row to one executor and new worktree. The row's exit evidence is its done-when; its dependencies and owned paths are binding. Before dispatch record the qualified exact model, harness capabilities, UTC deadline derived from wall budget, and Owner session address. Begin with a per-track audit start and use absolute paths and minute-scale claimed edits; no EnterWorktree, credential reads, external write effects, or adjacent path changes. The fallback is a bounded partial receipt with a reproducible blocker and no merge; the Owner either splits it, switches to a qualified route, or holds it. Stop at falsifiable exit evidence, not at a self-report of completion. Context ceiling 400k for executors, split or hand off rather than silently truncating. No model preference overrides the declared family guard.

**First admitted batch (W0, F8).** The pinned Coordinator and Owner admitted one separate `gpt-6.2-astra` executor for legacy MCP stdio discovery only. The sole authored path is `docs/proof/rust-baseline-mcp-stdio.md`; no MCP tool calls, live workspace, credentials, provider traffic, product changes or fixture writes. Budget: 10 calls / 15 min / 8k tokens. Use the finished contract `al-01M9HDN8Q3AYE44FZC5PRFY2T0`. Verify the exact base and full diff, including untracked paths. This detects drift but does not prevent it. Return a non-mergeable partial receipt if the binary cannot be tied to the legacy baseline. This admission does not lift the product hold or pass G0.

## Serial spine

| item | why it cannot be parallel | who owns it |
|---|---|---|
| Seat and harness qualification, compiled brief and worktree setup | Results determine whether any writer may be dispatched | Coordinator; Owner rules on a genuine blocked seat without silently substituting |
| Pin baseline and vocabulary; establish the Cargo workspace, shared crate interfaces and probe harness | Contract changes change dependent track shapes, and every track otherwise edits the same manifests/lockfile | One spine executor per admitted increment; Coordinator owns seam decisions and reviews, not product edits |
| Permission and storage transition | One effective writer; one grant model and one identity route | Workspace-authority executor, independently reviewed; explicit human admission at G3 |
| Manifest/lockfile, fixture identities and integration gates | One author supplies shared manifests and fixtures; test gates are a join, not competing writes | Spine executor and Coordinator in separate author/review roles |
| Wave admission, merge, proof and push | Integration orders dependencies and updates branch state; don't let tracks race the same ref | Coordinator, with Owner ruling on trade-offs and independent veto holders on the gates |

## Seams

| from -> to | the request | resolved by |
|---|---|---|
| W0 -> W1 / W2 / W3 | Pinned criteria, formats, supported executable/tool versions and goldens. A failed characterization remains open, not a parity baseline. | Baseline executor; Owner rules on verified differences or explicit deferral |
| Authority -> execution / MCP / desktop | One validated scoped command/wire seam for writes; no UI or tool bypass. **ADR-0046, Transition and recovery:** “when workspace ownership is absent, competing, stale or uncertain, neither runtime may write until the named operator restores one proven authority.” | Workspace-authority executor; independent security, data and tests |
| Source -> execution / experience | Shared snapshot identity and exact source reference. Index and graph cannot make a partial view current or clear authorization. | Source executor writes the implementation; spine owns shared contract |
| Assurance / tools -> experience | Source pointers, producer grain and typed not-recorded states. Views cannot issue proof, permission or a ruling. | Producer track owns reader; experience track owns presentation |
| All -> integration | Versioned receipts, authoritative state readback, file-scope diff, known holes and dependency ordering. Shared contract guards target their own typed boundaries; no repo-wide token bans. A future scan guard states root, recursion, token set and allowlist. | Coordinator checks receipts and critical path; independent reviewers clear gates |

## Struck tracks

| track | why it was not worth its multiplier |
|---|---|
| Separately rewrite desktop, terminal, composer and docking at G1 | They share the input/focus lifecycle and their result changes host choice. Keep one coherent walking skeleton. |
| Generic plugin ABI or second runtime framework | F7 asks for two built-in contributions; no user or contract requires third-party ABI, dynamic execution or marketplace. |
| Permanent Roslyn or WPF bridge | Useful as a baseline and transition only; disallowed as a required first-party dependency at full release. |
| Simultaneous provider migration, isolated store and acceptance UI authoring across unfrozen seams | Would duplicate contracts or hide disagreements until join. Parallelize only after the referenced scope and grant seams are closed. |

## Order of operations

| # | action | cost | why now |
|---|---|---|---|
| 0 | Repair or settle actual preflight; qualify the exact seats and authoring path. Admit W0 and write baseline contracts. | Measured prep observations only; execution estimates below are inferred | Resolve the failed coordination gate, model proof and identity before track writes. No source or test change to make a score look green. |
| 1 | Freeze first shared contracts and execute G1 walking skeleton while remaining G0 fixture capture proceeds only on independent paths | One spine author; at most two independent receipts after seam freeze | Both G0 and G1 must exit before G2. Do not let a host demo choose the final toolkit. |
| 2 | G2a: records/daemon, source, assurance on disjoint module sets after interfaces freeze | Width ≤3; estimates above, no production authority changes | Failure containment is per track. Join in dependency order and recheck all previously admitted behavior. |
| 3 | G2b: governed execution; MCP/watcher if its frozen contracts are independent | Width ≤2 | Provider side effects and route evidence are separate from synthetic validation. Notify the Owner on ambiguity, do not replay. |
| 4 | G2c: composed Factory/Understand/Review, contribution and native accessibility proof | One desktop author | This is where individual green units must agree on one installed or deployable workbench. |
| 5 | G3: signed install and qualification, both handoff directions on copies, then the named operator's decisions | Serial and attended | Stop before any live transfer, rollout or retirement without consent. |

**Wave protocol.** Expand only eligible DAG nodes. For transient transport errors, allow at most one backed-off retry for read-only qualification; never retry an uncertain effect. All necessary track receipts must pass before a wave is called complete. Partial receipts are retained and rejected from the join. The decreasing variant is unqualified required oracles for the admitted slice batch and then unsettled required wave rows; a stopped/failed oracle does not become green. After two non-decreasing checks use the kick/decision ladder rather than running unbounded. Assess known defects, parity regressions, perf and coverage deltas and missing instrumentation at every wave. Convert findings blocking the next gate into next-wave prerequisites, with an owner and oracle; report out-of-scope findings without absorbing them. Record actual costs, waits, rework, proof and residual debt against these inferred per-track budgets.

**Release trace (planned, none cleared).** F1 starts in W1 and re-runs on the joined W4/W5 product; F2/F3 require W3 transport and W4 interaction; F4 requires W2 source parity and W4 graph/list reachability; F5 requires W2 producer semantics and W4 reviewer flow; F6 requires W2 journey/history invariants and W4 bridges and reopen; F7 requires W1 lifecycle and both actual W4 contributions; F8 requires W2/W3 store and public tool parity and W5 installed/runtime replay; F9 is W5 only. This is the new-story trace. G0 still enumerates every retained criterion, golden format and unsupported version by ID. The legacy surface census, new story trace and installed gate results are required together at G3.

**Join and push.** Confirm ownership, receipts and ruling references against the branch; verify installed composition evidence where applicable. Use `conductor-join.py` in dependency order and `run-verify-gates.py` for integrated gates. An S3 handoff requires `coord leader who` and a matching epoch at join. After every completed wave, append the audit and proof, regenerate their derived views, and include both canonical and generated state in the wave's commits. Verify freshness on the exact committed tree, push this branch and read back the remote commit. Don't force push, merge `main`, or dispose a dirty/unmerged worktree. Independent evidence capture can be committed as a checkpoint without declaring a product wave complete.

| Status | State |
|---|---|
| Completed | Proposed boundaries and partial entry evidence. Initial legacy and Rust build evidence observed; Owner allowed bounded G0/G1 evidence work. |
| Remaining | Current authoring qualification, complete G0, native host and contribution qualification, all Rust product slices and release gates. |
| Best next action | Qualify the isolated W0 evidence path under the pinned Coordinator and build the retained-criterion ledger with observed legacy oracles. |
