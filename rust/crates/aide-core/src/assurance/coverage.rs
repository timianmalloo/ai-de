//! Dependency-free projection of coverage opportunities from one exact report.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverageObservation {
    pub producer: String,
    pub report: String,
    pub baseline: String,
    pub scope: String,
    pub metric_kind: CoverageMetricKind,
    pub policy: String,
    pub opportunity: String,
    pub classification: CoverageClassification,
    pub source: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoverageMetricKind {
    Line,
    Branch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoverageClassification {
    Covered,
    Uncovered,
    Excluded,
    Generated,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverageSelector<'a> {
    pub producer: &'a str,
    pub report: &'a str,
    pub baseline: &'a str,
    pub scope: &'a str,
    pub metric_kind: CoverageMetricKind,
    pub policy: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverageMeasurement {
    pub covered: usize,
    pub eligible: usize,
    pub excluded: usize,
    pub generated: usize,
    pub opportunities: Vec<CoverageOpportunityReference>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverageDisclosure {
    pub excluded: usize,
    pub generated: usize,
    pub opportunities: Vec<CoverageOpportunityReference>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverageOpportunityReference {
    pub opportunity: String,
    pub classification: CoverageClassification,
    pub opaque_source: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoverageProjection {
    Measured(CoverageMeasurement),
    NotMeasured(CoverageDisclosure),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoverageProjectionError {
    DuplicateOpportunityIdentity {
        producer: String,
        report: String,
        baseline: String,
        scope: String,
        metric_kind: CoverageMetricKind,
        policy: String,
        opportunity: String,
    },
}

pub fn project_coverage(
    selector: &CoverageSelector<'_>,
    observations: &[CoverageObservation],
) -> Result<CoverageProjection, CoverageProjectionError> {
    let matching: Vec<_> = observations
        .iter()
        .filter(|observation| {
            observation.producer == selector.producer
                && observation.report == selector.report
                && observation.baseline == selector.baseline
                && observation.scope == selector.scope
                && observation.metric_kind == selector.metric_kind
                && observation.policy == selector.policy
        })
        .collect();

    let mut identity_counts = BTreeMap::new();
    for observation in &matching {
        *identity_counts
            .entry(observation.opportunity.as_str())
            .or_insert(0_usize) += 1;
    }

    if let Some((&opportunity, _)) = identity_counts.iter().find(|(_, count)| **count > 1) {
        return Err(CoverageProjectionError::DuplicateOpportunityIdentity {
            producer: selector.producer.into(),
            report: selector.report.into(),
            baseline: selector.baseline.into(),
            scope: selector.scope.into(),
            metric_kind: selector.metric_kind,
            policy: selector.policy.into(),
            opportunity: opportunity.into(),
        });
    }

    let mut covered = 0;
    let mut uncovered = 0;
    let mut excluded = 0;
    let mut generated = 0;
    for observation in &matching {
        match observation.classification {
            CoverageClassification::Covered => covered += 1,
            CoverageClassification::Uncovered => uncovered += 1,
            CoverageClassification::Excluded => excluded += 1,
            CoverageClassification::Generated => generated += 1,
        }
    }

    let eligible = covered + uncovered;
    let opportunities = matching
        .into_iter()
        .map(|observation| CoverageOpportunityReference {
            opportunity: observation.opportunity.clone(),
            classification: observation.classification,
            opaque_source: observation.source.clone(),
        })
        .collect();

    if eligible == 0 {
        return Ok(CoverageProjection::NotMeasured(CoverageDisclosure {
            excluded,
            generated,
            opportunities,
        }));
    }

    Ok(CoverageProjection::Measured(CoverageMeasurement {
        covered,
        eligible,
        excluded,
        generated,
        opportunities,
    }))
}

#[cfg(test)]
mod tests {
    use super::{
        CoverageClassification, CoverageDisclosure, CoverageMeasurement, CoverageMetricKind,
        CoverageObservation, CoverageProjection, CoverageProjectionError, CoverageSelector,
        project_coverage,
    };

    fn observation(
        opportunity: &str,
        classification: CoverageClassification,
    ) -> CoverageObservation {
        CoverageObservation {
            producer: "collector".into(),
            report: "report-7".into(),
            baseline: "baseline-a".into(),
            scope: "src".into(),
            metric_kind: CoverageMetricKind::Line,
            policy: "policy-2".into(),
            opportunity: opportunity.into(),
            classification,
            source: "coverage.json".into(),
        }
    }

    fn selector<'a>(baseline: &'a str) -> CoverageSelector<'a> {
        CoverageSelector {
            producer: "collector",
            report: "report-7",
            baseline,
            scope: "src",
            metric_kind: CoverageMetricKind::Line,
            policy: "policy-2",
        }
    }

    #[test]
    fn project_coverage_mixed_rows_matches_exact_line_population_and_discloses_omissions() {
        let mut other_metric = observation("branch-gap", CoverageClassification::Uncovered);
        other_metric.metric_kind = CoverageMetricKind::Branch;
        let mut other_scope = observation("test-gap", CoverageClassification::Covered);
        other_scope.scope = "tests".into();
        let mut other_baseline = observation("old-gap", CoverageClassification::Uncovered);
        other_baseline.baseline = "baseline-b".into();
        let observations = [
            observation("covered", CoverageClassification::Covered),
            observation("uncovered", CoverageClassification::Uncovered),
            observation("excluded", CoverageClassification::Excluded),
            observation("generated", CoverageClassification::Generated),
            other_metric,
            other_scope,
            other_baseline,
        ];

        assert_eq!(
            project_coverage(&selector("baseline-a"), &observations),
            Ok(CoverageProjection::Measured(CoverageMeasurement {
                covered: 1,
                eligible: 2,
                excluded: 1,
                generated: 1,
                opportunities: vec![
                    super::CoverageOpportunityReference {
                        opportunity: "covered".into(),
                        classification: CoverageClassification::Covered,
                        opaque_source: "coverage.json".into(),
                    },
                    super::CoverageOpportunityReference {
                        opportunity: "uncovered".into(),
                        classification: CoverageClassification::Uncovered,
                        opaque_source: "coverage.json".into(),
                    },
                    super::CoverageOpportunityReference {
                        opportunity: "excluded".into(),
                        classification: CoverageClassification::Excluded,
                        opaque_source: "coverage.json".into(),
                    },
                    super::CoverageOpportunityReference {
                        opportunity: "generated".into(),
                        classification: CoverageClassification::Generated,
                        opaque_source: "coverage.json".into(),
                    },
                ],
            }))
        );
    }

    #[test]
    fn project_coverage_only_excluded_and_generated_is_not_measured() {
        let observations = [
            observation("excluded", CoverageClassification::Excluded),
            observation("generated", CoverageClassification::Generated),
        ];

        let projection = project_coverage(&selector("baseline-a"), &observations)
            .expect("matching observations do not conflict");
        let CoverageProjection::NotMeasured(disclosure) = projection else {
            panic!("only omitted observations must not be measured");
        };

        assert_eq!(
            disclosure,
            CoverageDisclosure {
                excluded: 1,
                generated: 1,
                opportunities: vec![
                    super::CoverageOpportunityReference {
                        opportunity: "excluded".into(),
                        classification: CoverageClassification::Excluded,
                        opaque_source: "coverage.json".into(),
                    },
                    super::CoverageOpportunityReference {
                        opportunity: "generated".into(),
                        classification: CoverageClassification::Generated,
                        opaque_source: "coverage.json".into(),
                    },
                ],
            }
        );
    }

    #[test]
    fn project_coverage_exact_cohort_returns_only_traceable_opportunity_references() {
        let mut other_report = observation("other-report", CoverageClassification::Covered);
        other_report.report = "report-8".into();
        other_report.source = "other-report.json".into();
        let mut other_baseline = observation("other-baseline", CoverageClassification::Covered);
        other_baseline.baseline = "baseline-b".into();
        other_baseline.source = "other-baseline.json".into();
        let observations = [
            observation("covered", CoverageClassification::Covered),
            observation("uncovered", CoverageClassification::Uncovered),
            observation("excluded", CoverageClassification::Excluded),
            observation("generated", CoverageClassification::Generated),
            other_report,
            other_baseline,
        ];

        let projection = project_coverage(&selector("baseline-a"), &observations)
            .expect("matching observations do not conflict");
        let CoverageProjection::Measured(measurement) = projection else {
            panic!("eligible exact-cohort observations must be measured");
        };

        assert_eq!(
            measurement
                .opportunities
                .iter()
                .map(|reference| (
                    reference.opportunity.as_str(),
                    reference.classification,
                    reference.opaque_source.as_str(),
                ))
                .collect::<Vec<_>>(),
            [
                ("covered", CoverageClassification::Covered, "coverage.json"),
                (
                    "uncovered",
                    CoverageClassification::Uncovered,
                    "coverage.json"
                ),
                (
                    "excluded",
                    CoverageClassification::Excluded,
                    "coverage.json"
                ),
                (
                    "generated",
                    CoverageClassification::Generated,
                    "coverage.json"
                ),
            ]
        );
    }

    #[test]
    fn project_coverage_wrong_baseline_is_not_measured_without_inference() {
        let observations = [observation("covered", CoverageClassification::Covered)];

        assert_eq!(
            project_coverage(&selector("missing-baseline"), &observations),
            Ok(CoverageProjection::NotMeasured(CoverageDisclosure {
                excluded: 0,
                generated: 0,
                opportunities: Vec::new(),
            }))
        );
    }

    #[test]
    fn project_coverage_duplicate_identity_returns_explicit_error() {
        let observations = [
            observation("same-opportunity", CoverageClassification::Covered),
            observation("same-opportunity", CoverageClassification::Uncovered),
        ];

        assert_eq!(
            project_coverage(&selector("baseline-a"), &observations),
            Err(CoverageProjectionError::DuplicateOpportunityIdentity {
                producer: "collector".into(),
                report: "report-7".into(),
                baseline: "baseline-a".into(),
                scope: "src".into(),
                metric_kind: CoverageMetricKind::Line,
                policy: "policy-2".into(),
                opportunity: "same-opportunity".into(),
            })
        );
    }
}
