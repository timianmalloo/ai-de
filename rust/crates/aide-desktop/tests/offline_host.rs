mod attempts {
    use aide_core::assurance::test_attempts::{
        TestAttemptObservation, TestAttemptProjectionError, TestAttemptResult, TestAttemptSelector,
    };
    use aide_desktop::render_review_test_attempts;

    pub(crate) fn selector(baseline: &str) -> TestAttemptSelector<'_> {
        TestAttemptSelector {
            producer: "p",
            invocation: "i",
            case: "c",
            baseline,
        }
    }

    pub(crate) fn observation(
        ordinal: u64,
        result: TestAttemptResult,
        source: &str,
    ) -> TestAttemptObservation {
        TestAttemptObservation {
            producer: "p".into(),
            invocation: "i".into(),
            case: "c".into(),
            baseline: "b".into(),
            occurrence_ordinal: ordinal,
            result,
            source: source.into(),
        }
    }

    #[test]
    fn renders_retries_in_ordinal_order_and_hides_contamination_and_sources() {
        let mut other_producer = observation(3, TestAttemptResult::Skipped, "SECRET-producer.json");
        other_producer.producer = "other-p".into();
        let mut other_invocation =
            observation(4, TestAttemptResult::Cancelled, "SECRET-invocation.json");
        other_invocation.invocation = "other-i".into();
        let mut other_case = observation(5, TestAttemptResult::Errored, "SECRET-case.json");
        other_case.case = "other-c".into();
        let mut other_baseline = observation(6, TestAttemptResult::NotRun, "SECRET-baseline.json");
        other_baseline.baseline = "other-b".into();
        let observations = [
            observation(2, TestAttemptResult::Passed, "SECRET-attempt-2.json"),
            other_producer,
            other_invocation,
            observation(1, TestAttemptResult::Failed, "SECRET-attempt-1.json"),
            other_case,
            other_baseline,
        ];

        let rendered = render_review_test_attempts(&selector("b"), &observations)
            .expect("unique matching ordinals render");
        println!("RENDER retry:\n{rendered}");

        assert_eq!(
            rendered,
            "Producer: p | Invocation: i | Case: c | Baseline: b\n\
         First: Failed | Final: Passed\n\
         1. Failed\n\
         2. Passed"
        );
        assert!(!rendered.contains("SECRET"));
        assert!(!rendered.contains(".json"));
    }

    #[test]
    fn renders_a_single_pass_as_first_final_and_one_ordered_row() {
        let rendered = render_review_test_attempts(
            &selector("b"),
            &[observation(17, TestAttemptResult::Passed, "private")],
        )
        .expect("unique matching ordinal renders");
        println!("RENDER pass:\n{rendered}");

        assert_eq!(
            rendered,
            "Producer: p | Invocation: i | Case: c | Baseline: b\n\
         First: Passed | Final: Passed\n\
         17. Passed"
        );
    }

    #[test]
    fn distinguishes_recorded_skip_from_missing_scope() {
        let skipped = render_review_test_attempts(
            &selector("b"),
            &[observation(1, TestAttemptResult::Skipped, "skip")],
        )
        .expect("recorded skip renders");
        println!("RENDER skip:\n{skipped}");
        assert_eq!(
            skipped,
            "Producer: p | Invocation: i | Case: c | Baseline: b\n\
         First: Skipped | Final: Skipped\n\
         1. Skipped"
        );

        let mut foreign = observation(1, TestAttemptResult::Passed, "foreign");
        foreign.baseline = "foreign-b".into();
        let missing = render_review_test_attempts(&selector("b"), &[foreign])
            .expect("missing is a projection");
        println!("RENDER missing:\n{missing}");
        assert_eq!(
            missing,
            "Producer: p | Invocation: i | Case: c | Baseline: b\nNot recorded"
        );
        assert_ne!(skipped, missing);
    }

    #[test]
    fn retains_each_result_name_distinctly() {
        let observations = [
            observation(6, TestAttemptResult::NotRun, "not-run"),
            observation(2, TestAttemptResult::Failed, "failed"),
            observation(4, TestAttemptResult::Cancelled, "cancelled"),
            observation(1, TestAttemptResult::Passed, "passed"),
            observation(5, TestAttemptResult::Errored, "errored"),
            observation(3, TestAttemptResult::Skipped, "skipped"),
        ];

        let rendered =
            render_review_test_attempts(&selector("b"), &observations).expect("all results render");
        println!("RENDER all-results:\n{rendered}");
        assert_eq!(
            rendered,
            "Producer: p | Invocation: i | Case: c | Baseline: b\n\
         First: Passed | Final: Not run\n\
         1. Passed\n\
         2. Failed\n\
         3. Skipped\n\
         4. Cancelled\n\
         5. Errored\n\
         6. Not run"
        );
    }

    #[test]
    fn propagates_typed_occurrence_conflict() {
        let observations = [
            observation(9, TestAttemptResult::Failed, "first"),
            observation(9, TestAttemptResult::Passed, "second"),
        ];

        assert_eq!(
            render_review_test_attempts(&selector("b"), &observations),
            Err(TestAttemptProjectionError::OccurrenceOrdinalConflict {
                producer: "p".into(),
                invocation: "i".into(),
                case: "c".into(),
                baseline: "b".into(),
                ordinal: 9,
            })
        );
    }
}

mod proof {
    use aide_core::assurance::proof_verifications::{
        ProofArtifactIdentity, ProofArtifactRecord, ProofClaimRevision, ProofEvidenceReference,
        ProofVerificationObservation, ProofVerificationOutcome, ProofVerificationPolicy,
        ProofVerificationProvenance, ProofVerificationSelector, ProofVerifierIdentity,
        WorkspaceContentBaseline,
    };
    use aide_desktop::review_proof_detail::render_review_proof_detail;

    pub(crate) fn selector() -> ProofVerificationSelector {
        ProofVerificationSelector {
            claim: ProofClaimRevision {
                claim: "claim".into(),
                revision: 1,
            },
            artifact: ProofArtifactIdentity {
                artifact: "proof".into(),
                digest: "artifact-digest".into(),
            },
            baseline: WorkspaceContentBaseline {
                workspace: "workspace-alpha".into(),
                content_revision: "current".into(),
                content_digest: "current-digest".into(),
            },
            verifier: ProofVerifierIdentity {
                verifier: "verifier".into(),
                version: "1".into(),
            },
            policy: ProofVerificationPolicy {
                policy: "policy".into(),
                revision: 1,
            },
        }
    }

    pub(crate) fn fixture() -> (Vec<ProofArtifactRecord>, Vec<ProofVerificationObservation>) {
        let selector = selector();
        let artifact = ProofArtifactRecord {
            identity: selector.artifact.clone(),
            evidence_reference: ProofEvidenceReference::AuthorizedOpaque {
                reference: "opaque-artifact-sentinel".into(),
            },
        };
        let mut old = ProofVerificationObservation {
            observation_id: "old".into(),
            observation_order: 10,
            claim: selector.claim.clone(),
            artifact: selector.artifact.clone(),
            baseline: WorkspaceContentBaseline {
                workspace: selector.baseline.workspace.clone(),
                content_revision: "old-content".into(),
                content_digest: "old-digest".into(),
            },
            verifier: selector.verifier.clone(),
            policy: selector.policy.clone(),
            outcome: ProofVerificationOutcome::Verified,
            provenance: ProofVerificationProvenance {
                source: "source-sentinel-old".into(),
                evidence_reference: ProofEvidenceReference::AuthorizedOpaque {
                    reference: "evidence-sentinel-old".into(),
                },
            },
        };
        let current = ProofVerificationObservation {
            observation_id: "current".into(),
            observation_order: 20,
            claim: selector.claim.clone(),
            artifact: selector.artifact.clone(),
            baseline: selector.baseline.clone(),
            verifier: selector.verifier.clone(),
            policy: selector.policy.clone(),
            outcome: ProofVerificationOutcome::Disproven,
            provenance: ProofVerificationProvenance {
                source: "source-sentinel-current".into(),
                evidence_reference: ProofEvidenceReference::AuthorizedOpaque {
                    reference: "evidence-sentinel-current".into(),
                },
            },
        };
        old.provenance.source.push_str("-retained");
        let mut foreign = current.clone();
        foreign.observation_id = "foreign".into();
        foreign.observation_order = 99;
        foreign.baseline.workspace = "workspace-beta".into();
        foreign.provenance.source = "source-sentinel-foreign".into();
        foreign.provenance.evidence_reference = ProofEvidenceReference::AuthorizedOpaque {
            reference: "evidence-sentinel-foreign".into(),
        };

        (vec![artifact], vec![current, foreign, old])
    }

    #[test]
    fn render_review_proof_detail_exact_id_renders_recorded_and_current() {
        let selector = selector();
        let (artifacts, observations) = fixture();

        let old = render_review_proof_detail(&selector, &artifacts, &observations, "old").unwrap();
        let current =
            render_review_proof_detail(&selector, &artifacts, &observations, "current").unwrap();

        assert_eq!(
            old,
            "Observation: old\nRecorded result: Verified\nRecorded baseline: old-content (old-digest)\nCurrent proof state: Disproven"
        );
        assert_eq!(
            current,
            "Observation: current\nRecorded result: Disproven\nRecorded baseline: current (current-digest)\nCurrent proof state: Disproven"
        );
        for output in [&old, &current] {
            assert!(!output.contains("sentinel"));
            assert!(!output.contains("opaque"));
            assert!(!output.contains("source"));
            assert!(!output.contains("evidence"));
        }
    }

    #[test]
    fn render_review_proof_detail_unknown_or_foreign_id_refuses_without_fallback() {
        let selector = selector();
        let (artifacts, observations) = fixture();

        assert_eq!(
            render_review_proof_detail(&selector, &artifacts, &observations, "unknown").unwrap(),
            "Observation unavailable"
        );
        assert_eq!(
            render_review_proof_detail(&selector, &artifacts, &observations, "foreign").unwrap(),
            "Observation unavailable"
        );
    }
}

use aide_core::assurance::test_attempts::{TestAttemptResult, TestAttemptSelector};
use aide_desktop::layout_restore::ViewAvailability;
use aide_desktop::offline_host::{
    DispatchTrace, OfflineRender, OfflineReviewHost, OfflineReviewInput, ReviewContribution,
};

#[test]
fn missing_selected_stays_unavailable_without_dispatch() {
    let selector = attempts::selector("b");
    let attempt_rows = [
        attempts::observation(2, TestAttemptResult::Passed, "attempt-2"),
        attempts::observation(1, TestAttemptResult::Failed, "attempt-1"),
    ];
    let proof_selector = proof::selector();
    let (artifacts, proof_rows) = proof::fixture();
    let input = OfflineReviewInput {
        attempts_selector: &selector,
        attempts: &attempt_rows,
        proof_selector: &proof_selector,
        artifacts: &artifacts,
        proof_observations: &proof_rows,
        observation_id: "old",
    };
    let mut host = OfflineReviewHost::new(true, true, ReviewContribution::ProofDetail);
    let proof_text = host
        .render_selected(&input)
        .expect("proof renders directly");
    assert_eq!(
        proof_text,
        OfflineRender::Rendered {
            contribution: ReviewContribution::ProofDetail,
            text: "Observation: old\nRecorded result: Verified\nRecorded baseline: old-content (old-digest)\nCurrent proof state: Disproven".into(),
            dispatch: DispatchTrace::ProofDetail,
        }
    );

    host.deactivate_selected();
    let unavailable_layout = host.layout().clone();
    let selected = unavailable_layout
        .selection()
        .expect("selection is retained");
    assert_eq!(
        (
            selected.id().as_str(),
            selected.availability(),
            unavailable_layout
                .views()
                .iter()
                .map(|view| view.id().as_str())
                .collect::<Vec<_>>(),
        ),
        (
            "first-party/review-proof-detail",
            ViewAvailability::Unavailable,
            vec![
                "first-party/review-test-attempts",
                "first-party/review-proof-detail"
            ],
        )
    );
    assert_eq!(
        host.render_selected(&input)
            .expect("unavailable is a typed result"),
        OfflineRender::Unavailable {
            contribution: ReviewContribution::ProofDetail,
            id: "first-party/review-proof-detail".into(),
            dispatch: DispatchTrace::None,
        },
        "missing-selection-must-not-dispatch-survivor"
    );

    host.select(ReviewContribution::TestAttempts);
    assert_eq!(
        host.layout()
            .selection()
            .expect("survivor selected")
            .id()
            .as_str(),
        "first-party/review-test-attempts"
    );
    assert_eq!(
        host.render_selected(&input).expect("attempts render directly"),
        OfflineRender::Rendered {
            contribution: ReviewContribution::TestAttempts,
            text: "Producer: p | Invocation: i | Case: c | Baseline: b\nFirst: Failed | Final: Passed\n1. Failed\n2. Passed".into(),
            dispatch: DispatchTrace::TestAttempts,
        }
    );
}

#[test]
fn malformed_unavailable_scoped_data_is_not_evaluated() {
    let conflict = attempts::observation(9, TestAttemptResult::Failed, "first");
    let duplicate = attempts::observation(9, TestAttemptResult::Passed, "second");
    let selector = TestAttemptSelector {
        producer: "p",
        invocation: "i",
        case: "c",
        baseline: "b",
    };
    let proof_selector = proof::selector();
    let (artifacts, proof_rows) = proof::fixture();
    let input = OfflineReviewInput {
        attempts_selector: &selector,
        attempts: &[conflict, duplicate],
        proof_selector: &proof_selector,
        artifacts: &artifacts,
        proof_observations: &proof_rows,
        observation_id: "old",
    };
    let mut host = OfflineReviewHost::new(true, true, ReviewContribution::ProofDetail);
    host.deactivate_selected();
    assert!(matches!(
        host.render_selected(&input),
        Ok(OfflineRender::Unavailable {
            dispatch: DispatchTrace::None,
            ..
        })
    ));
}
