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
        TestInvocationSummarySelector, project_test_attempts, project_test_invocation_summary,
    },
};

fn observation(case: &str, ordinal: u64, result: TestAttemptResult) -> TestAttemptObservation {
    TestAttemptObservation {
        producer: "runner".into(),
        invocation: "invocation-absolute".into(),
        case: case.into(),
        baseline: "baseline-current".into(),
        occurrence_ordinal: ordinal,
        result,
        source: format!("opaque://attempt/{case}/{ordinal}"),
    }
}

#[test]
fn invocation_summary_freezes_absolute_buckets_without_overclaiming_other_readers() {
    let observations = [
        observation("suite::retry", 2, TestAttemptResult::Passed),
        observation("suite::retry", 1, TestAttemptResult::Failed),
        observation("suite::passed", 1, TestAttemptResult::Passed),
        observation("suite::failed", 1, TestAttemptResult::Failed),
        observation("suite::skipped", 1, TestAttemptResult::Skipped),
        observation("suite::cancelled", 1, TestAttemptResult::Cancelled),
        observation("suite::errored", 1, TestAttemptResult::Errored),
        observation("suite::not-run", 1, TestAttemptResult::NotRun),
    ];
    let retry_selector = TestAttemptSelector {
        producer: "runner",
        invocation: "invocation-absolute",
        case: "suite::retry",
        baseline: "baseline-current",
    };
    let TestAttemptProjection::Recorded(retry_history) =
        project_test_attempts(&retry_selector, &observations).unwrap()
    else {
        panic!("the exact retry case must retain its attempt history");
    };
    assert_eq!(
        retry_history
            .attempts()
            .iter()
            .map(|attempt| (attempt.occurrence_ordinal, attempt.result))
            .collect::<Vec<_>>(),
        [
            (1, TestAttemptResult::Failed),
            (2, TestAttemptResult::Passed),
        ]
    );

    let declared = [
        "suite::retry",
        "suite::passed",
        "suite::failed",
        "suite::skipped",
        "suite::cancelled",
        "suite::errored",
        "suite::not-run",
    ];
    let declared_with_absent = [
        "suite::retry",
        "suite::passed",
        "suite::failed",
        "suite::skipped",
        "suite::cancelled",
        "suite::errored",
        "suite::not-run",
        "suite::absent",
    ];
    let summary_without_absent = project_test_invocation_summary(
        &TestInvocationSummarySelector {
            producer: "runner",
            invocation: "invocation-absolute",
            baseline: "baseline-current",
            declared_cases: &declared,
        },
        &observations,
    )
    .unwrap();
    let summary_with_absent = project_test_invocation_summary(
        &TestInvocationSummarySelector {
            producer: "runner",
            invocation: "invocation-absolute",
            baseline: "baseline-current",
            declared_cases: &declared_with_absent,
        },
        &observations,
    )
    .unwrap();

    assert_eq!(
        [
            summary_without_absent.first.passed,
            summary_without_absent.first.failed,
            summary_without_absent.first.skipped,
            summary_without_absent.first.cancelled,
            summary_without_absent.first.errored,
            summary_without_absent.first.not_run,
            summary_without_absent.first.not_recorded,
        ],
        [1, 2, 1, 1, 1, 1, 0]
    );
    assert_eq!(
        [
            summary_without_absent.final_results.passed,
            summary_without_absent.final_results.failed,
            summary_without_absent.final_results.skipped,
            summary_without_absent.final_results.cancelled,
            summary_without_absent.final_results.errored,
            summary_without_absent.final_results.not_run,
            summary_without_absent.final_results.not_recorded,
        ],
        [2, 1, 1, 1, 1, 1, 0]
    );
    assert_eq!(
        [
            summary_with_absent.first.passed,
            summary_with_absent.first.failed,
            summary_with_absent.first.skipped,
            summary_with_absent.first.cancelled,
            summary_with_absent.first.errored,
            summary_with_absent.first.not_run,
            summary_with_absent.first.not_recorded,
        ],
        [1, 2, 1, 1, 1, 1, 1]
    );
    assert_eq!(
        [
            summary_with_absent.final_results.passed,
            summary_with_absent.final_results.failed,
            summary_with_absent.final_results.skipped,
            summary_with_absent.final_results.cancelled,
            summary_with_absent.final_results.errored,
            summary_with_absent.final_results.not_run,
            summary_with_absent.final_results.not_recorded,
        ],
        [2, 1, 1, 1, 1, 1, 1]
    );
    assert_eq!(summary_without_absent.first.total(), 7);
    assert_eq!(summary_without_absent.final_results.total(), 7);
    assert_eq!(summary_with_absent.first.total(), 8);
    assert_eq!(summary_with_absent.final_results.total(), 8);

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
}
