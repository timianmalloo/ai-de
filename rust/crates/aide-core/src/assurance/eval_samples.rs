//! Dependency-free projection of named evaluator observations for case samples.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvaluatorResult {
    Passed,
    Failed,
    Ungraded,
    Skipped,
    NotRun,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvaluationAccess {
    Denied,
    ReadOnlyAuthorized,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvaluationSelector<'a> {
    pub producer: &'a str,
    pub producer_version: &'a str,
    pub workspace_baseline: &'a str,
    pub content_baseline: &'a str,
    pub dataset: &'a str,
    pub input: &'a str,
    pub real_route: &'a str,
    pub rubric_cohort: &'a str,
    pub budget_cohort: &'a str,
    pub declared_samples: &'a [&'a str],
}

#[derive(Clone, PartialEq, Eq)]
pub struct EvaluationObservation {
    producer: String,
    producer_version: String,
    workspace_baseline: String,
    content_baseline: String,
    dataset: String,
    input: String,
    real_route: String,
    rubric_cohort: String,
    budget_cohort: String,
    sample: String,
    occurrence_ordinal: u64,
    result: EvaluatorResult,
    evidence_target: String,
    provenance: String,
}

impl EvaluationObservation {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        producer: impl Into<String>,
        producer_version: impl Into<String>,
        workspace_baseline: impl Into<String>,
        content_baseline: impl Into<String>,
        dataset: impl Into<String>,
        input: impl Into<String>,
        real_route: impl Into<String>,
        rubric_cohort: impl Into<String>,
        budget_cohort: impl Into<String>,
        sample: impl Into<String>,
        occurrence_ordinal: u64,
        result: EvaluatorResult,
        evidence_target: impl Into<String>,
        provenance: impl Into<String>,
    ) -> Self {
        Self {
            producer: producer.into(),
            producer_version: producer_version.into(),
            workspace_baseline: workspace_baseline.into(),
            content_baseline: content_baseline.into(),
            dataset: dataset.into(),
            input: input.into(),
            real_route: real_route.into(),
            rubric_cohort: rubric_cohort.into(),
            budget_cohort: budget_cohort.into(),
            sample: sample.into(),
            occurrence_ordinal,
            result,
            evidence_target: evidence_target.into(),
            provenance: provenance.into(),
        }
    }

    pub fn producer(&self) -> &str {
        &self.producer
    }

    pub fn producer_version(&self) -> &str {
        &self.producer_version
    }

    pub fn workspace_baseline(&self) -> &str {
        &self.workspace_baseline
    }

    pub fn content_baseline(&self) -> &str {
        &self.content_baseline
    }

    pub fn dataset(&self) -> &str {
        &self.dataset
    }

    pub fn input(&self) -> &str {
        &self.input
    }

    pub fn real_route(&self) -> &str {
        &self.real_route
    }

    pub fn rubric_cohort(&self) -> &str {
        &self.rubric_cohort
    }

    pub fn budget_cohort(&self) -> &str {
        &self.budget_cohort
    }

    pub fn sample(&self) -> &str {
        &self.sample
    }

    pub fn occurrence_ordinal(&self) -> u64 {
        self.occurrence_ordinal
    }

    pub fn result(&self) -> EvaluatorResult {
        self.result
    }

    pub fn provenance(&self) -> &str {
        &self.provenance
    }
}

impl std::fmt::Debug for EvaluationObservation {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EvaluationObservation")
            .field("producer", &self.producer)
            .field("producer_version", &self.producer_version)
            .field("workspace_baseline", &self.workspace_baseline)
            .field("content_baseline", &self.content_baseline)
            .field("dataset", &self.dataset)
            .field("input", &self.input)
            .field("real_route", &self.real_route)
            .field("rubric_cohort", &self.rubric_cohort)
            .field("budget_cohort", &self.budget_cohort)
            .field("sample", &self.sample)
            .field("occurrence_ordinal", &self.occurrence_ordinal)
            .field("result", &self.result)
            .field("evidence_target", &"<withheld>")
            .field("provenance", &self.provenance)
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectedEvaluationSample {
    sample: String,
    occurrence_ordinal: u64,
    result: EvaluatorResult,
    evidence_target: Option<String>,
    provenance: String,
}

impl ProjectedEvaluationSample {
    pub fn name(&self) -> &str {
        &self.sample
    }

    pub fn occurrence_ordinal(&self) -> u64 {
        self.occurrence_ordinal
    }

    pub fn result(&self) -> EvaluatorResult {
        self.result
    }

    pub fn evidence_target(&self) -> Option<&str> {
        self.evidence_target.as_deref()
    }

    pub fn provenance(&self) -> &str {
        &self.provenance
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvaluationCohort {
    samples: Vec<ProjectedEvaluationSample>,
}

impl EvaluationCohort {
    pub fn samples(&self) -> &[ProjectedEvaluationSample] {
        &self.samples
    }

    pub fn passed(&self) -> usize {
        self.samples
            .iter()
            .filter(|sample| sample.result == EvaluatorResult::Passed)
            .count()
    }

    pub fn adjudicated(&self) -> usize {
        self.samples
            .iter()
            .filter(|sample| {
                matches!(
                    sample.result,
                    EvaluatorResult::Passed | EvaluatorResult::Failed
                )
            })
            .count()
    }

    pub fn pass_rate(&self) -> Option<(usize, usize)> {
        let adjudicated = self.adjudicated();
        (adjudicated != 0).then(|| (self.passed(), adjudicated))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvaluationProjection {
    Recorded(EvaluationCohort),
    NotRecorded,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectionError {
    InvalidDeclaration { declared: usize },
    DuplicateDeclaredSample { sample: String },
    DuplicateOccurrence { sample: String, occurrence: u64 },
    ConflictingOccurrence { sample: String, occurrence: u64 },
    UndeclaredSample { sample: String },
    MissingSample { sample: String },
}

pub fn project_eval_samples(
    selector: &EvaluationSelector<'_>,
    observations: &[EvaluationObservation],
    access: EvaluationAccess,
) -> Result<EvaluationProjection, ProjectionError> {
    if selector.declared_samples.is_empty() {
        return Err(ProjectionError::InvalidDeclaration { declared: 0 });
    }
    for (index, sample) in selector.declared_samples.iter().enumerate() {
        if selector.declared_samples[..index].contains(sample) {
            return Err(ProjectionError::DuplicateDeclaredSample {
                sample: (*sample).into(),
            });
        }
    }

    let matching: Vec<_> = observations
        .iter()
        .filter(|observation| matches_cohort(selector, observation))
        .collect();
    if matching.is_empty() {
        return Ok(EvaluationProjection::NotRecorded);
    }

    for observation in &matching {
        if !selector
            .declared_samples
            .contains(&observation.sample.as_str())
        {
            return Err(ProjectionError::UndeclaredSample {
                sample: observation.sample.clone(),
            });
        }
    }

    let mut samples = Vec::with_capacity(selector.declared_samples.len());
    for declared in selector.declared_samples {
        let occurrences: Vec<_> = matching
            .iter()
            .filter(|observation| observation.sample == *declared)
            .collect();
        let first = occurrences
            .first()
            .ok_or_else(|| ProjectionError::MissingSample {
                sample: (*declared).into(),
            })?;
        if occurrences.len() > 1 {
            let duplicate = occurrences.iter().all(|observation| *observation == *first);
            let occurrence = first.occurrence_ordinal;
            return if duplicate {
                Err(ProjectionError::DuplicateOccurrence {
                    sample: (*declared).into(),
                    occurrence,
                })
            } else {
                Err(ProjectionError::ConflictingOccurrence {
                    sample: (*declared).into(),
                    occurrence,
                })
            };
        }

        samples.push(ProjectedEvaluationSample {
            sample: first.sample.clone(),
            occurrence_ordinal: first.occurrence_ordinal,
            result: first.result,
            evidence_target: matches!(access, EvaluationAccess::ReadOnlyAuthorized)
                .then(|| first.evidence_target.clone()),
            provenance: first.provenance.clone(),
        });
    }

    Ok(EvaluationProjection::Recorded(EvaluationCohort { samples }))
}

fn matches_cohort(selector: &EvaluationSelector<'_>, observation: &EvaluationObservation) -> bool {
    observation.producer == selector.producer
        && observation.producer_version == selector.producer_version
        && observation.workspace_baseline == selector.workspace_baseline
        && observation.content_baseline == selector.content_baseline
        && observation.dataset == selector.dataset
        && observation.input == selector.input
        && observation.real_route == selector.real_route
        && observation.rubric_cohort == selector.rubric_cohort
        && observation.budget_cohort == selector.budget_cohort
}

#[cfg(test)]
mod tests {
    use super::{
        EvaluationAccess, EvaluationObservation, EvaluationProjection, EvaluationSelector,
        EvaluatorResult, ProjectedEvaluationSample, ProjectionError, project_eval_samples,
    };

    const SAMPLES: [&str; 5] = [
        "sample::passed",
        "sample::failed",
        "sample::ungraded",
        "sample::skipped",
        "sample::not-run",
    ];

    fn selector<'a>() -> EvaluationSelector<'a> {
        EvaluationSelector {
            producer: "critic",
            producer_version: "2026.12.1",
            workspace_baseline: "workspace-c754ca0",
            content_baseline: "content-a4f1",
            dataset: "dataset-five",
            input: "input-v3",
            real_route: "gateway::evaluate",
            rubric_cohort: "rubric-r7",
            budget_cohort: "budget-b2",
            declared_samples: &SAMPLES,
        }
    }

    fn observation(sample: &str, result: EvaluatorResult, ordinal: u64) -> EvaluationObservation {
        EvaluationObservation::new(
            "critic",
            "2026.12.1",
            "workspace-c754ca0",
            "content-a4f1",
            "dataset-five",
            "input-v3",
            "gateway::evaluate",
            "rubric-r7",
            "budget-b2",
            sample,
            ordinal,
            result,
            format!("evidence://{sample}/{ordinal}"),
            format!("provenance://{sample}/{ordinal}"),
        )
    }

    fn five_observations() -> [EvaluationObservation; 5] {
        [
            observation(SAMPLES[0], EvaluatorResult::Passed, 1),
            observation(SAMPLES[1], EvaluatorResult::Failed, 1),
            observation(SAMPLES[2], EvaluatorResult::Ungraded, 1),
            observation(SAMPLES[3], EvaluatorResult::Skipped, 1),
            observation(SAMPLES[4], EvaluatorResult::NotRun, 1),
        ]
    }

    #[test]
    fn distinct_states_derive_one_passed_from_two_adjudicated() {
        let projection =
            project_eval_samples(&selector(), &five_observations(), EvaluationAccess::Denied)
                .expect("the five declared samples are valid");
        let EvaluationProjection::Recorded(cohort) = projection else {
            panic!("the matching cohort must be recorded");
        };

        assert_eq!(cohort.passed(), 1);
        assert_eq!(cohort.adjudicated(), 2);
        assert_eq!(cohort.pass_rate(), Some((1, 2)));
        assert_eq!(
            cohort
                .samples()
                .iter()
                .map(|sample| (sample.name(), sample.result()))
                .collect::<Vec<_>>(),
            SAMPLES
                .into_iter()
                .zip([
                    EvaluatorResult::Passed,
                    EvaluatorResult::Failed,
                    EvaluatorResult::Ungraded,
                    EvaluatorResult::Skipped,
                    EvaluatorResult::NotRun,
                ])
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn rubric_and_budget_changes_do_not_reuse_an_old_cohort() {
        let observations = five_observations();
        let original = project_eval_samples(
            &selector(),
            &observations,
            EvaluationAccess::ReadOnlyAuthorized,
        )
        .expect("the old cohort is valid");

        let mut changed_rubric = selector();
        changed_rubric.rubric_cohort = "rubric-r8";
        assert_eq!(
            project_eval_samples(
                &changed_rubric,
                &observations,
                EvaluationAccess::ReadOnlyAuthorized
            ),
            Ok(EvaluationProjection::NotRecorded)
        );

        let mut changed_budget = selector();
        changed_budget.budget_cohort = "budget-b3";
        assert_eq!(
            project_eval_samples(
                &changed_budget,
                &observations,
                EvaluationAccess::ReadOnlyAuthorized
            ),
            Ok(EvaluationProjection::NotRecorded)
        );

        assert_eq!(
            project_eval_samples(
                &selector(),
                &observations,
                EvaluationAccess::ReadOnlyAuthorized
            ),
            Ok(original)
        );
    }

    #[test]
    fn every_production_identity_dimension_must_match_exactly() {
        let observations = five_observations();
        let changed = [
            EvaluationSelector {
                producer: "other-critic",
                ..selector()
            },
            EvaluationSelector {
                producer_version: "2026.12.2",
                ..selector()
            },
            EvaluationSelector {
                workspace_baseline: "workspace-new",
                ..selector()
            },
            EvaluationSelector {
                content_baseline: "content-new",
                ..selector()
            },
            EvaluationSelector {
                dataset: "dataset-other",
                ..selector()
            },
            EvaluationSelector {
                input: "input-v4",
                ..selector()
            },
            EvaluationSelector {
                real_route: "direct::evaluate",
                ..selector()
            },
        ];

        for selected in changed {
            assert_eq!(
                project_eval_samples(&selected, &observations, EvaluationAccess::Denied),
                Ok(EvaluationProjection::NotRecorded),
                "changed identity dimension must not read another cohort"
            );
        }
    }

    #[test]
    fn unauthorized_projection_withholds_evidence_targets_but_preserves_provenance() {
        let observations = five_observations();
        assert!(!format!("{observations:?}").contains("evidence://"));
        let projection = project_eval_samples(&selector(), &observations, EvaluationAccess::Denied)
            .expect("the cohort is valid");
        let rendered = format!("{projection:?}");
        let EvaluationProjection::Recorded(cohort) = projection else {
            panic!("the matching cohort must be recorded");
        };

        assert!(
            cohort
                .samples()
                .iter()
                .all(|sample| sample.evidence_target().is_none())
        );
        assert_eq!(
            cohort.samples()[0].provenance(),
            "provenance://sample::passed/1"
        );
        assert!(!rendered.contains("evidence://"));
    }

    #[test]
    fn authorized_read_only_projection_exposes_exact_target_without_dereference() {
        let projection = project_eval_samples(
            &selector(),
            &five_observations(),
            EvaluationAccess::ReadOnlyAuthorized,
        )
        .expect("the cohort is valid");
        let EvaluationProjection::Recorded(cohort) = projection else {
            panic!("the matching cohort must be recorded");
        };

        assert_eq!(
            cohort.samples()[0].evidence_target(),
            Some("evidence://sample::passed/1")
        );
    }

    #[test]
    fn zero_adjudicated_has_no_rate_and_is_not_a_pass() {
        let observations = [
            observation(SAMPLES[0], EvaluatorResult::Ungraded, 1),
            observation(SAMPLES[1], EvaluatorResult::Skipped, 1),
            observation(SAMPLES[2], EvaluatorResult::NotRun, 1),
            observation(SAMPLES[3], EvaluatorResult::Skipped, 1),
            observation(SAMPLES[4], EvaluatorResult::Ungraded, 1),
        ];

        let projection = project_eval_samples(&selector(), &observations, EvaluationAccess::Denied)
            .expect("the cohort is valid");
        let EvaluationProjection::Recorded(cohort) = projection else {
            panic!("the matching cohort must be recorded");
        };

        assert_eq!(cohort.passed(), 0);
        assert_eq!(cohort.adjudicated(), 0);
        assert_eq!(cohort.pass_rate(), None);
    }

    #[test]
    fn duplicate_occurrence_is_rejected_instead_of_double_counted() {
        let mut observations = five_observations();
        observations[1] = observations[0].clone();

        assert_eq!(
            project_eval_samples(&selector(), &observations, EvaluationAccess::Denied),
            Err(ProjectionError::DuplicateOccurrence {
                sample: SAMPLES[0].into(),
                occurrence: 1,
            })
        );
    }

    #[test]
    fn conflicting_occurrence_is_rejected_instead_of_overwriting() {
        let mut observations = five_observations();
        observations[1] = observation(SAMPLES[0], EvaluatorResult::Failed, 1);

        assert_eq!(
            project_eval_samples(&selector(), &observations, EvaluationAccess::Denied),
            Err(ProjectionError::ConflictingOccurrence {
                sample: SAMPLES[0].into(),
                occurrence: 1,
            })
        );
    }

    #[test]
    fn valid_smaller_cohort_preserves_rates_and_declared_order() {
        let two_samples = [SAMPLES[0], SAMPLES[1]];
        let mut selected = selector();
        selected.declared_samples = &two_samples;
        let observations = [
            observation(SAMPLES[1], EvaluatorResult::Failed, 1),
            observation(SAMPLES[0], EvaluatorResult::Passed, 1),
        ];

        let projection = project_eval_samples(&selected, &observations, EvaluationAccess::Denied)
            .expect("a nonempty unique declaration is valid");
        let EvaluationProjection::Recorded(cohort) = projection else {
            panic!("the matching cohort must be recorded");
        };

        assert_eq!(cohort.passed(), 1);
        assert_eq!(cohort.adjudicated(), 2);
        assert_eq!(cohort.pass_rate(), Some((1, 2)));
        assert_eq!(
            cohort
                .samples()
                .iter()
                .map(ProjectedEvaluationSample::name)
                .collect::<Vec<_>>(),
            two_samples
        );
    }

    #[test]
    fn invalid_declaration_is_rejected_before_projection() {
        let mut selected = selector();
        selected.declared_samples = &[];

        assert_eq!(
            project_eval_samples(&selected, &[], EvaluationAccess::Denied),
            Err(ProjectionError::InvalidDeclaration { declared: 0 })
        );
    }
}
