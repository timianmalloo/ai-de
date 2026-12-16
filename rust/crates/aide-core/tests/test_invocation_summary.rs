use aide_core::assurance::test_attempts::{
    TestAttemptObservation, TestAttemptProjectionError, TestAttemptResult,
    TestInvocationSummaryError, TestInvocationSummarySelector, project_test_invocation_summary,
};

fn observation(
    invocation: &str,
    case: &str,
    baseline: &str,
    ordinal: u64,
    result: TestAttemptResult,
) -> TestAttemptObservation {
    TestAttemptObservation {
        producer: "runner".into(),
        invocation: invocation.into(),
        case: case.into(),
        baseline: baseline.into(),
        occurrence_ordinal: ordinal,
        result,
        source: format!("{case}-{ordinal}.json"),
    }
}

#[test]
fn summarizes_exact_invocation_by_first_and_final_attempt() {
    let observations = [
        observation(
            "invocation-7",
            "suite::retry",
            "baseline-a",
            2,
            TestAttemptResult::Passed,
        ),
        observation(
            "invocation-7",
            "suite::retry",
            "baseline-a",
            1,
            TestAttemptResult::Failed,
        ),
        observation(
            "invocation-7",
            "suite::skip",
            "baseline-a",
            1,
            TestAttemptResult::Skipped,
        ),
        observation(
            "other-invocation",
            "suite::absent",
            "baseline-a",
            1,
            TestAttemptResult::Passed,
        ),
        observation(
            "invocation-7",
            "suite::absent",
            "other-baseline",
            1,
            TestAttemptResult::Failed,
        ),
    ];
    let declared_cases = ["suite::retry", "suite::skip", "suite::absent"];

    let summary = project_test_invocation_summary(
        &TestInvocationSummarySelector {
            producer: "runner",
            invocation: "invocation-7",
            baseline: "baseline-a",
            declared_cases: &declared_cases,
        },
        &observations,
    )
    .expect("exact cohort has valid distinct ordinals");

    assert_eq!(summary.first.total(), 3);
    assert_eq!(summary.first.failed, 1);
    assert_eq!(summary.first.skipped, 1);
    assert_eq!(summary.first.not_recorded, 1);
    assert_eq!(summary.final_results.total(), 3);
    assert_eq!(summary.final_results.passed, 1);
    assert_eq!(summary.final_results.skipped, 1);
    assert_eq!(summary.final_results.not_recorded, 1);
    assert_eq!(summary.first.passed, 0);
    assert_eq!(summary.final_results.failed, 0);
}

#[test]
fn refuses_duplicate_declared_case_without_a_partial_summary() {
    let declared_cases = ["suite::duplicate", "suite::duplicate"];

    assert_eq!(
        project_test_invocation_summary(
            &TestInvocationSummarySelector {
                producer: "runner",
                invocation: "invocation-7",
                baseline: "baseline-a",
                declared_cases: &declared_cases,
            },
            &[],
        ),
        Err(TestInvocationSummaryError::DuplicateDeclaredCase {
            case: "suite::duplicate".into(),
        })
    );
}

#[test]
fn refuses_existing_conflicting_ordinal_without_reclassifying_it() {
    let observations = [
        observation(
            "invocation-7",
            "suite::conflict",
            "baseline-a",
            1,
            TestAttemptResult::Failed,
        ),
        observation(
            "invocation-7",
            "suite::conflict",
            "baseline-a",
            1,
            TestAttemptResult::Passed,
        ),
    ];
    let declared_cases = ["suite::conflict"];

    assert_eq!(
        project_test_invocation_summary(
            &TestInvocationSummarySelector {
                producer: "runner",
                invocation: "invocation-7",
                baseline: "baseline-a",
                declared_cases: &declared_cases,
            },
            &observations,
        ),
        Err(TestInvocationSummaryError::AttemptProjection(
            TestAttemptProjectionError::OccurrenceOrdinalConflict {
                producer: "runner".into(),
                invocation: "invocation-7".into(),
                case: "suite::conflict".into(),
                baseline: "baseline-a".into(),
                ordinal: 1,
            },
        ))
    );
}

#[test]
fn keeps_non_pass_result_classes_distinct() {
    let observations = [
        observation(
            "invocation-7",
            "suite::not-run",
            "baseline-a",
            1,
            TestAttemptResult::NotRun,
        ),
        observation(
            "invocation-7",
            "suite::cancelled",
            "baseline-a",
            1,
            TestAttemptResult::Cancelled,
        ),
        observation(
            "invocation-7",
            "suite::errored",
            "baseline-a",
            1,
            TestAttemptResult::Errored,
        ),
        observation(
            "invocation-7",
            "suite::skipped",
            "baseline-a",
            1,
            TestAttemptResult::Skipped,
        ),
    ];
    let declared_cases = [
        "suite::not-run",
        "suite::cancelled",
        "suite::errored",
        "suite::skipped",
    ];

    let summary = project_test_invocation_summary(
        &TestInvocationSummarySelector {
            producer: "runner",
            invocation: "invocation-7",
            baseline: "baseline-a",
            declared_cases: &declared_cases,
        },
        &observations,
    )
    .expect("one result per declared case");

    assert_eq!(summary.first.total(), 4);
    assert_eq!(summary.first.not_run, 1);
    assert_eq!(summary.first.cancelled, 1);
    assert_eq!(summary.first.errored, 1);
    assert_eq!(summary.first.skipped, 1);
    assert_eq!(summary.first.not_recorded, 0);
    assert_eq!(summary.final_results, summary.first);
}
