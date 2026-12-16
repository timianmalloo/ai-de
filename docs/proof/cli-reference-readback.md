---
id: proof-cli-reference-readback
title: "Retained Windows reference results for the Rust port"
type: proof-pack
status: evidence-candidate-only
owner: "@timianmalloo"
tags: [rust, windows, reference, audit]
links:
  - { to: coordination-cli-qualification, rel: relates-to }
  - { to: spec-rust-workbench-execution-goal, rel: relates-to }
review-by: "2027-01-15"
summary: >-
  Reconcile selected archival App and Core producer transcripts against the original source changes while preserving historical audit records.
---

## What is verified

On 16 December 2026 UTC the development review traced the 77 audit omissions present at `88ab5d31` through the full Git parent graph. All 77 records retained a session, goal and completion criteria. They first appeared in 75 distinct commits. Of 76 named artifact paths, 75 were blobs at the introduction commit. Three entries named no artifact. The missing HTML path in the knowledge entry was under a different preview root. An alternative path is insufficient to repair the original claim by itself.

**24 records have a focused, independently checked transcript in the same change as their declared source.** The table shows the result reported by that producer, with each run counted separately. Counts from different runs can overlap. Use the accompanying [machine-readable pins](../../docs/proof/cli-reference-readback.json) for exact source and transcript paths, full commit and object IDs, result lines and counters.

This is a retrospective check of stored results. It cannot establish the original process environment, what other tests ran, or whether the original acceptance criteria were met. A focused passing run can coexist with a failed suite. The original summary, any contradictory evidence, and the original acceptance status remain historical. No old tests were executed by the reader.

## Reproduce

Run the following command in a full checkout with the historical commits present.

```powershell
python rust/packaging/qualification/check-reference-evidence.py
```

For every row the reader checks the absence of that ID from all parents of the introduction commit and compares all original fields to the capture at `88ab5d31`. Earlier register merges sorted JSON keys. From that baseline onward, it compares the original line bytes as well. It then verifies that the named source and proof were committed together and point to identical blobs at introduction. The native result must have a single verdict with counts that reconcile. A transcript containing two verdicts failed this check and was excluded.

## Focused receipts

| Recorded task | Original audit ID | Source change | Test transcript | Passed / total |
|---|---|---|---|---:|
| wl-t12-census | `al-01M58VJNVPBHZZQR4VZKW9XC8K` | [`5daac116`](https://github.com/timianmalloo/ai-de/commit/5daac1165332e45b0bc221c2c60328ad524b81d4) | [census-green.txt](https://github.com/timianmalloo/ai-de/blob/5daac1165332e45b0bc221c2c60328ad524b81d4/docs/proof/workbench-loops-support/census/census-green.txt#L13) | 5 / 5 |
| wl-t12-census | `al-01M58YA8M9249H8F4BKATAT5HE` | [`ba20965d`](https://github.com/timianmalloo/ai-de/commit/ba20965dd8c629b69af9d6254caab7f5210130af) | [control-char-green.txt](https://github.com/timianmalloo/ai-de/blob/ba20965dd8c629b69af9d6254caab7f5210130af/docs/proof/workbench-loops-support/census/control-char-green.txt#L13) | 6 / 6 |
| wl-t14-nbops | `al-01M59CDMEPJDQHJPJRT0BRTTWG` | [`c1296bb7`](https://github.com/timianmalloo/ai-de/commit/c1296bb744b4f0d8bdaaf80cc9480fb5edf2bcb1) | [notebook-open-green.txt](https://github.com/timianmalloo/ai-de/blob/c1296bb744b4f0d8bdaaf80cc9480fb5edf2bcb1/docs/proof/workbench-loops-wl-1a/notebook-ops/notebook-open-green.txt#L13) | 2 / 2 |
| wl-t14b-nbops | `al-01M59CT3K9QDM2WRWF5REZ3Q7X` | [`541f7c31`](https://github.com/timianmalloo/ai-de/commit/541f7c318e0988d6339fe8febb9166c01ef9313f) | [journey-collision-green.txt](https://github.com/timianmalloo/ai-de/blob/541f7c318e0988d6339fe8febb9166c01ef9313f/docs/proof/workbench-loops-wl-1a/notebook-ops/journey-collision-green.txt#L13) | 5 / 5 |
| wl-t7-grok | `al-01M59AJ5R4NQ8QPG37VDF42JX4` | [`3028aa16`](https://github.com/timianmalloo/ai-de/commit/3028aa161b53df6e8e8f9ac6c8396fa39e978d08) | [credential-families-green.txt](https://github.com/timianmalloo/ai-de/blob/3028aa161b53df6e8e8f9ac6c8396fa39e978d08/docs/proof/workbench-loops-wl-1a/redaction/credential-families-green.txt#L14) | 10 / 10 |
| wl-t7b-redact | `al-01M59AWQR58WSZWHCPFXCPRPF3` | [`976421c7`](https://github.com/timianmalloo/ai-de/commit/976421c74af2cb530e206824fe7640c8a2257cfa) | [offsets-in-stored-frame-green.txt](https://github.com/timianmalloo/ai-de/blob/976421c74af2cb530e206824fe7640c8a2257cfa/docs/proof/workbench-loops-wl-1a/redaction/offsets-in-stored-frame-green.txt#L13) | 19 / 19 |
| wl-t5-host | `al-01M59DKRRG969HJD496GNQ09GW` | [`cf3aef8f`](https://github.com/timianmalloo/ai-de/commit/cf3aef8f0fae2747459a5df491c7de069b04e83e) | [run-log-core-green.txt](https://github.com/timianmalloo/ai-de/blob/cf3aef8f0fae2747459a5df491c7de069b04e83e/docs/proof/workbench-loops-wl-1a/host/run-log-core-green.txt#L5) | 8 / 8 |
| wl-t6-folds | `al-01M59AQ4JQ4DBG00N0KY6GWFX5` | [`23c185ca`](https://github.com/timianmalloo/ai-de/commit/23c185cab4aa15aee2c7e03d8ac094a74e79cb0b) | [folds-green.txt](https://github.com/timianmalloo/ai-de/blob/23c185cab4aa15aee2c7e03d8ac094a74e79cb0b/docs/proof/workbench-loops-wl-1a/folds/folds-green.txt#L13) | 31 / 31 |
| wl-t8-bind | `al-01M59FTWV72FGPCN1Z73MXHEWQ` | [`4a1b3bde`](https://github.com/timianmalloo/ai-de/commit/4a1b3bdedc45d13246136fb5a37a4e911d0628f1) | [host-run-green.txt](https://github.com/timianmalloo/ai-de/blob/4a1b3bdedc45d13246136fb5a37a4e911d0628f1/docs/proof/workbench-loops-wl-1a/binding/host-run-green.txt#L18) | 4 / 4 |
| wl-t8-bind | `al-01M59HBCMSVEQ814JPX35QKM0W` | [`f5725d4a`](https://github.com/timianmalloo/ai-de/commit/f5725d4a6bdd42742315a09df9d3a6ebc413826a) | [host-lifecycle-green.txt](https://github.com/timianmalloo/ai-de/blob/f5725d4a6bdd42742315a09df9d3a6ebc413826a/docs/proof/workbench-loops-wl-1a/binding/host-lifecycle-green.txt#L18) | 14 / 14 |
| wl-t8-bind | `al-01M59J61XEVMGMZ2D75ATX3ZDE` | [`629be5ac`](https://github.com/timianmalloo/ai-de/commit/629be5ace143d55a527d04360c0b779f00efedb5) | [send-disabled-green.txt](https://github.com/timianmalloo/ai-de/blob/629be5ace143d55a527d04360c0b779f00efedb5/docs/proof/workbench-loops-wl-1a/binding/send-disabled-green.txt#L18) | 7 / 7 |
| wl-t8-bind-n7 | `al-01M59MA3HTAHK88HHFDZGMN8NK` | [`7afa619c`](https://github.com/timianmalloo/ai-de/commit/7afa619ce2e933c6893110f07c9ebfa4379a7e25) | [uia-names-guard-green.txt](https://github.com/timianmalloo/ai-de/blob/7afa619ce2e933c6893110f07c9ebfa4379a7e25/docs/proof/workbench-loops-wl-1a/binding/uia-names-guard-green.txt#L18) | 15 / 15 |
| wl-t16-bindrow | `al-01M59N91QZACDAZ2KX5X3JYPE2` | [`3c4074fd`](https://github.com/timianmalloo/ai-de/commit/3c4074fd0dada9667ef09962bb82a1416183386b) | [binding-row-green.txt](https://github.com/timianmalloo/ai-de/blob/3c4074fd0dada9667ef09962bb82a1416183386b/docs/proof/workbench-loops-wl-1a/binding-row/binding-row-green.txt#L18) | 14 / 14 |
| wl-t16b-bindrow | `al-01M59PF93G64ZXC9SXWV95PN1T` | [`b9236604`](https://github.com/timianmalloo/ai-de/commit/b923660491de79221337e62b5db670ac2b937770) | [t16b-green.txt](https://github.com/timianmalloo/ai-de/blob/b923660491de79221337e62b5db670ac2b937770/docs/proof/workbench-loops-wl-1a/binding-row/t16b-green.txt#L18) | 22 / 22 |
| wl-t17-restore | `al-01M59QN0J28T0FNKEDYQYX6KB1` | [`79cc1dea`](https://github.com/timianmalloo/ai-de/commit/79cc1dead43e004574ba0b6a9cc40752a3a5fb49) | [restored-rows-green.txt](https://github.com/timianmalloo/ai-de/blob/79cc1dead43e004574ba0b6a9cc40752a3a5fb49/docs/proof/workbench-loops-wl-1a/restored-turns/restored-rows-green.txt#L18) | 11 / 11 |
| wl-t18-knowledge | `al-01M59Y0FZNTXJRT4FP9DFSHF51` | [`44f17286`](https://github.com/timianmalloo/ai-de/commit/44f17286136c37eea71ceb63af82d41cdff868ae) | [check4-green.txt](https://github.com/timianmalloo/ai-de/blob/44f17286136c37eea71ceb63af82d41cdff868ae/docs/proof/workbench-loops-wl-s/knowledge-mode/check4-green.txt#L18) | 4 / 4 |
| wl-t17d-readback | `al-01M5A43ZQ1SGSVK62QMDEKH3YM` | [`69452f35`](https://github.com/timianmalloo/ai-de/commit/69452f3501bababbc666d25fa6cc9c6abb015174) | [check1-green.txt](https://github.com/timianmalloo/ai-de/blob/69452f3501bababbc666d25fa6cc9c6abb015174/docs/proof/workbench-loops-wl-1a/readback/check1-green.txt#L21) | 18 / 18 |
| wl-t17e-dispose | `al-01M5AADBV9W3S7ZQVWS9PM10PM` | [`d7e0ac1b`](https://github.com/timianmalloo/ai-de/commit/d7e0ac1bde5064351d07ca72cbb9b6b60a35c15b) | [records-namespace-green.txt](https://github.com/timianmalloo/ai-de/blob/d7e0ac1bde5064351d07ca72cbb9b6b60a35c15b/docs/proof/workbench-loops-wl-1a/dispose-race/records-namespace-green.txt#L5) | 92 / 92 |
| wl-t28-compiled | `al-01M5ARWJDQJAJQQT23VZG16TXF` | [`ed2a655e`](https://github.com/timianmalloo/ai-de/commit/ed2a655eb88917897c928fc9776dc3d8a08e1519) | [n4-green.txt](https://github.com/timianmalloo/ai-de/blob/ed2a655eb88917897c928fc9776dc3d8a08e1519/docs/proof/workbench-loops-wl-1a/compiled-field/n4-green.txt#L18) | 14 / 14 |
| wl-t23-wl1b-folds | `al-01M5ADP555JAXKRW7SPHB1G5G3` | [`0c0ccf04`](https://github.com/timianmalloo/ai-de/commit/0c0ccf04b6a533f7c3d1e87ac86a6ca8269650e4) | [A2-green.txt](https://github.com/timianmalloo/ai-de/blob/0c0ccf04b6a533f7c3d1e87ac86a6ca8269650e4/docs/proof/workbench-loops-wl-1b/folds/A2-green.txt#L13) | 24 / 24 |
| wl-t11-kinds | `al-01M59YJVFC1J9YF361AX9WVJ05` | [`c500f9d8`](https://github.com/timianmalloo/ai-de/commit/c500f9d868238be7c25d974ec7bb2a7d77253479) | [A-execution-kind-green.txt](https://github.com/timianmalloo/ai-de/blob/c500f9d868238be7c25d974ec7bb2a7d77253479/docs/proof/workbench-loops-wl-s/kinds/A-execution-kind-green.txt#L18) | 65 / 65 |
| wl-t11-kinds | `al-01M59ZCJVKQQ8PVPAYSY43ED02` | [`583dddc6`](https://github.com/timianmalloo/ai-de/commit/583dddc68fd9c61512936ce4ce9fc8e8b4cfd0bb) | [A2-open-log-green.txt](https://github.com/timianmalloo/ai-de/blob/583dddc68fd9c61512936ce4ce9fc8e8b4cfd0bb/docs/proof/workbench-loops-wl-s/kinds/A2-open-log-green.txt#L18) | 10 / 10 |
| wl-t21-float | `al-01M5AZNW7TV75PZGGAS831PH4H` | [`36884736`](https://github.com/timianmalloo/ai-de/commit/36884736578f84fe2aa00a08048e80c9a9216a87) | [command-render-green.txt](https://github.com/timianmalloo/ai-de/blob/36884736578f84fe2aa00a08048e80c9a9216a87/docs/proof/workbench-loops-wl-s/float/command-render-green.txt#L18) | 8 / 8 |
| wl-t32-copy-pin | `al-01M5BKCE0JPHMSHBVNAGXEZGSF` | [`516ce7d0`](https://github.com/timianmalloo/ai-de/commit/516ce7d0a574894ec0da207352c9f106a0858e24) | [P1-green.txt](https://github.com/timianmalloo/ai-de/blob/516ce7d0a574894ec0da207352c9f106a0858e24/docs/proof/workbench-loops-support/copy-pin/P1-green.txt#L18) | 3 / 3 |

## Separate current executions

Nine other original entries retained the same declared source bytes at the tested merge. For the eight .NET entries, the selected test definitions also matched the introduction commit. The [sanitized current receipts](../../docs/proof/cli-reference-live.json) identify both Git blobs, the fresh TRX digest, the execution ID and the native outcome. The scanner entry contains its two measured exit codes and masked outputs. None of these observations claims that the original operator executed the checks.

The fresh runs passed 12 App and four Core cases. For the optional graph test, AIDE_REAL_PROJECTION_ROOT pointed at a private Git archive of d87098e2 containing the original knowledge corpus. The original daemon and WPF canvas were exercised. The account-identity gate refused a planted address in its self-test and then scanned the tracked proof and agent files. These targeted cases overlap the main suite. They must not be added to its denominator.

| Original task | Audit ID | Tested source | Verified result |
|---|---|---|---|
| wl-t1-wl0 | `al-01M58N18D10H0YX6DDRTRPBCGH` | `src/AiDe.Core/Projections/EntryPointsProjection.cs` | 1 named case(s) passed |
| wl-t15-idgate | `al-01M59ENCCHAV5F43KHG0ATXQ53` | `tools/verify-no-account-identity.py` | Masked negative control and tracked scan passed |
| wl-t19-stopword | `al-01M59WJPMNAXBXK66HQ0ZPBNAH` | `src/AiDe.Core/Presentation/Sessions/SessionThread.cs` | 1 named case(s) passed |
| wl-t18-knowledge | `al-01M59Z64QXMDEYR1BVT9SH98R8` | `tests/AiDe.App.Tests/Workbench/Canvas/KnowledgeModeRealProjectionTests.cs` | 1 named case(s) passed |
| wl-t11-kinds | `al-01M5AKEFMPHFQQPQM6S0Y13XTW` | `src/AiDe.App/Workbench/LayoutPersistence.cs` | 2 named case(s) passed |
| wl-t30-prefill | `al-01M5BFF5NHN5TN9MBVCCS0FHXE` | `tests/AiDe.App.Tests/Workbench/Composer/OnlyTheSanctionedSiteCallsAModelFromTheComposerTests.cs` | 2 named case(s) passed |
| wl-t32-copy-pin-n3 | `al-01M5C8N478SJ9WQGYCP5BCAGR0` | `tests/AiDe.App.Tests/DesignCopyRowsArePinnedTests.cs` | 6 named case(s) passed |
| wl-t35-chk6-gap-pin | `al-01M5CJ7RBW4GJQHNJH2MAP2RE3` | `tests/AiDe.Core.Tests/Workbench/Folds/AcceptanceGapSentencesMatchDesignTests.cs` | 2 named case(s) passed |
| wl-t21-terminal-move | `al-01M5D6XP1NP1E8PEJ03D67F4ZT` | `tests/AiDe.App.Tests/ZoneWorkbenchAdapterTests.cs` | 1 named case(s) passed |
