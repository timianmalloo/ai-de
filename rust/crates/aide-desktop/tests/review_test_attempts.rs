use aide_core::assurance::test_attempts::{
    TestAttemptObservation, TestAttemptProjectionError, TestAttemptResult, TestAttemptSelector,
};
use aide_desktop::render_review_test_attempts;

fn selector(baseline: &str) -> TestAttemptSelector<'_> {
    TestAttemptSelector {
        producer: "p",
        invocation: "i",
        case: "c",
        baseline,
    }
}

fn observation(ordinal: u64, result: TestAttemptResult, source: &str) -> TestAttemptObservation {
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
    let missing =
        render_review_test_attempts(&selector("b"), &[foreign]).expect("missing is a projection");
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
