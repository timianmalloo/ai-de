---
id: proof-rust-baseline-g0-census
type: proof-pack
owner: "@timianmalloo"
review-by: "2027-01-11"
links:
  - { to: spec-rust-workbench-execution-goal, rel: relates-to }
summary: "Retained evidence candidate for the G0 criterion and public-seam census. It does not establish G0 completion or release qualification."
title: Rust baseline G0 retained-criterion and public-seam census candidate
status: evidence-candidate-only
work_item: R65
git_preimage: 04fc0eb73521f7154b0791c8ef9290cbb8329f17
git_parent: a1a2ddb029a35674a3e18184663a3de19f4354de
prior_ledger_preimage_sha256: A5386F9C38E3D3487B247964D2E3166EC8B6777B7EE237CA7746E9DA7AD6C4E5
prior_inline_census: {receipt: session-only/rust-w0-g0-census-partial.txt, sha256: 5F4F9D422D164E3B61EE95CF28DCE129A46D5C5E800C605DB68791E6CA3EB7CB}
scope_overlay: {path: docs/specs/rust-workbench-execution-goal.md, sha256: 9FB4FF291AF8BAEEDA2A72E78330FA60E4DDDBBE02023498C0A7FFEC2785D1D4, status: uncommitted-primary-path, audit: al-01M9KFJF0QTXPQTJ9GE4NDFTNW, change: cl-01M9KFJB4B603RTDG7MVWH6RNK}
---

# Rust baseline G0 census candidate

This is a **reconciled evidence ledger candidate**, not G0 completion, G1/G2/F2 completion, Rust parity, release qualification, or product authorization. A source row proves that a requirement or legacy surface exists; it does not prove candidate behavior. “Observed” is restricted to the attributable receipt named on that row.

## 1. Immutable evidence objects

| Key | Absolute object/pointer | Pin or receipt identity | Confidence |
|---|---|---|---|
| RP | `docs/specs/rust-port.md` | Git `4cad5b72b4ab7d0e70f459c803b0ad90266eab2c` | Verified source |
| L | `docs/specs/workbench-loops-ux.md` | Git `beae78d18daa6632374106b8905bb4ec1575963e` | Verified source |
| G | `docs/specs/rust-workbench-execution-goal.md` | **Uncommitted** SHA-256 `9FB4FF291AF8BAEEDA2A72E78330FA60E4DDDBBE02023498C0A7FFEC2785D1D4`; audit `al-01M9KFJF0QTXPQTJ9GE4NDFTNW`; change `cl-01M9KFJB4B603RTDG7MVWH6RNK` | Verified preimage |
| Legacy pointer seed | `repository` | Git `beae78d18daa6632374106b8905bb4ec1575963e` | Verified source |
| Prior inline census | `session-only/rust-w0-g0-census-partial.txt` | SHA-256 `5F4F9D422D164E3B61EE95CF28DCE129A46D5C5E800C605DB68791E6CA3EB7CB` | Verified prior evidence, distinct from this ledger |
| Prior ledger preimage | `docs/proof/rust-baseline-g0-census.md` | Before this R69 correction SHA-256 `A5386F9C38E3D3487B247964D2E3166EC8B6777B7EE237CA7746E9DA7AD6C4E5`; earlier R65 correction preimage `51A457770411111C5296AA13A57F1414D0B1C8B5C6BDD1BC99D70D8CDDF964B5` | Verified correction preimage |
| Store restore producer log | `session-only/rust-w0-store-restore/producer.log` | SHA-256 `AE7C71D4ABAD3A151DA3046BC491291DC821619EAE394044A7F335D422350403`; Debug `net10.0`; 4/4 tests passed | Verified observed, exact test identities carried by the separately named TRX |
| Store restore TRX | `session-only/rust-w0-store-restore/AiDe.Core.Tests.restore.trx` | SHA-256 `7F02ED1D3C295269D0117522D3C854C9A8A9F0ECE77931B2B971DD39FC2D7553`; Debug `net10.0`; 4/4 exact results | Verified observed restore slice |
| Store v99 producer log | `session-only/rust-w0-store-v99/producer.log` | SHA-256 `38AEDA24D2AE7E7DE4D2C84E614D89A1BED861D2600416AD631B699936EFE18B`; Debug `net10.0`; 1/1 test passed | Verified observed |
| Store v99 TRX | `session-only/rust-w0-store-v99/AiDe.Core.Tests.v99.trx` | SHA-256 `20B08A17D9A1BDE41419B5094DF706D02EA0D49221803DD9ABA54CEFADF582BF`; exact Passed name `ABinaryOlderThanTheFile_OpensReadOnly_WithAReport_AndCannotWrite` | Verified observed Debug read-only/refusal slice only |
| Wire receipt | `session-only/files/rust-w0-rp02-wire/receipt.json` | SHA-256 `1D5C8A908A885082436934B9297E894EEE3339FF002A761A1AC1F2A5241880D9`; SDK `10.0.303`; one filtered test passed; seed `beae78…` | Verified observed |
| F4 receipt | `session-only/files/rust-w0-f4-release-call-edges/independent-readback.json` | SHA-256 `17C99213F1518C4B32EC07B4C7753D14D7DBB2DA4A9AEEA2F63F5F20DF494C51`; 3/3 exact Release fixtures, native exit 0; VSTest controller PID 44184 (outer PID 49344 was not the controller); all four recorded PIDs absent; no raw extractor facts | Verified observed fixture slice; supersedes provisional ownership failure |
| Release migration receipt | `session-only/files/rust-w0-rp02-release-migration/receipt.json` | SHA-256 `1B0AE6F019DDF6E9909E4172B5233E99950D899B4C00D2DCA35B0AA9DFDAE7D1`; Release fixtures 2/2; VSTest diagnostics intended exit 0; outer process exit Not recorded | Verified observed fixture-only attribution |
| Release migration TRX | `session-only/files/rust-w0-rp02-release-migration/results/migration-golden.trx` | SHA-256 `930A768F2CDC2BBEE773418BE916C9491ECBA20CF10E24A04CE1289B24794768`; exact Release migration fixture results 2/2 | Verified observed migration fixture only |
| R55 compiled-text TRX | `session-only/artifacts/test-results/AiDe.Core.Tests.trx` | SHA-256 `34F44C461F43B8777B68268D7744596A5BA1D2DD1CF61EA0F4F23911F7D50A53`; run `3c78bd97-68b7-44c7-90ec-51e20fff7653`; test `15153cf3-6cbe-3b3f-08f7-99104e01bba5` Passed | Verified observed normalization only |
| MCP observation | `session-only/files/w0-mcp-discovery-checker/observation.json` | SHA-256 `20CDAEFE6E9BA9CA1FD735EDFD4070A441B694332BCE56A0C72740450446258C`; fresh child exit 0; historical raw stdout hash is separately `0261acaf9613871d7ebaed0cfdb8f31e79c32fab8afd58ed8ba00687536898a0` | Verified observed discovery only; JSON digest is not the stdout digest |
| MCP independent checker | `session-only/files/w0-mcp-discovery-checker/independent-checker-verification.json` | SHA-256 `2DAB8D1EA4CD53387388F40DD55C5AF84F5E653A3654789CB16D97E53F939D8B`; LF/CRLF accepted; missing/extra/VT/bare-CR refused | Verified observed checker only |
| Published-layout receipt | `session-only/rust-w0-windows-published-layout.log` | SHA-256 `8EDDBF17FF05E04D373FD2EAF11BA503106BC257EC00098BADB1342303F83786`; verifier exit 0; separate publish subprocess exit Not recorded | Verified path-presence-only |

The separately named operator decision defers **dedicated** accessibility qualification and conformance (Narrator, screen-reader/assistive-technology certification, WCAG certification) to post-port. This does **not** defer mixed-row semantics: native/basic control operation, functional keyboard, focus order/return, IME, list/source editing, Windows behavior, offline Files/draft, safety, privacy, or parity remain retained.

## 2. RP criteria — 6/6

Each RP row has its own disposition below. No row has complete candidate parity outcome; a replaced default-arrival assumption is not a blanket retention statement.

| ID | Pinned source | Disposition | Named oracle | Evidence layer / exact build and outcome | Confidence |
|---|---|---|---|---|---|
| RP-01 | RP:37; G:43,94 | **Replace the default-arrival form**: native input owns normal arrival. Retain early/offline Files and focused multiline draft, launch failure recovery, native Windows qualification, functional core, safety and all mixed-row parity. Scope-deferral applies only to dedicated accessibility qualification. | Clean supported Windows image: offline Files and explicitly opened focused multiline draft without network/credentials/ready index; native first-key ownership at normal arrival; cold/warm, memory, footprint and faulted launch | Published layout finds two EXEs; normal-arrival, offline Files/draft and native qualification Not recorded | Verified source; partial observation |
| RP-02 | RP:38 | Retain | Copy fixture; canonical identity/bytes/order; old↔new wire; unsupported-version refusal; rollback copy; no concurrent writer/destructive first-run conversion | Store restore: Debug `net10.0`, 4/4 passed. Store v99: Debug `net10.0`, 1/1 passed. Wire: SDK 10.0.303, major 999 refused; Rust/mixed matrix not recorded | Verified source + observed slices |
| RP-03 | RP:39 | Retain | Redirect/stale permission/disconnect/ConPTY malformed UTF-8/ANSI/lost reply; zero silent fallback, duplicate send, crossed input, secret leak, orphan; separately qualify providers | Not recorded | Verified source / Flagged parity |
| RP-04 | RP:40 | Retain | Normalize C#/call/Python/TypeScript/XAML/malformed/caps into nodes, typed edges, coordinates, provenance and omissions; compare with baseline | F4 Release: three synthetic call-edge fixture assertions passed at Release; raw extractor facts explicitly Not recorded | Verified source + non-uplifting fixture |
| RP-05 | RP:41 | Retain | Watch/restart/replay reordered/duplicate events; board/tool/MCP permission, malformed and unavailable-capability refusals | MCP discovery/checker observed; tool invocation and registered-session behavior Not recorded | Verified source + partial discovery |
| RP-06 | RP:42 | Retain | Disposable Windows clean install/offline prerequisite/upgrade/rollback/uninstall; old product reopens committed evidence; consent, origin checkout and credentials unchanged | Published-layout path check only; operational rollback/install Not recorded | Verified source / Flagged parity |

## 3. Loops acceptance criteria — 114/114 unique numbered declarations

Denominator: 90 functional `AC-*` rows plus 12 NFR, 6 UX and 6 UI rows: **114 total** at the pinned Loops object. No missing or duplicate declaration keys in that denominator. Mentions elsewhere in the same specification are not extra rows.

Each row below carries its source oracle and disposition. A blanket “all retained” claim would erase the two explicit replacement rows. Dedicated accessibility features and certification are the only authorized deferral; functional keyboard/focus/IME/list/source/basic-control behavior and mixed-row safety semantics remain in scope. Unless a receipt is explicitly named, outcome is **Not recorded** and no candidate maturity is inferred.

### 3.1 Functional criteria — 90/90

| ID | Source | Named oracle | Outcome / confidence |
|---|---|---|---|
| AC-J01a | L:138 | Same repo/PR; purpose selection records a different goal and closure action; shell-first does not choose for user | Not recorded · Verified source |
| AC-J01b | L:139 | Factory/Review/Understand/reopen retain investigation purpose, scope, questions and drafts; zero work items | Not recorded · Verified source |
| AC-J01c | L:140 | Pane/scope changes preserve attempts and dispatch, queue and acceptance counts | Not recorded · Verified source |
| AC-W01a | L:146 | Before submission inspect/edit goal, completion conditions, exclusions, scope and deliverable | Not recorded · Verified source |
| AC-W01b | L:147 | Remove/contradict required content; preparation stops at text, drafts retained | Not recorded · Verified source |
| AC-W01c | L:148 | Preview effective scope and limits; mention cannot create authority or second budget | Not recorded · Verified source |
| AC-W02a | L:154 | Attempt binds prepared intent, scope, route and limits and any planning/approval gate | Not recorded · Verified source |
| AC-W02b | L:155 | Reject/expire action; show scope/effects/options and retain reason with zero effect | Not recorded · Verified source |
| AC-W02c | L:156 | Present prior ruling for a permission-dependent action; refuse the action | Not recorded · Verified source |
| AC-W03a | L:162 | Evaluate gap: every obligation has evidence or a distinct gap | Not recorded · Verified source |
| AC-W03b | L:163 | Unmet mandatory obligation blocks absent policy-authorized disposition | Not recorded · Verified source |
| AC-W03c | L:164 | Decision-only assignment records decision without claiming implementation or merge | Not recorded · Verified source |
| AC-S01a | L:170 | Scoped question retains findings with no work item, plan or acceptance gate | Not recorded · Verified source |
| AC-S01b | L:171 | Missing index/scope retains question and names omission/supported recovery | Not recorded · Verified source |
| AC-S01c | L:172 | Save investigation without repository mutation; export needs explicit destination | Not recorded · Verified source |
| AC-S02a | L:178 | Ask on cited object: exact object identity and baseline match | Not recorded · Verified source |
| AC-S02b | L:179 | Unresolved reference remains unresolved; no guessed symbol/runtime/whole-repo claim | Not recorded · Verified source |
| AC-S02c | L:180 | Challenge preserves original answer/baseline and offers counter-evidence as proposed obligation | Not recorded · Verified source |
| AC-S03a | L:186 | Close as answered, bounded-partial or unresolved-with-reason without work creation | Not recorded · Verified source |
| AC-S03b | L:187 | Open questions remain visible and neither resolved nor accepted work | Not recorded · Verified source |
| AC-S03c | L:188 | Reopen after input; historical question/baseline/conclusion distinct from revision | Not recorded · Verified source |
| AC-B01a | L:194 | Promotion preview contains goal, scope, obligations and origin before explicit creation | Not recorded · Verified source |
| AC-B01b | L:195 | Cancel promotion: work count and original draft/uncertainty unchanged | Not recorded · Verified source |
| AC-B01c | L:196 | Confirm promotion: records and provenance survive, but authority/acceptance do not cross | Not recorded · Verified source |
| AC-B02a | L:202 | Active work→investigation→return preserves baseline, draft, obligations, attempt identity/state | Not recorded · Verified source |
| AC-B02b | L:203 | Attached evidence cannot rewrite intent; intent change invalidates dependent preparation | Not recorded · Verified source |
| AC-B02c | L:204 | Opening PR is not review assignment; explicit establishment pins base/head and outcome | Not recorded · Verified source |
| AC-E01a | L:210 | Rich/source editing, structure navigation, search and fold in one keyboard-editable document | Not recorded · Verified source |
| AC-E01b | L:211 | Projection switch without editing preserves supported content and identities | Not recorded · Verified source |
| AC-E01c | L:212 | Unsupported structure warns before conversion and retains lossless source/original | Not recorded · Verified source |
| AC-E02a | L:218 | Filter/inspect/accept/dismiss completion by keyboard; caret/document unchanged unless accepted | Not recorded · Verified source |
| AC-E02b | L:219 | Duplicate/stale names show identity/source/ambiguity; never resolve first match silently | Not recorded · Verified source |
| AC-E02c | L:220 | Origins distinguishable; model rewrites require acceptance; dismissal clears target state | Mockup receipt has 6 completion checks pass; browser fixture does not uplift native/Loops parity |
| AC-E03a | L:226 | Branch/revisit revisions; scratch edits cannot change saved/submitted revisions | Not recorded · Verified source |
| AC-E03b | L:227 | Multi-replace previews ranges/count and before/after; one undo restores bytes; stale preview invalid | Mockup multi-edit checks pass; browser fixture only |
| AC-E03c | L:228 | Editor undo/revert scope excludes stop, external rollback and submitted evidence | Not recorded · Verified source |
| AC-E04a | L:234 | Pre-send text, references, baseline, scope, route and limits equal preparation | Not recorded · Verified source |
| AC-E04b | L:235 | Preparation dependency changes block dispatch until re-prepared | Not recorded · Verified source |
| AC-E04c | L:236 | Missing/oversized context requires bounded omission/correction, never silent truncation/substitution | Not recorded · Verified source |
| AC-R01a | L:242 | Edit revision B while A runs; A retains submitted input/route/scope/history/attributed result | Not recorded · Verified source |
| AC-R01b | L:243 | Receipt lost after possible delivery: outcome unknown; inspection sends nothing | Not recorded · Verified source |
| AC-R01c | L:244 | Explicit retry has distinct linked attempt; original effects/history unchanged | Not recorded · Verified source |
| AC-R02a | L:250 | Supplied events attribute approach/tools/permissions/outputs/eval refs to source | Not recorded · Verified source |
| AC-R02b | L:251 | Withheld usage/evidence or denied tool does not become reasoning/cost/success/acceptance | Not recorded · Verified source |
| AC-R02c | L:252 | Old output while streaming preserves focus/scroll and revision distinction; follow-latest supported | Mockup run checks pass; browser fixture only |
| AC-R03a | L:258 | Queue vs steer is distinct; original input retained | Not recorded · Verified source |
| AC-R03b | L:259 | Stop without acknowledgement remains stop-requested; no rollback claim and successors distinct | Not recorded · Verified source |
| AC-R03c | L:260 | Route lacking control shows recovery, never synthetic native acknowledgement | Not recorded · Verified source |
| AC-H01a | L:266 | Six named product targets show actual qualification, not six claimed integrations | Not recorded per route · Verified source |
| AC-H01b | L:267 | Valid native login may be reused; expired login requires native sign-in and selected-profile recheck | Not recorded · Verified source |
| AC-H01c | L:268 | Native credentials remain native; no inherited-key override or app-owned OAuth surrogate | Not recorded · Verified source |
| AC-H02a | L:274 | Missing install/auth/billing/model/capability observation prevents readiness | Not recorded · Verified source |
| AC-H02b | L:275 | Account/model/quota/profile failures retain pending request and require explicit route/policy recovery | Not recorded · Verified source |
| AC-H02c | L:276 | Missing permission interaction means unavailable control and no dispatch | Not recorded · Verified source |
| AC-P01a | L:288 | Review exact behavior/boundary, before/after implications, production/tests, inspected/omitted scope and changes | Not recorded · Verified source |
| AC-P01b | L:289 | Why question separates evidence/inference/absence and does not impute author intent | Not recorded · Verified source |
| AC-P01c | L:290 | PR head A→B preserves assessment A historically | Not recorded · Verified source |
| AC-P02a | L:296 | Mandatory-human change cannot be accepted by confidence/coverage alone | Not recorded · Verified source |
| AC-P02b | L:297 | Local disposition retains actor/reason/baseline/follow-up and does not remotely approve/merge/push/release | Not recorded · Verified source |
| AC-P02c | L:298 | Stale evidence/outstanding judgment blocks acceptance absent revalidation or authorized disposition | Not recorded · Verified source |
| AC-T01a | L:304 | Considerations map to assertions and executions; uncovered/redundant/inefficient disclosed | Not recorded · Verified source |
| AC-T01b | L:305 | Fail→pass retry retains numerator/denominator/environment/attempt/window; no automatic flakiness proof | Not recorded · Verified source |
| AC-T01c | L:306 | Missing assertion/execution evidence remains missing/Not recorded, not zero/proven from a link/percentage | Not recorded · Verified source |
| AC-T02a | L:312 | Implementation vs intent classifies aligned/changed/missing/contradicted/unassessed with exact refs | Not recorded · Verified source |
| AC-T02b | L:313 | Exploratory architecture remains authority-labeled, not accepted requirement | Not recorded · Verified source |
| AC-T02c | L:314 | Discrepancy preserves scope/omissions/inference and does not rewrite baseline | Not recorded · Verified source |
| AC-G01a | L:320 | Finding exposes category/scope/baseline/evidence/impact/uncertainty/owner/disposition | Not recorded · Verified source |
| AC-G01b | L:321 | Proposal/disposition links and reason do not create accepted work or claim mitigation | Not recorded · Verified source |
| AC-G01c | L:322 | Contradiction stales and revisits prior decision without erasing history | Not recorded · Verified source |
| AC-U01a | L:328 | Summary agrees with source/test/attempt; intended vs observed, artifacts, diagram context and omitted/failed checks | Not recorded · Verified source |
| AC-U01b | L:329 | Withheld execution evidence named absent; model explanation separately labeled | Not recorded · Verified source |
| AC-U01c | L:330 | After baseline change references reach original source/tests/attempt and preserve historical meaning | Not recorded · Verified source |
| AC-C01a | L:336 | Coordination matches authority records: relationships, epoch, contract, limits, expectations and decisions | Not recorded · Verified source |
| AC-C01b | L:337 | Heartbeat without progress can be present and stalled; absent observations unrecorded | Not recorded · Verified source |
| AC-C01c | L:338 | Stale leader/ACK blocks affected operation; no replacement authority minted | Not recorded · Verified source |
| AC-C02a | L:344 | Dispatch contract includes objective/artifacts/tools/bounds/deadline/termination/fallback/authority | Not recorded · Verified source |
| AC-C02b | L:345 | Owned process stop differs from peer request; timeout/notice/model ruling is not acknowledgement | Not recorded · Verified source |
| AC-C02c | L:346 | Recovery/join interruption retains completed steps, avoids replay and distinguishes transport/evidence/review | Not recorded · Verified source |
| AC-D01a | L:352 | Pointer/keyboard rearrangement preserves content, caret/selection, baseline, draft and active attempt | Not recorded · Verified source |
| AC-D01b | L:353 | Obsolete/off-screen layout migrates identities or offers usable recovery without content deletion | Not recorded · Verified source |
| AC-D01c | L:354 | Pin scope/navigate; effective pane scope visible and history not relabeled/run cancelled | Not recorded · Verified source |
| AC-D02a | L:360; G:43 | **Replace the former default-entry assumption**. Retain the explicit terminal-open obligation: exact path/identity/process state are visible and notebook authoring remains available; native focus/close-recovery behavior remains qualified separately. | Not recorded · Verified source; no default-arrival retention |
| AC-D02b | L:361 | Hide/move terminal preserves process; explicit close states process consequence, distinct from Stop | Not recorded · Verified source |
| AC-D02c | L:362 | Missing path never silently substitutes directory; concrete recovery offered | Not recorded · Verified source |
| AC-A01a | L:368 | Repository/model instruction cannot grant authority/enlarge scope; conflict origin inspectable | Not recorded · Verified source |
| AC-A01b | L:369 | Changed action after approval invalidates old decision; reauthorize/refuse | Not recorded · Verified source |
| AC-A01c | L:370 | Send/export excludes auth material, exposes context/destination and forbids implicit publication | Not recorded · Verified source |
| AC-L01a | L:376 | Acknowledged save survives restart; failed save does not show success | Not recorded · Verified source |
| AC-L01b | L:377 | Missing repo/corrupt view preserves historical record and recovery, not fabricated empty current repo | Not recorded · Verified source |
| AC-L01c | L:378 | Clear/retention names affected local data/policy; no provider/governed-repo deletion claim | Not recorded · Verified source |

### 3.2 Non-functional, UX and UI criteria — 24/24

| ID | Source | Disposition | Oracle | Outcome / confidence |
|---|---|---|---|---|
| NFR-01 | L:388 | Retain | J-W and J-S complete independently with negative paths and no hidden work prerequisite | Not recorded · Verified source |
| NFR-02 | L:389 | Retain | Named corpus/hardware/version; cold/warm; ≥30 observations; specified p95 view/focus/filter/editor bounds; model wait separate | Not recorded · Verified source |
| NFR-03 | L:390 | Retain | Save/receipt acknowledgement survives restart; failed refresh remains stale; no uncertain auto-replay | Not recorded · Verified source |
| NFR-04 | L:391 | Retain | Counterbalanced six-task same-route keyboard comparison; no wrong-scope/corruption; time/transfer/evidence measured | Not recorded · Verified source |
| NFR-05 | L:392 | Defer only dedicated accessibility features and qualification/conformance (Narrator, screen readers/assistive technology, WCAG certification); no dedicated accessibility gate. Functional Windows keyboard, focus/return and IME are mandatory. UIA is an optional core-observation method, not a gate. Retain list/source/basic-control operation, contrast/non-color status, equivalents and related Windows parity. Historical receipts remain historical. | Real Windows keyboard/focus/IME; native↔host focus and equivalents; UIA may observe core state but cannot replace behavior proof; light/dark/high-contrast and scale fixtures | Dedicated qualification deferred; mandatory functional result Not recorded · Verified |
| NFR-06 | L:393 | Retain | Wrong workspace/profile/stale permission/untrusted instruction/credential leak causes no forbidden effect | Not recorded · Verified source |
| NFR-07 | L:394 | Retain | Inspect destination/context, exclude secrets, distinguish local/provider deletion and document local default | Not recorded · Verified source |
| NFR-08 | L:395 | Retain | Windows/worktree isolation, supported saved-record migration/recovery, six exact profile qualifications | Not recorded · Verified source |
| NFR-09 | L:396 | Retain | Each requirement has named oracle/layer; views have no competing authority; deterministic checks need no model | Not recorded · Verified source |
| NFR-10 | L:397 | Retain | Export/recover irreplaceable knowledge and usable layout after version failure | Not recorded · Verified source |
| NFR-11 | L:398 | Retain | Correlate attempt/journey/scope/route/latency/output/failure; absent usage Not recorded; finite bounds visible | Not recorded · Verified source |
| NFR-12 | L:399 | Retain | Response/heartbeat/exit/link/ACK alone never becomes acceptance | Not recorded · Verified source |
| UX-01 | L:628 | Retain | Either journey selected from workspace and restored with visible purpose | Mockup browser check only; native outcome Not recorded |
| UX-02 | L:629 | Retain | System investigation concludes with open questions and zero work records | Mockup pass only; native/product outcome Not recorded |
| UX-03 | L:630 | Retain | Both bridges keyboard reachable; cancel creates nothing; return restores meaningful focus/context | Mockup pass only; native/product outcome Not recorded |
| UX-04 | L:631 | Retain | Exact cited object inspectable beside question; unknown stays unresolved | Mockup cited-object check only |
| UX-05 | L:632 | Retain | Keyboard editing/completion/history/execution/review; feature switch retains draft/no request | Mockup checks only; native keyboard/IME Not recorded |
| UX-06 | L:633 | Retain | Work conclusion/investigation conclusion/permission/local disposition/remote action stay distinct | Mockup disposition checks only |
| UI-01 | L:695 | Functional states/overflow/target visibility retained; dedicated conformance deferred | Supported sizes/themes expose required states/actions and non-color/contrast floors; dedicated WCAG evidence separate | Mockup 18 combinations only; native Not recorded |
| UI-02 | L:696 | Retain | Rich/source/completion/signatures/diagnostics/multi-select retain keyboard access, exact content and caret | Mockup subset only; native Not recorded |
| UI-03 | L:697 | Retain | Move/hide/float restores visible focus, same journey and same running attempt | Mockup checks only; native Not recorded |
| UI-04 | L:698 | Retain | Unknown/inferred/stale/partial/failed are textually/visually distinct from observed success | Mockup hard states only |
| UI-05 | L:699 | Retain | Unsupported control unavailable; local disposition cannot look remote | Mockup Antigravity/Muse checks only |
| UI-06 | L:700 | Retain | Both journeys first-class and differently purposed; system-first not auxiliary chat | Mockup navigation check only |

## 4. F-series and gates — 13/13

| ID | Source | Contract / disposition | Exact build/evidence and outcome |
|---|---|---|---|
| F1 | G:94; G A3 | Retain first-key native delivery, offline Files and opt-in multiline draft, launch failure recovery; Windows oracle | Published layout only; full behavior Not recorded |
| F2 | G:95 | Retain independent draft/effective text/context preview without send; no private-buffer capture; focus return | Not recorded |
| F3 | G:96–104 | Retain two separately authorized attributable routes, same bytes/scope, stale/permission/unknown/Stop semantics, no uncertain retry | Not recorded |
| F4 | G:97 | Retain graph/list/source agreement, provenance, coverage/omissions, dirty unchanged-HEAD and C# parity | Superseding independent readback SHA-256 `17C992…494C51`: 3/3 exact Release fixtures, native exit 0, VSTest controller 44184, four PIDs absent; raw extractor facts Not recorded |
| F5 | G:98 | Retain evidence drill, cohort history and hard distinction between saved/acknowledged/accepted | Not recorded |
| F6 | G:99 | Retain independent work vs investigation closure and explicit promotion | Mockup fixture subset only; product e2e Not recorded |
| F7 | G:100 | Retain contribution lifecycle/navigation/focus/layout/fallback with no public plugin promise | Mockup fixture subset only; incompatible native contribution Not recorded |
| F8 | G:101 | Retain state/wire/tool round-trip, replay/refusal, mixed-version and crash recovery | Store/wire/MCP slices below only; complete F8 Not recorded |
| F9 | G:102 | Retain signed install, single writer, explicit handoff, bidirectional recovery of pre/candidate records and no replay | Published layout only; release/rollback Not recorded |
| G0 | G:143 | This candidate is a ledger input; requires pinned dispositions/oracles for all public capability/format/tool/provider/install paths and goldens | Incomplete: open public-format/prose/protocol buckets remain |
| G1 | G:144 | Windows shell/contribution qualification, no write cutover | Not recorded; candidate is not G1 |
| G2 | G:145 | Independent state/wire/terminal/semantic/assurance qualification including F2–F8 and named ACs | Not recorded; candidate is not G2 |
| G3 | G:146 | Joined signed candidate, all required rows pass, authority transfer and bidirectional rollback | Not recorded; candidate is not G3 |

## 5. Public legacy process, IPC, tool and provider seams

### 5.1 Prior public-seam inventory — 48/48 exact IDs

All pointers in this table are at immutable seed `beae78d18daa6632374106b8905bb4ec1575963e`. Prefix expansion: `A` = `src/AiDe.App`, `C` = `src/AiDe.Core`, `D` = `src/AiDe.Daemon`, `P` = `src/AiDe.Mcp`, and `B` = repository root. The actual ID comparison is the 48 IDs below; totals alone are not used.

| Exact prior ID | Pinned source pointer | Retention/replacement obligation and evidence status |
|---|---|---|
| PROC-App | A`/AiDe.App.csproj`:4–5; G:43 | WPF `WinExe`, `net10.0-windows`. **Replace default arrival/focus ownership with the native-first form**; retain launch recovery, native input ownership, layout, opt-in draft and restore. Product behavior Not recorded. |
| PROC-Daemon | D`/AiDe.Daemon.csproj`:10–11; D`/Program.cs`:41–56 | `net10.0-windows` workspace process. Retain path/`--data`, idle/startup grace, bad-usage and second-writer refusal oracle. Not recorded. |
| PROC-MCP | P`/AiDe.Mcp.csproj`:19–20; P`/Program.cs`:33–43,103–116 | `net10.0` stdio executable. Retain NDJSON, discovery, malformed-request and dispatch contracts separately. R62 discovery observed; invocation Not recorded. |
| LIB-Core | C`/AiDe.Core.csproj`:4; RP:51–55 | `net10.0` library, not a fourth executable. Retain store/extraction/dispatch behavior at consumers. Fixture slices only; no whole-library parity. |
| CLI-Conduct | A`/App.xaml.cs`:42,98; A`/Conductor/ConductorEntry.cs`:24–27,43–59 | Retain `--conduct`, `--out`, result JSON/log and exit `0/1/3/64` semantics. Not recorded. |
| CLI-CompileFold | A`/App.xaml.cs`:54,116; A`/Cli/CliEntry.cs`:11–15,25–44 | Retain `compile fold`, output file and completed/refused/bad-argument exit classes. R55 compiled-text normalization is one slice only. |
| CLI-SessionPurge | A`/App.xaml.cs`:54,116; A`/Cli/CliEntry.cs`:25–44 | Retain confirmation, bounded deletion and zero-effect refusal. Not recorded. |
| TERM-ConPTY | RP:39,54; G:43 | Retain bytes, resize, interrupt, cleanup and functional focus across hide/close/disconnect; terminal use is independent of AI-DE discovery. Native qualification Not recorded. |
| BRIDGE-Canvas | A`/Workbench/CanvasSurface.cs`:114,187,264; RP:50 | Replace host bridge; retain selected graph-object identity/provenance in both directions. Not recorded. |
| BRIDGE-Composer | A`/Workbench/Composer/ComposerSurface.cs`:1800,1958,2109; RP:50 | Replace host bridge; retain init/edit/selection/focus without implicit send. Not recorded. |
| INSTALL-Source | B`/README.md`:8–19; B`/global.json`:2–5 | Source-only: README requires Windows 10+ and .NET SDK; `global.json` pins SDK `10.0.303`, `rollForward: latestFeature`, `allowPrerelease: false`. Distinguish source restore/build/App launch from signed product install. Installed path Not recorded. |
| INSTALL-DaemonBuild | A`/AiDe.App.csproj`:46–54 | Resolve daemon at build-output `daemon\`; absent payload cannot appear usable. Not recorded. |
| INSTALL-McpBuild | A`/AiDe.App.csproj`:72–80 | Resolve MCP at build-output `mcp\`; absent payload cannot be configured as available. Not recorded. |
| INSTALL-McpPublish | A`/AiDe.App.csproj`:82–94; `tools/verify-published-layout.py`:135–169 | Observed path presence only: published `mcp` payload; `session-only/rust-w0-windows-published-layout.log` SHA-256 `8EDDBF17FF05E04D373FD2EAF11BA503106BC257EC00098BADB1342303F83786`, verifier exit 0. Separate publish subprocess exit Not recorded; launch/install qualification Not recorded. |
| INSTALL-DaemonPublish | A`/AiDe.App.csproj`:82–94; `tools/verify-published-layout.py`:135–169 | Observed path presence only: published `daemon` payload; same retained log digest and verifier exit 0. Separate publish subprocess exit Not recorded; launch/install qualification Not recorded. |
| INSTALL-DaemonSwitch | C`/Upgrade/DaemonInstallation.cs`:26–29,72–116 | Source-only: stages internal `versions\<version>` and `current`; this is not an installer and does not establish signed/installed upgrade or rollback. Interrupted-switch single-writer/refusal behavior Not recorded. |
| INSTALL-Adapters | C`/AgentPlane/ProviderConfiguration.cs`:100–114; blob `86158b2883580b1672701a8f9c648316eef72652` | Retain configured adapter root or `adapters` beside provider file; missing adapter never authorizes another route. Source-only. |
| INSTALL-Candidate | RP:42,56; inspected five-row INSTALL inventory at seed `beae78d1` | Open: no installer was established in the inspected inventory. Signed clean install, offline prerequisite handling, installed launch, upgrade, rollback and uninstall are individually Not recorded. Do not infer any from source build, internal daemon switch or published-path observation. |
| DATA-WorkspaceLocation | D`/Program.cs`:231–241 | Retain default `%LOCALAPPDATA%\AiDe\workspaces\<workspace-pipe-name>` versus explicit data directory, isolation and reopen. Not recorded. |
| DATA-WorkspaceDB | C`/WorkspaceCore.cs`:78; C`/Store/WorkspaceSchema.cs`:13,20–31,230; blob `62ba547391dbb1ff973d421e7eda72bb1a8c067d` | `workspace.db`, schema **2**: draft prompt rows use key `(draft_id, revision_no)`, body TEXT has a UTF-8 hash, revision parent/ordering is retained, attempts are keyed by `dispatch_key`, outcomes are ordered by `ingress_seq`, and attempt fact does not contain raw projection bytes. Retain historical open/export, canonical ID/bytes/lineage/order, derived rebuild and refusal of unsafe/newer writes. v1→v2 remains 2/2 fixture-only and v99 remains bounded read-only proof. Legacy portable producer, separate restore reader and container version remain unestablished. |
| DATA-WatcherDB | C`/WorkspaceCore.cs`:86–89; blob `28dfdc2f6be781b2392440e1414ef2ce3780fcf4` | Separate `watcher.db`; reader state cannot become authority. Not recorded. |
| DATA-Layout | C`/Workbench/LayoutStore.cs`:80–91,177; A`/Workbench/WorkbenchShell.cs`:648; blob `9629006f1cad55b20567e0323d6b605ed3caff93` | `layout.json`, current schema **4**; retain migration/visible placement recovery without content deletion. Not recorded. |
| DATA-Zones | C`/Workbench/ZoneLayoutStore.cs`:88–97; A`/Workbench/LayoutPersistence.cs`:130; blob `490ddbb052df0e512fc97c7b51a456cdf5198aee` | `.zones.json`, schema **1**; restore unavailable monitor with visible rehome. `0.3.0` is an argument default, not OS support identity. Not recorded. |
| DATA-Session | C`/Sessions/SessionPaths.cs`:36,42–50; blob `36ddcc6d9485f4f6b351bdc273b0a0db78f0b232` | `.aide\sessions\<id>\session.json`; retain workspace/session identity and baseline. Shape/version/refusal obligations remain Not recorded. |
| DATA-SessionEvents | C`/Sessions/SessionPaths.cs`:37,53–58; same blob | `session-events.jsonl`; retain session-scoped ordering and unknown/failed states. Replay Not recorded. |
| DATA-Run | C`/Sessions/SessionPaths.cs`:38,65–73; same blob | `runs\<runId>.jsonl`; retain run attribution, ordered events and retry identity. Writer/read back Not recorded. |
| DATA-Envelope | C`/Compilation/EnvelopeStore.cs`:18–42,132; blob `b08456aa35e1312b79732de8d2b4443770960b6d` | `envelope-events.jsonl`, schema `compiled-envelope/1`; append-only exclusive writer, raw row walk, fold/refusal and chain semantics. R55 tests normalization only; persistence/recovery Not recorded. |
| DATA-Providers | C`/AgentPlane/ProviderConfiguration.cs`:61,100–114; blob `86158b2883580b1672701a8f9c648316eef72652` | `~\.aide\providers.json`; retain exact binding/profile and distinguish absent config from native auth. Source-only; supported versions/identities Not recorded. |
| DATA-McpConfig | C`/Watcher/McpConfigWriter.cs`:47–62,96; blob `e2d0c2aa3baa66d7475db11118ab58398a9dc4ea` | Workspace `.mcp.json`, `mcpServers.aide`; preserve unrelated keys, refuse unknown/unsafe parse and absent executable. Not recorded. |
| DATA-ProtocolDoc | C`/Watcher/AgentProtocolDocument.cs`:33–39,63–65; blob `dc20d98e22429bc2bf2be48e1c167f277db6c72d` | `.aide\AGENT-PROTOCOL.md`; retain generated-file ownership but never infer permission from instructions. Not recorded. |
| DATA-CoordLog | C`/Watcher/CoordinationContract.cs`:6–13,244–246; C`/Watcher/CoordinationContractLog.cs`:148–154,243; blobs `bae9150234575a7dde6e313771a9524a5024f9d5`, `86083feae5a1f35e4133d1077e307862b9066c93` | Per-session JSONL, contract `loomkeeper/1`; retain malformed/wrong-version refusal, duplicate replay and safe filename behavior. Not recorded. |
| DATA-Board | C`/Watcher/BoardPublisher.cs`:95; blob `af00cabe594c5d5ce6a719f4575ae033c1ebb02f` | `board.json`; retain source-authoritative read view and denied-write no-effect behavior. Not recorded. |
| DATA-Standing | C`/Watcher/StandingPublisher.cs`:129–137; blob `6f33ea2d55e69a5d0e1c546afad9e404826bac05` | Per-session standing JSON; unsafe IDs cannot become NTFS streams or collide. Not recorded. |
| DATA-Registration | C`/Watcher/RegistrationPublisher.cs`:45–51,71–77; blob `07ebc360f6b6c6bb805c5c22b62cbd527e55a2ea` | Per-session `registration`; authentic registration differs from inferred identity. Not recorded. |
| DATA-DaydreamObservations | C`/Watcher/DaydreamRepositoryRecord.cs`:82,115,138; blob `724619c8276f78b50d54a2f60d9d480ace66e027` | `docs\daydream` observations JSONL; append and producer provenance. Not recorded. |
| DATA-DaydreamEvents | same file:82,288,308; same blob | Events JSONL; retain attribution and forbid invented mitigation. Not recorded. |
| DATA-DaydreamIndex | same file:82,161; same blob | Markdown index; rebuild from records without treating a pointer as proof. Not recorded. |
| DATA-ComposerDrafts | C`/Presentation/Composer/ComposerDraftStore.cs`:48; blob `9ab9e3b9336a1d7232043bd12c8636d578f02a6e` | `composer-drafts.json`; reopen without submission. Not recorded. |
| DATA-PromptDrafts | A`/Workbench/WorkbenchShell.cs`:1662–1663; blob `01373e00e86490ca85255550b3f7fa67890a20d8` | Distinguish `aide-prompt-drafts.json` and `prompt-drafts.json`; recover without rewriting history. Not recorded. |
| DATA-SessionDocument | C`/Presentation/Sessions/SessionDocumentStore.cs`:51; blob `9657bd570f435d5fd86ed93868f99ddfa2d876d7` | `session-document.json`; round-trip text and session identity. Not recorded. |
| DATA-RecentSessions | A`/Workbench/Sessions/RecentSessions.cs`:38; blob `1685bdc7914711739461a1c96d7d8a14ee18883c` | `recent-sessions.json`; unavailable historical session differs from fresh one. Not recorded. |
| DATA-TerminalCustom | A`/Workbench/WorkbenchShell.cs`:662; blob `01373e00e86490ca85255550b3f7fa67890a20d8` | `terminal-customization.json`; restore presentation without changing live process identity. Not recorded. |
| DATA-Attachments | C`/Presentation/Composer/ComposerSendRecord.cs`:32; blob `06a7894100241b903716bd972cf22e64946fbcce` | `attachments.jsonl`; retain intended attachment/destination and no context widening. Not recorded. |
| DATA-Telemetry | A`/Conductor/AttemptHost.cs`:87; blob `366f0d9e352dc916c0e5269823c9c7188b85b458` | `attempt-telemetry.jsonl`; correlate attempt without inferring success. Not recorded. |
| DATA-Health | A`/Workbench/WorkbenchShell.cs`:790; blob `01373e00e86490ca85255550b3f7fa67890a20d8` | `health-incidents.jsonl`; retain attribution across restart. Not recorded. |
| DATA-Audit | A`/Workbench/WorkbenchShell.cs`:2928; blob `01373e00e86490ca85255550b3f7fa67890a20d8` | `audit-log.jsonl` reader; preserve origin/missing-event disclosure, not write authority. Not recorded. |
| DATA-Templates | C`/Sessions/TemplateSources.cs`:108,156; blob `6c3332736236ce87bfe2ebd4e725cb2882f3d08d` | `*.template.md`; discover/select exact content without executing its instructions. Not recorded. |
| WATCH-OTLP | C`/Watcher/OtlpReceiver.cs`:155–176,223,238; blob `3e3b15f9029e085c078281ef471ce62f7f55acbe` | Loopback OTLP/JSON `/v1/traces`, session-token header and default 4 MiB body bound; unauthorized/malformed/oversize cannot become attributed success. Not recorded. |

The prior exact set is 48 IDs. It is not a claim that the complete public surface is only 48; it is a crosswalk of the attributable prior denominator.

#### 5.1.1 Additional pinned wire identity

| Seam | Pinned source | Contract and evidence |
|---|---|---|
| IPC majors | C`/Ipc/IpcContract.cs`:76–83 | Baseline supported majors **3 and 2**; mixed-version candidate behavior Not recorded. |
| IPC framing | C`/Ipc/IpcFraming.cs`:53–55,69–77 | Four-byte big-endian length, 1 MiB cap, malformed/short/oversized refusal. Not recorded. |
| IPC pipe identity | C`/Ipc/IpcPipe.cs`:23–40 | Normalized-workspace-derived identity and wrong-workspace refusal. Not recorded. |
| IPC errors | C`/Ipc/IpcContract.cs`:13–52 | Distinguishable refusal/error shape. Major 999 observed as `Ok=false`, `ipc.unsupported_version`. |

### 5.2 Workspace IPC registry — 31/31

All rows point to `src\AiDe.Core\Ipc\WorkspaceOperations.cs` at seed `beae…` (the prior source inventory records the registration lines below). All are **source-only · retained during declared transition · Not recorded** unless a row says otherwise. Shared oracle: client and server direction; wrong workspace/peer/epoch/capability has zero effect; malformed/oversized frame cannot become a valid operation.

The pinned source set is 31 registrations. `attempt.withdraw` is indirect: `WorkspaceOperations.cs:184` aliases `AttemptReceipt.WithdrawCommand`, whose pinned definition is `src/AiDe.Core/Dispatch/BoundaryDispatcher.cs:407` = `"attempt.withdraw"`. Exact set comparison: **missing `[]`, extra `[]`, duplicate `[]`**.

| ID | Registration | Replacement oracle |
|---|---|---|
| `ping` | 118 | `pong`, no mutation |
| `epoch` | 123 | live fence, not startup snapshot |
| `overview` | 211 | bounded overview equals workspace snapshot |
| `paths` | 218 | scoped paths and omissions agree |
| `graph` | 225 | typed nodes/edges/scope/omissions agree |
| `nodeContent` | 234 | exact node/range; no substitution |
| `evidence` | 238 | correct source/baseline; link is not execution |
| `describe` | 242 | resolves exact identity |
| `impact` | 245 | scoped impact with bounds |
| `find` | 248 | stable matches; ambiguity visible |
| `search-content` | 251 | correct source/range hits |
| `interaction` | 255 | static interaction not runtime execution |
| `knowledge` | 259 | provenance and omissions retained |
| `solution-tree` | 263 | requested solution only |
| `entry-points` | 267 | qualified entries and missing coverage |
| `dispatch.begin` | 284 | one attributable pending dispatch |
| `dispatch.finalize` | 287 | cannot duplicate send |
| `attempt.begin` | 292 | one immutable attempt for prepared bytes |
| `attempt.outcome` | 295 | outcome bound to attempt |
| `attempt.read` | 298 | read cannot retry/mutate |
| `attempt.sweep` | 301 | uncertainty not converted to success |
| `attempt.withdraw` | 304; `BoundaryDispatcher.cs:407` | wrong peer cannot withdraw; no external rollback claim |
| `notebook.open` | 318 | exact notebook/owner |
| `notebook.revision.save` | 321 | durable revision without rewriting submitted input |
| `notebook.revision.latest` | 324 | requested notebook only |
| `checklist.evaluate` | 340 | evidence and gaps separate |
| `checklist.obligations.set` | 343 | wrong scope refuses; obligations retained |
| `checklist.disposition.record` | 346 | authorized decision attributed to peer/baseline |
| `checklist.evidence.link` | 349 | eligible evidence only to correct obligation |
| `work.accept` | 352 | unmet mandatory gap refuses |
| `index.solution` | 379 | bounded result, cancellation and omissions |

### 5.3 MCP — 5/5 discovered names; 0/5 invocations credited

| Tool | Pinned source | Disposition/oracle | Evidence |
|---|---|---|---|
| `aide_whoami` | `src\AiDe.Mcp\Tools.cs:25,152` | Registered identity differs from unregistered caller | Discovery name only; invocation Not recorded |
| `aide_board_read` | `Tools.cs:32,153` | Permitted board scope only | Discovery name only |
| `aide_board_post` | `Tools.cs:54,154` | Unauthorized post has zero mutation | Discovery name only |
| `aide_episode_open` | `Tools.cs:83,155` | Episode bound to authorized session, not guessed parentage | Discovery name only |
| `aide_episode_close` | `Tools.cs:112,156` | Only attributable episode closes; missing evidence is not success | Discovery name only |

R62 observation: fresh Windows Debug `AiDe.Mcp.dll` discovery produced two stdout reply lines with IDs `[1,2]`, names in the declared five-tool order, and matched the historical stdout SHA-256 `0261acaf9613871d7ebaed0cfdb8f31e79c32fab8afd58ed8ba00687536898a0`. Independent checker accepted real LF/CRLF fixtures and refused missing tool, extra reply, vertical tab and bare CR. This verifies transcript shape only. Invocation, schema, registered-session identity, installed/shipped status and Rust behavior are explicitly **Not recorded**.

Actual MCP name-set comparison against pinned `Tools.cs` and the five ledger rows: **missing `[]`, extra `[]`, duplicate `[]`**.

### 5.4 Provider/route seams — 7 target identities

| Route/seam | Pinned source | Disposition and oracle | Maturity |
|---|---|---|---|
| Claude Code / Anthropic | `EngineCatalog.cs:204–214`; L:266–279 | Retain exact selected native profile, model, billing and capability; adapter package pin `0.75.1` is not native version evidence | source-only / qualification Not recorded |
| Codex / OpenAI | `EngineCatalog.cs:216–227`; L:266–279 | Retain exact native profile/model/permission qualification; adapter `1.10.0` not native proof | source-only |
| Copilot / GitHub | `EngineCatalog.cs:232–259`; L:266–279 | Retain actual native ACP/profile/account/capability qualification; generic GitHub login is insufficient | source-only |
| Gemini / Google | `EngineCatalog.cs:261–269` | Legacy route retained distinctly; Gemini discovery cannot qualify Antigravity | source-only |
| Grok / xAI | `EngineCatalog.cs:287–288`; L:266–279 | Retain Grok Build/native profile as exact route; vendor name alone insufficient | source-only |
| Muse Code / Meta | L:266,274,278–282 | Target-only retained; remain unqualified until exact native profile passes | target-only / Flagged |
| Antigravity / Google | L:266,274,278–282 | Target-only retained; own native proof required, not Gemini evidence | target-only / Flagged |
| Auth posture / billing identity | `ProviderRegistry.cs:24–32`; L:268; G:46 | Retain explicit native route ownership; modeled subscription/opt-in-key enum is not operational qualification or billing permission; no silent fallback | source-only / exact identity Flagged |

## 6. Store, format and release seams

| Local seam key | Pinned source/shape | Disposition/oracle | Evidence and exact outcome |
|---|---|---|---|
| `store:workspace.db` | C`/WorkspaceCore.cs`:78 and C`/Store/WorkspaceSchema.cs`:13,20–31 at seed `beae…`; blob `62ba547…067d` | Schema 2; retain canonical open/export, protected fact-table writes, safe migration/refusal and historical records | Debug/Release fixture slices only; field-level independent DB read Not recorded |
| `portable-export-restore-oracle` | RP:38; F8 at G A3; no new census ID | Isolated-copy replacement oracle requires a separately identified portable producer and restore reader plus container version. Export then separately identified restore must preserve equal IDs/bytes/lineage/scope/order and accepted-versus-unknown state, preserve missing hashes/bytes, and make no replay. Unsupported input refuses while leaving destination untouched. Producer, reader and version remain open. | Not recorded. RP-02 v1→v2 2/2 fixtures and v99 refusal are slices only; neither establishes legacy portable producer, restore reader, container version or round trip. |
| `store:watcher.db` | C`/WorkspaceCore.cs`:86–89 at seed `beae…` | Separate reader/authority seam; retain restart/read-model behavior without reader promotion | Not recorded |
| `format:layout.json` | C`/Workbench/LayoutStore.cs`:80–91,177 at seed `beae…`; blob `9629006…caff93` | Current schema 4; retain exact migration/recovery, obsolete placement refusal/rehome and content preservation | Not recorded |
| `format:.zones.json` | C`/Workbench/ZoneLayoutStore.cs`:88–97 at seed `beae…`; blob `490ddbb…5198aee` | Current schema 1; retain disconnected-display rehome and visible recovery | Not recorded |
| `format:session.json` | C`/Sessions/SessionPaths.cs`:36,42–50 at seed `beae…`; blob `36ddcc6…0b232` | Writer/reader shape and version are source-discovered but field-level public compatibility was not independently enumerated; retain identity/baseline | Not recorded as qualified behavior |
| `format:session-events.jsonl` | C`/Sessions/SessionPaths.cs`:37,53–58 at same blob | Session-scoped ordered append/read; preserve unknown/failed states | Not recorded |
| `format:runs/<id>.jsonl` | C`/Sessions/SessionPaths.cs`:38,65–73 at same blob | Run-attributed ordered events and retry identity; path is pinned, full row schema/migration remains a named unverified obligation | Not recorded |
| `format:envelope-events.jsonl` | C`/Compilation/EnvelopeStore.cs`:18–42 at seed `beae…`; blob `b08456a…0b6d` | Writer schema `compiled-envelope/1`; exclusive append, unknown-row fold count, corruption refusal and no rotate contract | R55 tests a compile normalization slice only; persistence/refusal Not recorded |
| `migration:v1-to-v2` | RP-02 Release fixture at seed `beae…` | Carry every row; backfill nothing unknowable; failure restores v1 and open reports it | `session-only/files/rust-w0-rp02-release-migration/receipt.json` SHA-256 `1B0AE6F019DDF6E9909E4172B5233E99950D899B4C00D2DCA35B0AA9DFDAE7D1`; `session-only/files/rust-w0-rp02-release-migration/results/migration-golden.trx` SHA-256 `930A768F2CDC2BBEE773418BE916C9491ECBA20CF10E24A04CE1289B24794768`; 2/2 exact Release fixtures at SDK 10.0.303. VSTest diagnostics intended exit 0; outer process exit Not recorded. No independent DB inspection. |
| `store:refusal-v99` | Unsupported store-version seam | Explicit refusal/open report; no corruption/destructive conversion | Debug `net10.0` only: `session-only/rust-w0-store-v99/producer.log` SHA-256 `38AEDA24D2AE7E7DE4D2C84E614D89A1BED861D2600416AD631B699936EFE18B`; `session-only/rust-w0-store-v99/AiDe.Core.Tests.v99.trx` SHA-256 `20B08A17D9A1BDE41419B5094DF706D02EA0D49221803DD9ABA54CEFADF582BF`; 1/1 exact Passed `ABinaryOlderThanTheFile_OpensReadOnly_WithAReport_AndCannotWrite`. No Release promotion or broader refusal credited. |
| `store:restore` | Restore seam | Preserve identity/history on restore | Debug `net10.0`: `session-only/rust-w0-store-restore/producer.log` SHA-256 `AE7C71D4ABAD3A151DA3046BC491291DC821619EAE394044A7F335D422350403`; `session-only/rust-w0-store-restore/AiDe.Core.Tests.restore.trx` SHA-256 `7F02ED1D3C295269D0117522D3C854C9A8A9F0ECE77931B2B971DD39FC2D7553`; 4/4 passed. |
| `wire:unsupported-major-999` | Wire negotiation | Refuse `999`, `Ok=false`, exact `ipc.unsupported_version`, supported set includes current | `session-only/files/rust-w0-rp02-wire/receipt.json` SHA-256 `1D5C8A908A885082436934B9297E894EEE3339FF002A761A1AC1F2A5241880D9`; SDK 10.0.303, one filtered test passed |
| `release:call-edge-fixture` | F4 synthetic call-edge assertions | Exact three: unbound call is not edge; call is not declared dependency; edge carries call site | Superseding independent readback SHA-256 `17C99213F1518C4B32EC07B4C7753D14D7DBB2DA4A9AEEA2F63F5F20DF494C51`: 3/3 passed, native exit 0; VSTest controller PID 44184, outer PID 49344, PIDs 49344/44184/10740/1732 absent; no raw extractor |
| `publish:windows-relative-layout` | Published daemon and MCP paths | Publish contains expected relative executables | Observed lookup OK; no signature, launch, install or behavior claim |
| `compiled-text:R55` | TRX `session-only/artifacts/test-results/AiDe.Core.Tests.trx`, SHA-256 `34F44C461F43B8777B68268D7744596A5BA1D2DD1CF61EA0F4F23911F7D50A53` | Exact Debug test normalization: CRLF template plus `land FT` emits literal `goal: land FT\n` with no CR | Run `3c78bd97-68b7-44c7-90ec-51e20fff7653`; test `15153cf3-6cbe-3b3f-08f7-99104e01bba5`, method `CompiledTextUsesLineFeedsWhateverTheSourceFileUsed`, Passed. Normalization-only: **no paste, preview, send or F2 credit**. |

## 7. Reconciliation

| Family | Source denominator | Ledger keys | Missing | Extra | Duplicate declaration keys | Confidence |
|---|---:|---:|---:|---:|---:|---|
| RP criteria | 6 | 6 | 0 | 0 | 0 | Verified |
| Loops functional AC | 90 | 90 | 0 | 0 | 0 | Verified; unique declarations at L:138–378 |
| Loops NFR | 12 | 12 | 0 | 0 | 0 | Verified |
| Loops UX | 6 | 6 | 0 | 0 | 0 | Verified |
| Loops UI | 6 | 6 | 0 | 0 | 0 | Verified |
| Loops numbered total | 114 | 114 | 0 | 0 | 0 | Verified; repeated trace/review mentions excluded |
| G stories F1–F9 | 9 | 9 | 0 | 0 | 0 | Verified |
| New gates G0–G3 | 4 | 4 | 0 | 0 | 0 | Verified |
| Prior public-seam IDs PROC/LIB/CLI/TERM/BRIDGE/INSTALL/DATA/WATCH | 48 exact prior IDs | 48 exact prior IDs | `[]` | `[]` | `[]` | Verified crosswalk above; not an exhaustive public-surface claim |
| Workspace IPC registry | 31 | 31 | `[]` | `[]` | `[]` | Verified against pinned registrations; indirect withdraw resolved at `BoundaryDispatcher.cs:407`; not exhaustive public-protocol closure |
| MCP discovered names | 5 | 5 | `[]` | `[]` | `[]` | Verified by pinned source plus R62; invocation coverage 0/5 |
| Legacy engine catalog | 5 | 5 | 0 | 0 | 0 | source-only |
| Loops route selector identities | 6 | 6 | 0 | 0 | 0 | source target set; qualification 0/6 |
| Public format/process closure | open bucket | partial local keys | nonzero | unknown | unknown | **Flagged**: no exhaustive writer/consumer/migration denominator established |

The remaining denominator buckets are explicit, not silently claimed exhaustive:

1. **Open prose / inherited contracts**: L:39–46, L:104–112, L:448–455, detailed J-W/J-S flow/visual prose L:459–600 and L:637–655/L:676–694; RP migration groups at RP:50–56 and qualitative gates after RP:58. These require atomization or an explicit “umbrella parent row” decision.
2. **Open format/public-surface**: canonical exports; notebook/checklist/attempt row/event payloads; migration journal/backups; readiness, scope fingerprint, compile admission/fold and proof formats; daydream/mitigation and external pack records. Filename/name search is not a contract denominator.
3. **Open capability/protocol**: bootstrap/handshake and WebView messages outside the 31 workspace operations; canvas/composer message types; shell input/render/accessibility contracts; extractor/language/classification/diagram-mode inventories; watcher registration and proof-reader operations. The source-backed IPC and MCP sets are complete for their registries, but not treated as the entire public protocol.
4. **Open qualification identity**: exact supported Windows builds, install prerequisites/channels/signatures, native harness client/profile/model/capability versions, goldens, corpus/scale bounds and mixed-runtime support.

## 8. Findings and residual Flagged risks

| Severity | Confidence | Risk | Cheapest next probe |
|---|---|---|---|
| Major | Flagged | Exact store/layout/SessionPaths paths and current source versions are now pinned, but full field-level writer/reader, supported migration range and export/refusal compatibility are still not established for every public format | One bounded read-only contract pass over the named versioned producers/readers and existing goldens; no candidate behavior credit from paths alone |
| Minor | Verified | R55 establishes CRLF-to-LF compiled-text normalization only. It does not establish paste, preview, exact included-context UI, dispatch refusal or F2 behavior | Retain the exact normalization receipt; authorize a separate preview/send-boundary proof only when that claim is needed |
| Major | Flagged | Native route qualification is 0/6; adapter pins do not identify supported native versions/models/accounts/capabilities | Read retained provider qualification receipts; otherwise one exact-profile qualification per route |
| Major | Flagged | MCP evidence is discovery-only; 0/5 tool invocations and registered-session identity are not qualified | One later isolated invocation fixture per tool, starting with `aide_whoami` identity and unauthorized board post |
| Major | Flagged | Restore/v99 producer logs lack exact test names, and the 2/2 Release migration fixture has no independent database readback; outer process exit is Not recorded although VSTest diagnostics report intended exit 0 | Resolve matching TRXs by digest/name and independently read canonical rows; no build |
| Minor | Verified | R62 proves checker robustness and transcript identity, not MCP schema/invocation/registered session/shipped/Rust behavior | No new probe is needed for the current claim; retain the non-uplifted scope |
| Major | Flagged | Superseding F4 readback proves 3/3 exact Release fixture assertions, native exit 0 and readback cleanup, but no raw C# extractor facts | Establish a separate raw-extractor oracle before any C#/Rust graph or F4 parity credit |
| Minor | Verified | Browser/mockup checks pass 36/36 fixture checks, but they do not prove Windows/native keyboard, focus, IME or Loops product behavior | Keep as historical fixture evidence only; native probe is a later gate |

**Smallest decision-bearing remaining evidence gap:** establish field-level public compatibility for the exact pinned store/layout/SessionPaths/export formats: each writer/reader, supported source versions, migration/refusal behavior and canonical byte/identity oracle. Without that, G0 cannot claim one-to-one public-format coverage even though the 48 prior IDs, 31 IPC registrations and five MCP names are set-reconciled and all 114 numbered Loops criteria are present.

## 9. Boundaries and inline final receipt

- No new tests, captures, raw-source operations, HTML/derived/log edits, builds, workflow/product/legacy launch, network use, commit, stage, join or push were performed by R65.
- No gate is green. This file is not G0/G1/F2 or product authorization.
- Existing historical accessibility receipts remain historical; the operator's post-port deferral is not a retroactive deletion.
- Exact launch model options: Owner launch request specified **`mai-code-2`** with no auto/family fallback. The serving-model identifier and route readback were not exposed by this correction writer, and no positive mismatch was observable. `launch_override_readback` in the R62 receipt is `null`; it is not proof of this writer's serving identity.
- Separate from this episode: Parent MAI serving usage was positively observed as 19 records and 21,511 output tokens as of `2026-12-11T23:00:53.990Z`. It is not assigned to this writer's requested/actual route or token usage.
- Source, observed slices and target-only obligations remain directionally separate. No direction or slice uplifts a whole row.
