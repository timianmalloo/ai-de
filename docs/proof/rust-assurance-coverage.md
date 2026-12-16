---
id: proof-rust-assurance-coverage
title: "Proof: exact-report Rust coverage"
type: proof-pack
status: current
owner: "@timianmalloo"
tags: [rust, assurance, coverage]
links:
  - { to: spec-rust-workbench-execution-goal, rel: relates-to }
  - { to: arch-rust-workbench, rel: documents }
  - { to: coordination-rust-workbench-port, rel: relates-to }
review-by: "2027-01-11"
summary: "An isolated Rust core reader derives a compatible coverage denominator and retains exact-cohort opportunity evidence."
---

# Exact-report coverage

**Verified in candidate `b1c08efbc360ab53fbe88d769ad148358926e469`, not in the workbench.** One input row describes one opportunity in a named producer's exact report, baseline, scope, metric kind, and policy. The reader counts covered and uncovered opportunities from that cohort only. It discloses excluded and generated rows outside the denominator and retains their opaque source references. It does not open those targets or grant access to them.

| Claim | Oracle in `rust/crates/aide-core/src/assurance/coverage.rs` |
|---|---|
| Counts use compatible opportunities, not pooled percentages. | `project_coverage_mixed_rows_matches_exact_line_population_and_discloses_omissions` requires one of two eligible line opportunities, one excluded, and one generated. Branch, other-scope, and other-baseline rows cannot alter it. |
| No compatible eligible opportunity is not measured. | `project_coverage_only_excluded_and_generated_is_not_measured` checks both omissions and their source references. `project_coverage_wrong_baseline_is_not_measured_without_inference` checks that another baseline cannot fill the gap. |
| Repeated identity cannot inflate the count. | `project_coverage_duplicate_identity_returns_explicit_error` supplies covered and uncovered at one identity and requires a typed conflict. |
| Drill-down uses the same cohort as the counts. | `project_coverage_exact_cohort_returns_only_traceable_opportunity_references` requires exact matching opportunity, classification, and source. Sources of interleaved observations from a different report or baseline must be absent. |

**Red and green.** The author observed the drill-down test fail before the projection had a source reference. The Coordinator reran formatting and the locked offline MSVC workspace library tests against the corrected source (SHA-256 `427ac10527e393762ae8cbe062a6e7d232085d4335f23a1c78d1ed0d602c255a`): nine core and seven desktop tests passed. The exact local commit changes only the coverage module and its registration.

**Residual gap.** The input is synthetic. No coverage producer, storage, source-access check, renderer, or report-scale performance was qualified. A future read-only evidence route must authorize and resolve the reference against the same report. This local candidate is not a W2 or F5 pass and has not been published.
