---
id: proof-rust-assurance-eval-samples
title: "Proof: exact-cohort Rust eval samples"
type: proof-pack
status: current
owner: "@timianmalloo"
tags: [rust, assurance, eval]
links:
  - { to: spec-rust-workbench-execution-goal, rel: relates-to }
  - { to: arch-rust-workbench, rel: documents }
  - { to: coordination-rust-workbench-port, rel: relates-to }
review-by: "2027-01-11"
summary: "An isolated Rust core reader derives an eval rate from adjudicated samples at one declared cohort and keeps missing evidence distinct."
---

# Exact-cohort eval samples

**Verified in candidate `d137f3b1efed3ba3e7ee61574a5bb2f9b8a3f639`, not in the workbench.** The input grain is one synthetic evaluator observation per declared sample. Selection pins producer and version, workspace and content baseline, dataset, input, observed route, rubric, and budget. The reader retains ordering and provenance without mutating observations. Only a pass or fail contributes to the adjudicated count.

| Claim | Oracle in `rust/crates/aide-core/src/assurance/eval_samples.rs` |
|---|---|
| Five declared samples can yield just two adjudications. | `distinct_states_derive_one_passed_from_two_adjudicated` requires one pass out of two adjudicated, with ungraded, skipped, and not-run observations distinct. `zero_adjudicated_has_no_rate_and_is_not_a_pass` requires no rate when none was judged. |
| Cohort changes never reuse old results. | `rubric_and_budget_changes_do_not_reuse_an_old_cohort` varies each value independently and requires not recorded without changing the original cohort. |
| Incomplete or conflicting declarations are not treated as measured. | `duplicate_occurrence_is_rejected_instead_of_double_counted` refuses repeated identity. `valid_smaller_cohort_preserves_rates_and_declared_order` proves the fixture's five rows are not a reader constraint. |
| Opaque evidence follows the provided read scope. | `unauthorized_projection_withholds_evidence_targets_but_preserves_provenance` requires the evidence target to be absent even as the observation remains attributable. The fixture does not dereference it. |

**Red and green.** The smaller-cohort oracle was observed rejecting two valid declarations as `InvalidDeclaration { declared: 2 }` before the fix. The Coordinator reran `rustfmt --check` and all ten standalone MSVC tests against SHA-256 `dcb565f204c86b260a6bb8bb4761ae4b5caab69f74a5e1d7ef79db5719e589b8`; all ten passed. The exact local commit changes one file and has no workspace registration yet.

**Residual gap.** This does not qualify an eval producer, authorize evidence retrieval, establish model or runtime route identity, render the Review panel, or accept any work. Integration and evidence-access proof remain separate.
