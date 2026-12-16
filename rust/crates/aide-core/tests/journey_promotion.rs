use aide_core::journeys::promotion::{
    Finding, FindingId, Investigation, InvestigationId, Obligation, OriginKind,
    PromotionCancellation, PromotionPreview, ScopeSnapshot, WorkId, WorkState,
};

#[test]
fn cancellation_preserves_the_exact_source_without_proposing_work() {
    let cancelled_source = Investigation::new(
        InvestigationId::new(101),
        ScopeSnapshot::new(
            "synthetic/cancelled-repository",
            "synthetic/cancelled-worktree",
            "cancelled-head-101",
            false,
        ),
        "Cancelled source draft.",
        "Cancelled source uncertainty.",
        Finding::new(FindingId::new(501), "Cancelled source finding"),
    );
    let expected_source = Investigation::new(
        InvestigationId::new(101),
        ScopeSnapshot::new(
            "synthetic/cancelled-repository",
            "synthetic/cancelled-worktree",
            "cancelled-head-101",
            false,
        ),
        "Cancelled source draft.",
        "Cancelled source uncertainty.",
        Finding::new(FindingId::new(501), "Cancelled source finding"),
    );

    let preview = PromotionPreview::from_investigation(
        &cancelled_source,
        "Do not promote this cancelled source.",
        Vec::<Obligation>::new(),
    );
    let cancellation: PromotionCancellation = preview.cancel();

    assert_eq!(cancellation.investigation_id(), InvestigationId::new(101));
    assert_eq!(cancelled_source, expected_source);
}

#[test]
fn confirmation_promotes_only_the_distinct_target_with_exact_supplied_origin() {
    let cancelled_source = Investigation::new(
        InvestigationId::new(101),
        ScopeSnapshot::new(
            "synthetic/cancelled-repository",
            "synthetic/cancelled-worktree",
            "cancelled-head-101",
            false,
        ),
        "Cancelled source draft.",
        "Cancelled source uncertainty.",
        Finding::new(FindingId::new(501), "Cancelled source finding"),
    );
    let expected_cancelled_source = Investigation::new(
        InvestigationId::new(101),
        ScopeSnapshot::new(
            "synthetic/cancelled-repository",
            "synthetic/cancelled-worktree",
            "cancelled-head-101",
            false,
        ),
        "Cancelled source draft.",
        "Cancelled source uncertainty.",
        Finding::new(FindingId::new(501), "Cancelled source finding"),
    );
    let target = Investigation::new(
        InvestigationId::new(202),
        ScopeSnapshot::new(
            "synthetic/target-repository",
            "synthetic/target-worktree",
            "target-head-202",
            true,
        ),
        "Target source draft.",
        "Target source uncertainty.",
        Finding::new(FindingId::new(602), "Target source finding"),
    );
    let expected_target = Investigation::new(
        InvestigationId::new(202),
        ScopeSnapshot::new(
            "synthetic/target-repository",
            "synthetic/target-worktree",
            "target-head-202",
            true,
        ),
        "Target source draft.",
        "Target source uncertainty.",
        Finding::new(FindingId::new(602), "Target source finding"),
    );
    let expected_scope = ScopeSnapshot::new(
        "synthetic/target-repository",
        "synthetic/target-worktree",
        "target-head-202",
        true,
    );
    let expected_obligations = vec![
        Obligation::new("Retain the target uncertainty.", true),
        Obligation::new("Verify the target separately.", false),
    ];
    let preview = PromotionPreview::from_investigation(
        &target,
        "Promote only the target.",
        expected_obligations.clone(),
    );

    let proposed = preview
        .confirm(WorkId::new(303))
        .expect("distinct target work identity");

    assert_eq!(proposed.id(), WorkId::new(303));
    assert_eq!(proposed.state(), WorkState::Proposed);
    assert_eq!(proposed.goal(), "Promote only the target.");
    assert_eq!(proposed.scope(), &expected_scope);
    assert_eq!(proposed.obligations(), expected_obligations);
    assert_eq!(proposed.origin().kind(), OriginKind::PromotedFrom);
    assert_eq!(
        proposed.origin().investigation_id(),
        InvestigationId::new(202)
    );
    assert_eq!(proposed.origin().finding_id(), FindingId::new(602));
    assert_eq!(proposed.origin().draft(), "Target source draft.");
    assert_eq!(
        proposed.origin().uncertainty(),
        "Target source uncertainty."
    );
    assert_eq!(cancelled_source, expected_cancelled_source);
    assert_eq!(target, expected_target);
}
