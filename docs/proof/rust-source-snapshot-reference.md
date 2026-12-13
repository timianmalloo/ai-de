---
id: proof-rust-source-snapshot-reference
title: "Proof: exact-snapshot Rust source references"
type: proof-pack
status: current
owner: "@timianmalloo"
tags: [rust, source-understanding, snapshot]
links:
  - { to: spec-rust-workbench-execution-goal, rel: relates-to }
  - { to: arch-rust-workbench, rel: documents }
  - { to: coordination-rust-workbench-port, rel: relates-to }
review-by: "2027-01-11"
summary: "An isolated Rust reference fixture binds byte ranges to one immutable capture, including dirty content and omitted paths."
---

# Exact-snapshot source references

**Verified in candidate `6192ae3177a3e1ce9f7a8dc55e8636d0ce41c721`, not through a running source indexer.** A source reference pairs one capture identity with a relative path and byte range. The capture identifies the workspace, Git HEAD, exact included bytes and omission reasons. A Git commit alone cannot identify dirty workspace content.

| Claim | Oracle in `rust/crates/aide-core/src/understand/snapshot_reference.rs` |
|---|---|
| An exact reference reads its own bytes, not bytes from another capture at the same HEAD. | `read_bytes_exact_snapshot_reads_bound_byte` and `read_bytes_source_ref_from_other_content_at_same_head_returns_wrong_snapshot` distinguish the two. |
| Omission, absence, invalid range and ambiguous capture remain distinct. | `read_bytes_omitted_path_preserves_omission_reason`, `read_bytes_absent_path_returns_missing_path`, `read_bytes_unchecked_out_of_bounds_range_returns_invalid_range` and `capture_duplicate_path_across_present_and_omitted_is_ambiguous` check these boundaries. |
| Issuing multiple references does not replicate captured bytes. | `source_refs_to_one_capture_share_immutable_snapshot_storage` checks shared backing storage; `capture_canonicalizes_order_and_ids_compare_structurally_by_bytes` checks independent captures against ordered content, not pointer identity. |

**Red and green.** The shared-storage oracle rejected a deep copy per reference. After the correction, a warning-denying normal library build also rejected a helper used only by tests. The coordinator checked the final SHA-256 `fbc817ca9dbecaea526d783c73afbd5f963cda41a325b70f00b8e344f8067dc8`, Rust 2024 formatting, the normal library with warnings denied, and eight passing native tests.

**Residual gap.** This fixture does not scan a live filesystem, authorize a read, parse semantics, qualify large-repository throughput, or compose the graph, list and source views. No production module registration or W2 gate is implied.

## Local crate composition

**Verified in the uncommitted `rust-w2-source-composition` worktree on `6192ae31`.** The crate exports both Understand modules without changing the Assurance exports. The snapshot blob `2880d696e650680d34455a41d9a6d7be16bc93de` is unchanged. The import is blob `9784146cd3a11ce0d71c71b151e6b01d2be548c4`; `src/lib.rs` is blob `dd9bc50703e7a1736ed906b967f91c7eca91e8be`.

| Claim | External oracle in `rust/crates/aide-core/tests/source_relationships_composition.rs` |
|---|---|
| Graph, list and source share the same relationship and omission storage through the exported crate. | `exported_projection_graph_list_and_source_share_exact_relationship_bytes_and_omissions` checks reference identity, exact source bytes and a preserved omission reason. |
| At equal Git HEAD, a dirty edit makes the captured relationship noncurrent across all three readers without replacing the original source bytes. | `exported_projection_dirty_edit_at_same_head_is_noncurrent_on_every_surface` checks the original bytes and currentness on every view. |

**Evidence.** The author observed the external oracle fail with `E0432` before module registration. The coordinator checked the exact three changed paths and test blob `b19a457838e1f412c93e049f53c9dad7b872a218`, then independently observed crate formatting, a locked offline MSVC build with `-D warnings`, and 16 unit plus two external integration tests pass.

**Residual gap.** This proves library composition on synthetic data, not a semantic producer, a rendered view, authorization, a large-repository run, or a wave join.
