---
id: proof-rust-assurance-proof-verifications
title: "Proof: exact-baseline Rust proof verifications"
type: proof-pack
status: current
owner: "@timianmalloo"
tags: [rust, assurance, verification]
links:
  - { to: spec-rust-workbench-execution-goal, rel: relates-to }
  - { to: arch-rust-workbench, rel: documents }
  - { to: coordination-rust-workbench-port, rel: relates-to }
review-by: "2027-01-11"
summary: "An isolated Rust core reader separates proof presence, compatible historical verification and current verification at one exact baseline."
---

# Exact-baseline proof verifications

**Verified in candidate `fa35815ae706059d635f85e1e60106f2b66772af`, not in the workbench.** One input row is one immutable observation of a named claim revision, artifact digest, workspace/content baseline, verifier version and policy revision. Observation IDs are unique and order must be unambiguous within a compatible history. Only the latest observation at the exact selected baseline determines the current verified, disproven, or unverified state.

| Claim | Oracle in `rust/crates/aide-core/src/assurance/proof_verifications.rs` |
|---|---|
| Artifact presence is not acceptance or verification. | `project_proof_verifications_missing_exact_artifact_returns_no_artifact`, `project_proof_verifications_reference_only_does_not_verify` and `project_proof_verifications_exact_verified_observation_is_verified` distinguish absence, undisputed presence without verification, and exact verification. |
| Historical verification cannot become current. | `project_proof_verifications_changed_baseline_preserves_stale_history` retains history of older content; `project_proof_verifications_other_workspace_is_not_historical` excludes foreign-workspace observations. |
| Ambiguous records cannot choose a winner. | `project_proof_verifications_reused_observation_id_is_refused`, `project_proof_verifications_ambiguous_order_is_refused` and `project_proof_verifications_duplicate_artifact_identity_is_refused` require rejection. |

**Red and green.** The author observed two failures before workspace and observation identity were enforced. The coordinator checked the final commit's sole file against SHA-256 `233190af4942544fe2b2518651f095d9f27a783b022633171d058fb821e5c083`, ran Rust 2024 formatting, built the normal library with warnings denied, and observed all 13 MSVC tests pass. The final implementation checks duplicate IDs using borrowed strings without the earlier pairwise scan.

**Residual gap.** The inputs and evidence references are synthetic. The reader does not retrieve artifacts, authenticate a live producer, accept work, or render Review. The exact-baseline assertions must also hold when this reader is composed with retries, coverage and evals.
