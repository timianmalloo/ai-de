---
id: proof-rust-assurance-test-attempts
title: "Proof: exact-baseline test retry history"
type: proof-pack
status: current
owner: "@timianmalloo"
tags: [rust, assurance, tests]
links:
  - { to: spec-rust-workbench-execution-goal, rel: relates-to }
  - { to: arch-rust-workbench, rel: documents }
  - { to: coordination-rust-workbench-port, rel: relates-to }
review-by: "2027-01-11"
summary: "Isolated Rust core candidates preserve retry history and derive separate first and final case counts for an exact test invocation and baseline."
---

# Exact-baseline test retry history

**Verified in candidate `c754ca0a99297fba159955b8215d5c1065f3e511`, not in the workbench.** The Cargo workspace now contains a dependency-free `aide-core` candidate. Its input is one producer-recorded observation per test case attempt in one invocation. Producer, invocation, case, baseline, ordinal, result, and source identify and describe those observations. The reader selects one exact cohort and sorts by occurrence ordinal. It derives the first and final results from the same read-only nonempty history.

| Claim | Oracle in `rust/crates/aide-core/src/assurance/test_attempts.rs` |
|---|---|
| A successful retry does not erase the failure. | `project_test_attempts_newest_first_orders_by_ordinal_and_preserves_sources` feeds the retry first with unrelated observations interleaved. The reader must return Failed then Passed with both original source references, excluding every mismatched identity. |
| Missing current evidence is not a pass. | `project_test_attempts_no_matching_baseline_is_not_recorded` asks for baseline B against passing baseline A and requires `NotRecorded`. |
| Ambiguous ordering cannot become a final result. | `project_test_attempts_duplicate_ordinal_returns_explicit_error` supplies two results for one ordinal and requires a typed conflict instead of choosing a winner. |
| Non-pass results keep their meanings. | `project_test_attempts_preserves_non_pass_results_as_distinct_attempts` checks skipped, cancelled, errored, and not-run observations in ordinal order. |

**Red and green.** The author reported three expected failures and one pass before implementing the projection. The Coordinator independently ran the exact reviewed file (SHA-256 `6bdfd90fc36df2923b68a435bc8726a27c2395ce088e1bb417311f4a25410f07`) with `cargo test --offline --locked --workspace --lib --target x86_64-pc-windows-msvc`. Four core and seven desktop library tests passed. This local candidate adds only the five Rust workspace and core files; it has not been published or joined as a completed wave.

**Residual gap.** The observation writer is a typed synthetic fixture. No real producer, existing store, live pipeline, proof route, or rendered Review surface was admitted. Coverage, evals, and proof observations remain separate contracts under F5; this reader cannot grant an acceptance decision.

## Invocation counts: retained local follow-on

**Verified on an unstaged child of `c754ca0a`, not joined.** The new query takes a declared case set and observations already in the caller's memory. For one producer, invocation and baseline, the existing per-case projection supplies first and final outcomes. Each declared case contributes exactly one count to each result column. A selector does not grant data access. The result is derived from observations, not a stored count or a readiness decision.

| Claim | External oracle in `rust/crates/aide-core/tests/test_invocation_summary.rs` |
|---|---|
| A retry does not inflate the number of cases. | `summarizes_exact_invocation_by_first_and_final_attempt` expects three cases in each column. A fail-to-pass retry changes Failed to Passed, an explicit skip stays Skipped, and foreign invocation or baseline records cannot fill the missing case. |
| Conflicting inputs do not yield partial totals. | `refuses_duplicate_declared_case_without_a_partial_summary` and `refuses_existing_conflicting_ordinal_without_reclassifying_it` require typed refusals instead of extra counts or a chosen winner. |
| Non-pass results keep their meanings. | `keeps_non_pass_result_classes_distinct` requires separate NotRun, Cancelled, Errored, and Skipped counts. The missing case in the first test remains `NotRecorded`. |

**Red and green observed.** The unchanged external oracle first failed with `E0432` on imports of the three missing summary API symbols. The Coordinator reran `cargo test --manifest-path <absolute rust workspace manifest> --locked --offline -p aide-core --lib --test test_invocation_summary` on MSVC with warnings denied. After the source change and the sole enum-layout correction, all four library and four external tests passed and the pinned Rust formatter returned zero. Source SHA-256: `bc8009b5434389421ba6301e5d8a477d1b4586330fe5350f18edca49a150d06e`. Unchanged oracle SHA-256: `ae8f9fa071a38bed6f52b719b9b5bd1e6ecef2ab757b0a8c10795d23a3cc7418`. The final check verified only those two paths differed, the index was empty, and the writer's lease was released.

**Residual gap.** No production ingestion, storage or scoped authorization path was exercised. The query reuses a per-case scan; performance at large case counts is not measured. No Review surface, compatible multi-reader composition or F5 qualification is claimed by this increment.

## Four-reader composition: retained local follow-on

**Verified in an unstaged assembly on `b1c08efbc360ab53fbe88d769ad148358926e469`.** The pinned test `invocation_summary_freezes_absolute_buckets_without_overclaiming_other_readers` uses the same observations twice. It adds one unobserved case to the declared set. In Passed, Failed, Skipped, Cancelled, Errored, NotRun, NotRecorded order, the seven-case expectations are `[1,2,1,1,1,1,0]` first and `[2,1,1,1,1,1,0]` final; the eighth case increments only the last bucket of each. The separate attempt history shows Failed at ordinal 1 and Passed at ordinal 2. Both passes keep branch coverage `NotMeasured`, the eval ungraded, and the proof historical. The readers produce no readiness verdict.

| Control | Observed with unchanged oracle `0c5d3a3fb13722b7d76df086bf1ef8828801d2e260ea2b5086528e9b6e5e7714` |
|---|---|
| Dropped absent case in scratch | Compile and link succeeded; test exit 101. First `NotRecorded` was 0 instead of 1. |
| Reversed retry summary in scratch | Compile and link succeeded; test exit 101 on the absolute first buckets after the separate history assertion passed. |
| Unchanged readers | Warnings-denied locked offline MSVC execution passed 32 library and 6 external tests. The formatter was clean. The exact assembly and empty index were read back and its lease released. |

Mutation receipt SHA-256: `d67bfc563ec53a5389da03488c67722be6aa0f581082077b31aefeb567b8dbc9`. Verification receipt SHA-256: `33b2cace70134fe0c246b5c0ded02517cae07155391856f05816048709687911`.

The earlier delta-only oracle accepted its initial output as the expected value; a consistently reversed retry could survive. That oracle is not a donor. The new assembly is retained locally, not integrated. This proves the model crossing on a declared synthetic cohort, not producer ingestion, a rendered Review surface, authority or F5 acceptance.
