---
id: coordination-cli-qualification
title: "Rust CLI++ validation ledger and open release qualifications"
type: plan
status: in-review
owner: "@timianmalloo"
tags: [rust, workbench, coordination, windows]
links:
  - { to: coordination-cli-interop, rel: relates-to }
  - { to: spec-rust-workbench-execution-goal, rel: implements }
  - { to: proof-cli-delivery, rel: relates-to }
review-by: "2027-01-15"
summary: >-
  Local product behavior, verification boundaries, task-level resource measurements and evidence needed to promote the Windows developer build.
---

# Development delivery and release qualification

Use the [operator guide](../../docs/proof/cli-delivery.md) to launch the workbench or reproduce the synthetic exercise. The [original census](../../docs/proof/rust-baseline-g0-census.md) remains dated. Its 114 rows are 90 functional criteria plus 12 nonfunctional, six UX and six UI requirements. The tests below are evidence for the listed behaviors. No row count, test result, or model statement grants a release.

## Execution and ownership

The Owner is GPT-6.3 Astra at xhigh. GPT-6.2 Sol coordinated the work because the requested 6.3 Sol was unavailable. The primary owns integration and shared dispatch. Workers own separate source paths in separate checkouts. Concurrency is capped at three coding workers. The primary compares claims against observed process state. Historical registers are append-only. Canonical audit, derived views and release receipts are primary-owned.

The plan started with independent source, runtime and assurance slices. The next group characterized original peers, read contracts and closed data copies. After readback, mutation tests used a separate opt-in listener. The final group joined authoring, local route control, review decisions, profile inventory, evidence and retention. Corrective checks crossed the primary dispatcher, child processes, original readers and visible terminal. The new worker trees were closed after matching their patches and retaining their commit identities.

## Product checks

| Wave and requirements | What ran | Qualification still needed |
|---|---|---|
| W0 · G0 and reference | Frozen input census, two exported original peers, original store readers and Windows reference test recount. Original pin and schema details are in [the mixed-version plan](../../docs/coordination/cli-interop.md). | Preserve original evidence gaps. The historical census cannot prove a new candidate. |
| W1 · F1, F2, RP-01, RP-03 | Real ConPTY launch, native first input, backspace, Unicode, resize, unsent-line return, sibling failure, nested tools, ephemeral notebook save and reopen, new console path refusal and independent shell lifetime. | Clean offline operating system, functional IME composition, actual desktop clipboard round trip, different display scales and themes. |
| W2 · F4, F8, RP-02, RP-04 | Six scoped language/markup readers, graph/list/source agreement, file freshness, private roots, change notices, bounded omissions. Real v2 and v3 mixed-process reads and separately admitted v3 writes on copies. | Extraction is bounded and incomplete. No claim of compiler-level semantic parity or compatibility with operations outside the tested set. |
| W3 · F2, F3, RP-03, RP-05 | Saved scope, separately granted local routes, exact input hashes, child containment, unknown outcomes, stale edits, revocation, interrupted responses, explicit retry, queued successor, separate Stop and follow. Six target families inventoried. | Version, sign-in, billing route, permitted model, capacity and permission handling are independent. Unsupported controls remain unavailable. |
| W4 · F5, F6, F7, RP-05 | Intent, investigation and return, explicit assignment, packet revalidation, TRX, assertion traces, coverage, evaluations, proof evidence, drift, risk history, review decisions, coordination, saved focused views. | Risk histories use admitted producer evidence. The inspector does not own a fleet. A focused terminal layout cannot certify graphical floating or multimonitor restoration. |
| W5 · F8, F9, RP-06 | Offline copy recovery, stale and competing writer refusal, receipt replay, rollback with new records, bounded export, detached review, copy-only clear and development packaging. | A trusted publisher, exact signed package, clean-machine rehearsal, live workspace admission, approved retention policy and a separate broader release and retirement decision. |

## Joined functional evidence

| Acceptance family | Evidence an operator can check |
|---|---|
| J01, B01–B02, S01–S03 | Work preserves its obligation and notebook state across an investigation. Findings retain citations, contrary evidence, open questions and revised conclusions. Attach explicitly or create a separate linked review assignment. The PR viewer alone creates no work. Private or withdrawn citations suppress dependent content. |
| W01–W03, A01 | One saved notebook supplies the editable intent. Prepare requires the selected work, current revision, declared scope and applicable fields. The comparison preview exposes local bounds. A saved entry, prepared request, route receipt, obligation and acceptance are distinct facts. Local review-decision acceptance never closes implementation gaps or grants another action. |
| E01–E04 | Source and rich projections, outline and folding, literal search, explicit completion and selection, ambiguous symbols, caret insertion, repeated edits and disjoint Unicode ranges, stale previews, one undo, drafts and branches. Scope selectors retain exact UTF-8 byte offsets. References are literal unless a context file is explicitly selected. |
| R01–R03 | Linked retries preserve the prior result and require a new grant. Queued follow-ups wait for the parent. Status and follow use bounded reads. Raw output is subject to the disclosure policy. Unsupported steering and absent usage or reasoning summaries remain explicit. |
| H01–H02 | The selected executable is pinned by identity and bytes. Local observations are separate from a deliberate native status request. The observed Codex and Claude native sign-in statuses do not establish any model or billing entitlement. |
| P01–P02 | A manifest and packet pin the base and head. Their hashes are rechecked against the work entry before a local decision. A source edit or substituted packet marks the old assessment historical and blocks the affected operation. Mandatory judgment remains visible. |
| T01–T02, G01, U01 | The worthiness view retains a failed first attempt and successful retry. The trace control exercises both a passing and a failing oracle. A green test alone cannot fill an unmapped consideration. Drift and summaries distinguish scope, evidence, omission and stale lineage. |
| C01–C02 | The actual checkout reported the same leader and epoch as the coordination tool. The fixture exercises relationship, heartbeat, progress, stale evidence, control ownership and recovery. Absent signals remain unrecorded. Dispatch and Stop are explanatory controls routed to the owning system. |
| D01–D02, L01 | Keyboard selection, pinning, order, display height, unavailable-view fallback, explicit terminal close, draft preservation, historical inspect and export-copy-only clear. A restored Source pin needs the matching capture. The full original journal is outside entry export scope. |

### Cross-cutting acceptance

Functional, fault and privacy controls cover NFR-01, 03 and 06–12 on the supported paths. NFR-02 performance measurements are development observations. NFR-04 requires matched, counterbalanced tasks with representative keyboard users. Automated sessions cannot provide those user comparisons. Dedicated accessibility qualification under NFR-05 follows the operator deferral. The six UX and six UI checks remain subject to that boundary and the native Windows interaction qualifications above. No claim of GUI parity, accessibility conformance or superiority over a native CLI follows from the local tests.

### Direct observations

* On the assembled development build, the workbench recorded a saved revision and a separate preparation. The two installed Ollama models reported the same 70-byte effective input digest, `d115c32ea07221f518d85f9aa5142383e6405b570c0ea49bff8fb5da4b2d6cf3`. The application matched the Qwen 2.5 Coder 7B and Llama 3.2 3B weight digests. Navigation preserved scratch text, baseline and obligation. After restart both route slots still reported completion against entry 7 revision 2. The exported investigation reopened after its original directory was moved. The first driver expected the word “saved” for an attachment. The emitted event said “attached”. Readback resumed from that committed event without resending.
* A private synthetic exercise displayed both Windows confirmation dialogs. Automation checked the exact process, unique exercise marker, policy and scope, then exercised the two choices independently. The receipts at sequences 3 and 4 concern only that exercise. Neither is an operator decision for any actual work.
* The OS denied a separate clipboard window station. The native text reader was exercised twice on the same owned movable Windows memory handle, including supplementary Unicode, CRLF and command-like text. The test did not inspect or overwrite the interactive clipboard. Only the en-US keyboard was configured. No IME or paired human result has been inferred.
* The full run on `41b8561b` returned 459 passes and no failures. Six ignored test entries are process helpers invoked by parent tests. The seventh, a pinned copy of the dated 3,123-case Core result, passed separately. The Owner cleared the subsequent profile and evidence-currentness corrections after 141 focused passes.
* The earlier reference run reported 1,275 App passes and 3,122 Core passes. Four App cases and one Core case were marked NotExecuted in the individual TRX rows. The 2,931 portable and 192 nonportable Core tests partition the 3,123 cases and must not be added again.

## Final integrated developer checks

The exact Rust tree 677f11e4b80d8cbdeba8657025757218c60aa469 passed 466 all-target tests. Seven entries were ignored by the default invocation, six of them parent-driven helpers. The remaining dated capture passed separately. The final release build also passed the mixed matrix and the 70-byte dual-model exercise from beginning to end. The portable installation exercised native package unpack, hash and alias verification, upgrade, rollback, changed-payload refusal and removal. See the operator guide for the build identifiers, timings and launch procedure.

The local portable ZIP has SHA-256 B1D12119E482FC7F2B6FD0C08C976430EA599E35F037A0B8E8AB9CD6936226B7. All files matched after extraction. The exercise was repeated from the extracted folder. It resolved one typed Rust call, retained the missing overflow consideration and matched the pinned packet to assignment 8. The ZIP is local to the validation machine. Rebuilds can have different digests.

## Corrections and retests

A profile replacement refusal once left its predecessor eligible. The corrected selector clears first. Nine rejected replacements submitted zero probes. A timed-out native status process now reports Not checked and keeps exclusive supervision through natural completion. A separate process confirmed the probe slot was busy. Normal CLI exit can wait indefinitely for a hung vendor executable. Forced OS or process shutdown can still interrupt it.

The original checklist treated an undispatched preview as execution evidence. A recorded intent without an outcome, a preparation, a matching completed observation and historical evidence now have distinct labels. An assignment is checked against its own original base, head, manifest and packet before and after local confirmation. A packet replacement under the same baseline name is refused.

The next full App run recorded 1,274 passes, four NotExecuted and one failure in the WPF Open Log focus assertion. Three separate process reruns of that exact case passed. The independent full rerun and subsequent integration App run each recorded 1,275 passes and four NotExecuted. The first result remains recorded. The verification runner counted all 1,279 cases even in the failed run, which is why the individual outcomes were read.

The full Core reference run reported one failure in AJournalBeingRewritten_IsNeverObservedHalfWritten. It saw one null read. The implementation can return null for an absent file, a JSON error or an I/O error, so the cause is unresolved. The same case passed in the portable partition and in a fresh full Core run. The complete recount then passed the no-upward-drift check at merge d87098e2 without a source, test or threshold change.

Across the final complete App and Core runs, 4,397 passed and five cases were skipped. A separate original-daemon projection over the exported repository passed the knowledge-mode check. Both foreground-gated WPF shortcuts declined to send input to a different window. The real Claude execution lane and Windows file symlink case remain unverified. Existing junction refusal is distinct from a file symlink. The signed package and live workspace remain outside the authority of these tests.

## Remaining release work

| Evidence or decision | How to resolve it |
|---|---|
| Four inherited verification failures | Preserve the 77 historical omissions. Address text portability through the owning pack and preserve the byte-frozen oracle at 1374401d. Reconcile the deliberate workflow change through the integration policy. These failures are not counted as passed. |
| External native and user qualification | Use separately approved accounts and model access. Record the actual route and permission behavior on supported versions. Exercise mixed DPI, IME, clipboard and all six matched tasks with representative operators. |
| Release authorization | Validate the independently pinned publisher and signed artifact on a clean supported image. Rehearse both transfer directions and subsequent rollback before applying the named operator’s workspace decision. Keep production access closed until that decision. |

## Measured execution costs

These deltas cover the continuation beginning 2026-12-16 01:07 UTC and ending at the last available counter (2026-12-16T05:03:36.114Z). This snapshot supersedes earlier snapshots for the same interval. A row is one agent session, including cache reads. Shared integration and Owner reviews stay separate. No currency or per-command estimates are inferred. Tasks with restarted workers retain the earlier spend.

| Wave and task | Session | Model | Calls | Total tokens | Cached input | Output |
|---|---|---|---:|---:|---:|---:|
| W0–W5 integration and tests | primary | gpt-6.3-astra | 1272 | 517,790,667 | 516,571,883 | 336,396 |
| Owner decisions and independent review | owner | gpt-6.3-astra | 194 | 92,975,444 | 92,150,423 | 76,580 |
| Coordination and acceptance inventory | coord | gpt-6.2-sol | 43 | 7,819,686 | 7,086,184 | 36,883 |
| W2 initial index investigation | oldsource | gpt-6-luna | 34 | 2,096,378 | 2,007,968 | 11,454 |
| W2 scope and typed relationships | source | gpt-6.2-sol | 27 | 2,037,337 | 1,935,834 | 29,622 |
| W4 review readers | review | gpt-6.1-sol | 36 | 3,307,172 | 3,157,573 | 33,961 |
| W3 local comparison | compare | gpt-6.2-sol | 40 | 3,469,911 | 3,328,045 | 49,998 |
| W3 Ollama adapter | local | gpt-6.2-sol | 43 | 4,314,586 | 4,178,915 | 23,499 |
| W3 MCP | mcp | gpt-6.1-sol | 22 | 1,621,683 | 1,528,397 | 16,965 |
| W5 copy recovery | recovery | gpt-6.2-sol | 54 | 5,380,623 | 5,223,369 | 43,638 |
| W3 permission policy | policy | gpt-6.3-astra | 43 | 2,514,371 | 2,424,140 | 14,387 |
| W1 desktop host | desktop | gpt-6.2-sol | 52 | 5,289,478 | 5,125,961 | 38,409 |
| W2 read boundaries | readonly | gpt-6.1-sol | 15 | 978,180 | 888,465 | 11,501 |
| W2 daemon | daemon | gpt-6.2-sol | 43 | 4,821,906 | 4,610,074 | 46,082 |
| W3 attempt journal | attempts | gpt-6.2-sol | 47 | 4,067,891 | 3,938,011 | 33,392 |
| W3 notebook revisions | notebook | gpt-6.2-sol | 30 | 1,786,122 | 1,709,751 | 18,489 |
| W4 hold and defer | disposition | gpt-6.1-sol | 21 | 1,562,791 | 1,457,684 | 20,940 |
| W2 performance | scale | gpt-6.2-sol | 22 | 1,706,398 | 1,604,769 | 13,701 |
| W1 developer tools | devtools | gpt-6.1-sol | 18 | 1,243,745 | 1,172,193 | 9,989 |
| W2 retained languages | languages | gpt-6.1-sol | 24 | 1,648,940 | 1,569,513 | 14,292 |
| W4 contribution reachability | reach | gpt-6.1-sol | 15 | 991,702 | 903,469 | 8,822 |
| W2 refresh | refresh | gpt-6.2-sol | 38 | 3,509,907 | 3,377,009 | 32,689 |
| W3 client integration | client | gpt-6.2-sol | 42 | 4,098,507 | 3,960,358 | 32,445 |
| W5 first publisher pass | publisher1 | gpt-6-luna | 7 | 239,978 | 201,282 | 1,459 |
| W5 package verification | publisher | gpt-6.2-sol | 24 | 1,575,722 | 1,491,176 | 19,860 |
| W1 native input | native | gpt-6.2-sol | 38 | 3,416,418 | 3,285,004 | 34,734 |
| W0 pinned peers | peers | gpt-6.1-sol | 34 | 2,639,537 | 2,543,718 | 18,994 |
| W2 mixed readers | wire | gpt-6.2-sol | 68 | 8,485,409 | 8,272,882 | 47,984 |
| W5 original-reader rollback | copies | gpt-6.2-sol | 52 | 4,770,051 | 4,636,281 | 26,365 |
| W4 return to work | context | gpt-6.1-sol | 24 | 1,754,767 | 1,648,846 | 14,404 |
| W1 sensitive inputs | safety | gpt-6.2-sol | 37 | 3,457,098 | 3,324,036 | 25,056 |
| W2 v3 copied mutations | writes | gpt-6.2-sol | 43 | 4,709,265 | 4,539,433 | 32,701 |
| W3 notebook editing | edit | gpt-6.2-sol | 27 | 2,236,731 | 2,126,401 | 28,771 |
| W4 test worthiness | worth | gpt-6.1-sol | 16 | 1,062,614 | 995,253 | 10,060 |
| W4 investigations | inquire | gpt-6.1-sol | 19 | 1,421,734 | 1,335,242 | 14,137 |
| W4 PR packets | pr | gpt-6.1-sol | 12 | 747,527 | 682,367 | 10,785 |
| W4 local decisions | decision | gpt-6.2-sol | 41 | 4,086,082 | 3,920,953 | 35,095 |
| W4 drift and risk | rigor | gpt-6.1-sol | 16 | 1,160,721 | 1,076,719 | 12,381 |
| W4 coordination | collab | gpt-6.2-sol | 56 | 7,057,543 | 6,852,487 | 47,408 |
| W3 native family observations | profiles | gpt-6.2-sol | 88 | 15,841,283 | 15,528,990 | 65,370 |
| W5 export retention | retention | gpt-6.1-sol | 25 | 1,733,867 | 1,653,675 | 15,535 |
| W4 layout | layout | gpt-6.2-sol | 43 | 4,070,821 | 3,927,620 | 28,646 |
| W3 governed work | intent | gpt-6.2-sol | 50 | 5,760,802 | 5,607,191 | 28,679 |
| W4 assertion traces | assertions | gpt-6.1-sol | 21 | 1,385,681 | 1,317,524 | 10,766 |
| W3 profile safety | statusfix | gpt-6.2-sol | 24 | 1,975,899 | 1,858,493 | 24,516 |
| **Total** | | | 2,940 | 754,622,975 | 746,735,561 | 1,507,840 |
