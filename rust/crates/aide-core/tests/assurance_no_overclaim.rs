use aide_core::assurance::{
    coverage::{
        CoverageClassification, CoverageMetricKind, CoverageObservation, CoverageProjection,
        CoverageSelector, project_coverage,
    },
    eval_samples::{
        EvaluationAccess, EvaluationObservation, EvaluationProjection, EvaluationSelector,
        EvaluatorResult, project_eval_samples,
    },
    proof_verifications::{
        ProofArtifactIdentity, ProofArtifactRecord, ProofClaimRevision, ProofEvidenceReference,
        ProofVerificationObservation, ProofVerificationOutcome, ProofVerificationPolicy,
        ProofVerificationProvenance, ProofVerificationSelector, ProofVerificationState,
        ProofVerifierIdentity, WorkspaceContentBaseline, project_proof_verifications,
    },
    test_attempts::{
        TestAttemptObservation, TestAttemptProjection, TestAttemptResult, TestAttemptSelector,
        project_test_attempts,
    },
};

#[test]
fn project_assurance_f5_overclaim_inputs_keep_states_distinct() {
    let test_selector = TestAttemptSelector {
        producer: "runner",
        invocation: "invocation",
        case: "suite::f5",
        baseline: "baseline-current",
    };
    let test_attempts = [
        TestAttemptObservation {
            producer: "runner".into(),
            invocation: "invocation".into(),
            case: "suite::f5".into(),
            baseline: "baseline-current".into(),
            occurrence_ordinal: 2,
            result: TestAttemptResult::Passed,
            source: "opaque://attempt/2".into(),
        },
        TestAttemptObservation {
            producer: "runner".into(),
            invocation: "invocation".into(),
            case: "suite::f5".into(),
            baseline: "baseline-current".into(),
            occurrence_ordinal: 1,
            result: TestAttemptResult::Failed,
            source: "opaque://attempt/1".into(),
        },
    ];
    let TestAttemptProjection::Recorded(attempt_history) =
        project_test_attempts(&test_selector, &test_attempts).unwrap()
    else {
        panic!("the exact baseline must retain its attempt history");
    };
    assert_eq!(
        attempt_history
            .attempts()
            .iter()
            .map(|attempt| (attempt.result, attempt.source.as_str()))
            .collect::<Vec<_>>(),
        [
            (TestAttemptResult::Failed, "opaque://attempt/1"),
            (TestAttemptResult::Passed, "opaque://attempt/2"),
        ]
    );

    let branch_selector = CoverageSelector {
        producer: "collector",
        report: "report",
        baseline: "baseline-current",
        scope: "src",
        metric_kind: CoverageMetricKind::Branch,
        policy: "policy",
    };
    let line_only = [CoverageObservation {
        producer: "collector".into(),
        report: "report".into(),
        baseline: "baseline-current".into(),
        scope: "src".into(),
        metric_kind: CoverageMetricKind::Line,
        policy: "policy".into(),
        opportunity: "line-only".into(),
        classification: CoverageClassification::Covered,
        source: "opaque://coverage/line".into(),
    }];
    let CoverageProjection::NotMeasured(branch_disclosure) =
        project_coverage(&branch_selector, &line_only).unwrap()
    else {
        panic!("line evidence must not create a branch denominator");
    };
    assert_eq!(branch_disclosure.excluded, 0);
    assert_eq!(branch_disclosure.generated, 0);
    assert!(branch_disclosure.opportunities.is_empty());

    let declared_samples = ["sample::ungraded"];
    let evaluation_selector = EvaluationSelector {
        producer: "evaluator",
        producer_version: "1",
        workspace_baseline: "baseline-current",
        content_baseline: "content-current",
        dataset: "synthetic-f5",
        input: "input",
        real_route: "route",
        rubric_cohort: "rubric",
        budget_cohort: "budget",
        declared_samples: &declared_samples,
    };
    let evaluations = [EvaluationObservation::new(
        "evaluator",
        "1",
        "baseline-current",
        "content-current",
        "synthetic-f5",
        "input",
        "route",
        "rubric",
        "budget",
        "sample::ungraded",
        1,
        EvaluatorResult::Ungraded,
        "opaque://eval/sample",
        "opaque://eval/provenance",
    )];
    let EvaluationProjection::Recorded(evaluation_cohort) =
        project_eval_samples(&evaluation_selector, &evaluations, EvaluationAccess::Denied).unwrap()
    else {
        panic!("the exact declared evaluation cohort must be recorded");
    };
    assert_eq!(evaluation_cohort.adjudicated(), 0);
    assert_eq!(evaluation_cohort.pass_rate(), None);
    assert_eq!(
        evaluation_cohort.samples()[0].result(),
        EvaluatorResult::Ungraded
    );
    assert_eq!(evaluation_cohort.samples()[0].evidence_target(), None);

    let proof_selector = ProofVerificationSelector {
        claim: ProofClaimRevision {
            claim: "acceptance".into(),
            revision: 1,
        },
        artifact: ProofArtifactIdentity {
            artifact: "docs/proof/f5.json".into(),
            digest: "sha256:current-artifact".into(),
        },
        baseline: WorkspaceContentBaseline {
            workspace: "workspace-alpha".into(),
            content_revision: "content-current".into(),
            content_digest: "sha256:current-content".into(),
        },
        verifier: ProofVerifierIdentity {
            verifier: "verifier".into(),
            version: "1".into(),
        },
        policy: ProofVerificationPolicy {
            policy: "f5-proof".into(),
            revision: 1,
        },
    };
    let artifacts = [ProofArtifactRecord {
        identity: proof_selector.artifact.clone(),
        evidence_reference: ProofEvidenceReference::AuthorizedOpaque {
            reference: "opaque://proof/current-artifact".into(),
        },
    }];
    let mut historical = ProofVerificationObservation {
        observation_id: "observation-historical".into(),
        observation_order: 1,
        claim: proof_selector.claim.clone(),
        artifact: proof_selector.artifact.clone(),
        baseline: proof_selector.baseline.clone(),
        verifier: proof_selector.verifier.clone(),
        policy: proof_selector.policy.clone(),
        outcome: ProofVerificationOutcome::Verified,
        provenance: ProofVerificationProvenance {
            source: "opaque://verification/historical".into(),
            evidence_reference: ProofEvidenceReference::AuthorizedOpaque {
                reference: "opaque://verification/historical-evidence".into(),
            },
        },
    };
    historical.baseline.content_revision = "content-previous".into();
    historical.baseline.content_digest = "sha256:previous-content".into();

    let historical_projection = project_proof_verifications(
        &proof_selector,
        &artifacts,
        std::slice::from_ref(&historical),
    )
    .unwrap();
    assert_eq!(
        historical_projection.state(),
        ProofVerificationState::StaleCompatibleHistorical
    );
    assert_eq!(historical_projection.history().observations().len(), 1);
    assert_eq!(
        historical_projection.history().observations()[0].outcome,
        ProofVerificationOutcome::Verified
    );

    let mut foreign_workspace = historical.clone();
    foreign_workspace.observation_id = "observation-foreign".into();
    foreign_workspace.baseline.workspace = "workspace-foreign".into();
    let foreign_projection = project_proof_verifications(
        &proof_selector,
        &artifacts,
        std::slice::from_ref(&foreign_workspace),
    )
    .unwrap();
    assert_eq!(
        foreign_projection.state(),
        ProofVerificationState::PresentNotVerified
    );
    assert!(foreign_projection.history().observations().is_empty());
}
