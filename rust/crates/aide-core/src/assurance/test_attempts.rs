//! Dependency-free projection of one test case's attempt history.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestAttemptObservation {
    pub producer: String,
    pub invocation: String,
    pub case: String,
    pub baseline: String,
    pub occurrence_ordinal: u64,
    pub result: TestAttemptResult,
    pub source: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestAttemptResult {
    Passed,
    Failed,
    Skipped,
    Cancelled,
    Errored,
    NotRun,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestAttemptSelector<'a> {
    pub producer: &'a str,
    pub invocation: &'a str,
    pub case: &'a str,
    pub baseline: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestInvocationSummarySelector<'a> {
    pub producer: &'a str,
    pub invocation: &'a str,
    pub baseline: &'a str,
    pub declared_cases: &'a [&'a str],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestAttemptHistory {
    attempts: Vec<TestAttemptObservation>,
}

impl TestAttemptHistory {
    pub fn attempts(&self) -> &[TestAttemptObservation] {
        &self.attempts
    }

    pub fn first_result(&self) -> TestAttemptResult {
        self.attempts[0].result
    }

    pub fn final_result(&self) -> TestAttemptResult {
        self.attempts[self.attempts.len() - 1].result
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TestAttemptProjection {
    Recorded(TestAttemptHistory),
    NotRecorded,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TestAttemptProjectionError {
    OccurrenceOrdinalConflict {
        producer: String,
        invocation: String,
        case: String,
        baseline: String,
        ordinal: u64,
    },
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TestInvocationSummaryCounts {
    pub passed: usize,
    pub failed: usize,
    pub skipped: usize,
    pub cancelled: usize,
    pub errored: usize,
    pub not_run: usize,
    pub not_recorded: usize,
}

impl TestInvocationSummaryCounts {
    pub fn total(&self) -> usize {
        self.passed
            + self.failed
            + self.skipped
            + self.cancelled
            + self.errored
            + self.not_run
            + self.not_recorded
    }

    fn add_result(&mut self, result: TestAttemptResult) {
        match result {
            TestAttemptResult::Passed => self.passed += 1,
            TestAttemptResult::Failed => self.failed += 1,
            TestAttemptResult::Skipped => self.skipped += 1,
            TestAttemptResult::Cancelled => self.cancelled += 1,
            TestAttemptResult::Errored => self.errored += 1,
            TestAttemptResult::NotRun => self.not_run += 1,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestInvocationSummary {
    pub first: TestInvocationSummaryCounts,
    pub final_results: TestInvocationSummaryCounts,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TestInvocationSummaryError {
    DuplicateDeclaredCase { case: String },
    AttemptProjection(TestAttemptProjectionError),
}

pub fn project_test_attempts(
    selector: &TestAttemptSelector<'_>,
    observations: &[TestAttemptObservation],
) -> Result<TestAttemptProjection, TestAttemptProjectionError> {
    let mut attempts: Vec<_> = observations
        .iter()
        .filter(|attempt| {
            attempt.producer == selector.producer
                && attempt.invocation == selector.invocation
                && attempt.case == selector.case
                && attempt.baseline == selector.baseline
        })
        .cloned()
        .collect();

    if attempts.is_empty() {
        return Ok(TestAttemptProjection::NotRecorded);
    }

    attempts.sort_by_key(|attempt| attempt.occurrence_ordinal);
    for pair in attempts.windows(2) {
        if pair[0].occurrence_ordinal == pair[1].occurrence_ordinal {
            return Err(TestAttemptProjectionError::OccurrenceOrdinalConflict {
                producer: selector.producer.into(),
                invocation: selector.invocation.into(),
                case: selector.case.into(),
                baseline: selector.baseline.into(),
                ordinal: pair[0].occurrence_ordinal,
            });
        }
    }

    Ok(TestAttemptProjection::Recorded(TestAttemptHistory {
        attempts,
    }))
}

pub fn project_test_invocation_summary(
    selector: &TestInvocationSummarySelector<'_>,
    observations: &[TestAttemptObservation],
) -> Result<TestInvocationSummary, TestInvocationSummaryError> {
    for (index, case) in selector.declared_cases.iter().enumerate() {
        if selector.declared_cases[..index].contains(case) {
            return Err(TestInvocationSummaryError::DuplicateDeclaredCase {
                case: (*case).into(),
            });
        }
    }

    let mut first = TestInvocationSummaryCounts::default();
    let mut final_results = TestInvocationSummaryCounts::default();

    for case in selector.declared_cases {
        let projection = project_test_attempts(
            &TestAttemptSelector {
                producer: selector.producer,
                invocation: selector.invocation,
                case,
                baseline: selector.baseline,
            },
            observations,
        )
        .map_err(TestInvocationSummaryError::AttemptProjection)?;

        match projection {
            TestAttemptProjection::Recorded(history) => {
                first.add_result(history.first_result());
                final_results.add_result(history.final_result());
            }
            TestAttemptProjection::NotRecorded => {
                first.not_recorded += 1;
                final_results.not_recorded += 1;
            }
        }
    }

    Ok(TestInvocationSummary {
        first,
        final_results,
    })
}

#[cfg(test)]
mod tests {
    use super::{
        TestAttemptObservation, TestAttemptProjection, TestAttemptProjectionError,
        TestAttemptResult, TestAttemptSelector, project_test_attempts,
    };

    fn observation(
        ordinal: u64,
        result: TestAttemptResult,
        source: &str,
    ) -> TestAttemptObservation {
        TestAttemptObservation {
            producer: "runner".into(),
            invocation: "invocation-7".into(),
            case: "suite::case".into(),
            baseline: "baseline-a".into(),
            occurrence_ordinal: ordinal,
            result,
            source: source.into(),
        }
    }

    fn selector<'a>(baseline: &'a str) -> TestAttemptSelector<'a> {
        TestAttemptSelector {
            producer: "runner",
            invocation: "invocation-7",
            case: "suite::case",
            baseline,
        }
    }

    #[test]
    fn project_test_attempts_newest_first_orders_by_ordinal_and_preserves_sources() {
        let mut other_producer = observation(3, TestAttemptResult::Passed, "producer.json");
        other_producer.producer = "other-runner".into();
        let mut other_invocation = observation(3, TestAttemptResult::Passed, "invocation.json");
        other_invocation.invocation = "invocation-8".into();
        let mut other_case = observation(3, TestAttemptResult::Passed, "case.json");
        other_case.case = "suite::other-case".into();
        let mut other_baseline = observation(3, TestAttemptResult::Passed, "baseline.json");
        other_baseline.baseline = "baseline-b".into();
        let observations = [
            observation(2, TestAttemptResult::Passed, "attempt-2.json"),
            other_producer,
            other_invocation,
            observation(1, TestAttemptResult::Failed, "attempt-1.json"),
            other_case,
            other_baseline,
        ];

        let projection = project_test_attempts(&selector("baseline-a"), &observations)
            .expect("matching observations do not conflict");
        let TestAttemptProjection::Recorded(history) = projection else {
            panic!("matching baseline must be recorded");
        };

        assert_eq!(history.first_result(), TestAttemptResult::Failed);
        assert_eq!(history.final_result(), TestAttemptResult::Passed);
        assert_eq!(
            history
                .attempts()
                .iter()
                .map(|attempt| (
                    attempt.occurrence_ordinal,
                    attempt.result,
                    attempt.source.as_str()
                ))
                .collect::<Vec<_>>(),
            [
                (1, TestAttemptResult::Failed, "attempt-1.json"),
                (2, TestAttemptResult::Passed, "attempt-2.json"),
            ]
        );
    }

    #[test]
    fn project_test_attempts_no_matching_baseline_is_not_recorded() {
        let observations = [observation(1, TestAttemptResult::Passed, "baseline-a.json")];

        assert_eq!(
            project_test_attempts(&selector("baseline-b"), &observations),
            Ok(TestAttemptProjection::NotRecorded)
        );
    }

    #[test]
    fn project_test_attempts_duplicate_ordinal_returns_explicit_error() {
        let observations = [
            observation(1, TestAttemptResult::Failed, "first.json"),
            observation(1, TestAttemptResult::Passed, "conflicting.json"),
        ];

        assert_eq!(
            project_test_attempts(&selector("baseline-a"), &observations),
            Err(TestAttemptProjectionError::OccurrenceOrdinalConflict {
                producer: "runner".into(),
                invocation: "invocation-7".into(),
                case: "suite::case".into(),
                baseline: "baseline-a".into(),
                ordinal: 1,
            })
        );
    }

    #[test]
    fn project_test_attempts_preserves_non_pass_results_as_distinct_attempts() {
        let observations = [
            observation(4, TestAttemptResult::NotRun, "not-run.json"),
            observation(2, TestAttemptResult::Cancelled, "cancelled.json"),
            observation(1, TestAttemptResult::Skipped, "skipped.json"),
            observation(3, TestAttemptResult::Errored, "errored.json"),
        ];

        let projection = project_test_attempts(&selector("baseline-a"), &observations)
            .expect("matching observations have unique ordinals");
        let TestAttemptProjection::Recorded(history) = projection else {
            panic!("matching baseline must be recorded");
        };

        assert_eq!(history.first_result(), TestAttemptResult::Skipped);
        assert_eq!(history.final_result(), TestAttemptResult::NotRun);
        assert_eq!(
            history
                .attempts()
                .iter()
                .map(|attempt| attempt.result)
                .collect::<Vec<_>>(),
            [
                TestAttemptResult::Skipped,
                TestAttemptResult::Cancelled,
                TestAttemptResult::Errored,
                TestAttemptResult::NotRun,
            ]
        );
    }
}
