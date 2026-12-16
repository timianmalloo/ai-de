//! Dependency-free, read-only projection of immutable proof verification observations.

use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofClaimRevision {
    pub claim: String,
    pub revision: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofArtifactIdentity {
    pub artifact: String,
    pub digest: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceContentBaseline {
    pub workspace: String,
    pub content_revision: String,
    pub content_digest: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofVerifierIdentity {
    pub verifier: String,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofVerificationPolicy {
    pub policy: String,
    pub revision: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProofEvidenceReference {
    Absent,
    Refused { reason: String },
    AuthorizedOpaque { reference: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofArtifactRecord {
    pub identity: ProofArtifactIdentity,
    pub evidence_reference: ProofEvidenceReference,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofVerificationSelector {
    pub claim: ProofClaimRevision,
    pub artifact: ProofArtifactIdentity,
    pub baseline: WorkspaceContentBaseline,
    pub verifier: ProofVerifierIdentity,
    pub policy: ProofVerificationPolicy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProofVerificationOutcome {
    Verified,
    Disproven,
    NotVerified,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofVerificationProvenance {
    pub source: String,
    pub evidence_reference: ProofEvidenceReference,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofVerificationObservation {
    pub observation_id: String,
    pub observation_order: u64,
    pub claim: ProofClaimRevision,
    pub artifact: ProofArtifactIdentity,
    pub baseline: WorkspaceContentBaseline,
    pub verifier: ProofVerifierIdentity,
    pub policy: ProofVerificationPolicy,
    pub outcome: ProofVerificationOutcome,
    pub provenance: ProofVerificationProvenance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProofVerificationState {
    NoArtifact,
    PresentNotVerified,
    Verified,
    Disproven,
    StaleCompatibleHistorical,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofVerificationHistory {
    observations: Vec<ProofVerificationObservation>,
}

impl ProofVerificationHistory {
    pub fn observations(&self) -> &[ProofVerificationObservation] {
        &self.observations
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofVerificationProjection {
    state: ProofVerificationState,
    artifact_reference: ProofEvidenceReference,
    history: ProofVerificationHistory,
}

impl ProofVerificationProjection {
    pub fn state(&self) -> ProofVerificationState {
        self.state
    }

    pub fn artifact_reference(&self) -> &ProofEvidenceReference {
        &self.artifact_reference
    }

    pub fn history(&self) -> &ProofVerificationHistory {
        &self.history
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProofVerificationProjectionError {
    ArtifactIdentityConflict,
    ObservationOrderConflict { order: u64 },
    ObservationIdentityConflict { observation_id: String },
}

pub fn project_proof_verifications(
    selector: &ProofVerificationSelector,
    artifacts: &[ProofArtifactRecord],
    observations: &[ProofVerificationObservation],
) -> Result<ProofVerificationProjection, ProofVerificationProjectionError> {
    let matching_artifacts: Vec<_> = artifacts
        .iter()
        .filter(|artifact| artifact.identity == selector.artifact)
        .collect();
    if matching_artifacts.is_empty() {
        return Ok(ProofVerificationProjection {
            state: ProofVerificationState::NoArtifact,
            artifact_reference: ProofEvidenceReference::Absent,
            history: ProofVerificationHistory {
                observations: Vec::new(),
            },
        });
    }
    if matching_artifacts.len() != 1 {
        return Err(ProofVerificationProjectionError::ArtifactIdentityConflict);
    }

    let artifact_reference = matching_artifacts[0].evidence_reference.clone();
    let mut compatible_history: Vec<_> = observations
        .iter()
        .filter(|observation| {
            observation.claim == selector.claim
                && observation.artifact == selector.artifact
                && observation.baseline.workspace == selector.baseline.workspace
                && observation.verifier == selector.verifier
                && observation.policy == selector.policy
        })
        .cloned()
        .collect();
    compatible_history.sort_by_key(|observation| observation.observation_order);
    for pair in compatible_history.windows(2) {
        if pair[0].observation_order == pair[1].observation_order {
            return Err(ProofVerificationProjectionError::ObservationOrderConflict {
                order: pair[0].observation_order,
            });
        }
    }
    let mut observation_ids = HashSet::with_capacity(compatible_history.len());
    for observation in &compatible_history {
        if !observation_ids.insert(observation.observation_id.as_str()) {
            return Err(
                ProofVerificationProjectionError::ObservationIdentityConflict {
                    observation_id: observation.observation_id.clone(),
                },
            );
        }
    }

    let latest_current = compatible_history
        .iter()
        .rev()
        .find(|observation| observation.baseline == selector.baseline);
    let state = if let Some(observation) = latest_current {
        match observation.outcome {
            ProofVerificationOutcome::Verified => ProofVerificationState::Verified,
            ProofVerificationOutcome::Disproven => ProofVerificationState::Disproven,
            ProofVerificationOutcome::NotVerified => ProofVerificationState::PresentNotVerified,
        }
    } else if compatible_history.is_empty() {
        ProofVerificationState::PresentNotVerified
    } else {
        ProofVerificationState::StaleCompatibleHistorical
    };

    Ok(ProofVerificationProjection {
        state,
        artifact_reference,
        history: ProofVerificationHistory {
            observations: compatible_history,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::{
        ProofArtifactIdentity, ProofArtifactRecord, ProofClaimRevision, ProofEvidenceReference,
        ProofVerificationObservation, ProofVerificationOutcome, ProofVerificationPolicy,
        ProofVerificationProjectionError, ProofVerificationProvenance, ProofVerificationSelector,
        ProofVerificationState, ProofVerifierIdentity, WorkspaceContentBaseline,
        project_proof_verifications,
    };

    fn selector() -> ProofVerificationSelector {
        ProofVerificationSelector {
            claim: ProofClaimRevision {
                claim: "claim-acceptance".into(),
                revision: 7,
            },
            artifact: ProofArtifactIdentity {
                artifact: "artifact/proof.json".into(),
                digest: "sha256:artifact-7".into(),
            },
            baseline: WorkspaceContentBaseline {
                workspace: "workspace-alpha".into(),
                content_revision: "commit-17".into(),
                content_digest: "sha256:workspace-content-17".into(),
            },
            verifier: ProofVerifierIdentity {
                verifier: "proof-verifier".into(),
                version: "3.2.1".into(),
            },
            policy: ProofVerificationPolicy {
                policy: "a2-f5-proof-policy".into(),
                revision: 4,
            },
        }
    }

    fn artifact(selector: &ProofVerificationSelector) -> ProofArtifactRecord {
        ProofArtifactRecord {
            identity: selector.artifact.clone(),
            evidence_reference: ProofEvidenceReference::AuthorizedOpaque {
                reference: "opaque://proof/retained-17".into(),
            },
        }
    }

    fn observation(
        selector: &ProofVerificationSelector,
        order: u64,
        outcome: ProofVerificationOutcome,
        source: &str,
    ) -> ProofVerificationObservation {
        ProofVerificationObservation {
            observation_id: format!("observation-{order}"),
            observation_order: order,
            claim: selector.claim.clone(),
            artifact: selector.artifact.clone(),
            baseline: selector.baseline.clone(),
            verifier: selector.verifier.clone(),
            policy: selector.policy.clone(),
            outcome,
            provenance: ProofVerificationProvenance {
                source: source.into(),
                evidence_reference: ProofEvidenceReference::AuthorizedOpaque {
                    reference: format!("opaque://verification/{order}"),
                },
            },
        }
    }

    #[test]
    fn project_proof_verifications_missing_exact_artifact_returns_no_artifact() {
        let projection = project_proof_verifications(&selector(), &[], &[]).unwrap();

        assert_eq!(projection.state(), ProofVerificationState::NoArtifact);
        assert_eq!(projection.history().observations(), []);
        assert_eq!(
            projection.artifact_reference(),
            &ProofEvidenceReference::Absent
        );
    }

    #[test]
    fn project_proof_verifications_reference_only_does_not_verify() {
        let selector = selector();
        let artifacts = [artifact(&selector)];

        let projection = project_proof_verifications(&selector, &artifacts, &[]).unwrap();

        assert_eq!(
            projection.state(),
            ProofVerificationState::PresentNotVerified
        );
        assert_eq!(
            projection.artifact_reference(),
            &ProofEvidenceReference::AuthorizedOpaque {
                reference: "opaque://proof/retained-17".into(),
            }
        );
    }

    #[test]
    fn project_proof_verifications_exact_verified_observation_is_verified() {
        let selector = selector();
        let artifacts = [artifact(&selector)];
        let observations = [observation(
            &selector,
            2,
            ProofVerificationOutcome::Verified,
            "verification-2.json",
        )];

        let projection = project_proof_verifications(&selector, &artifacts, &observations).unwrap();

        assert_eq!(projection.state(), ProofVerificationState::Verified);
        assert_eq!(projection.history().observations(), observations);
    }

    #[test]
    fn project_proof_verifications_exact_disproven_observation_is_disproven() {
        let selector = selector();
        let artifacts = [artifact(&selector)];
        let observations = [observation(
            &selector,
            1,
            ProofVerificationOutcome::Disproven,
            "disproof.json",
        )];

        let projection = project_proof_verifications(&selector, &artifacts, &observations).unwrap();

        assert_eq!(projection.state(), ProofVerificationState::Disproven);
    }

    #[test]
    fn project_proof_verifications_exact_not_verified_observation_remains_present() {
        let selector = selector();
        let artifacts = [artifact(&selector)];
        let observations = [observation(
            &selector,
            1,
            ProofVerificationOutcome::NotVerified,
            "inconclusive.json",
        )];

        let projection = project_proof_verifications(&selector, &artifacts, &observations).unwrap();

        assert_eq!(
            projection.state(),
            ProofVerificationState::PresentNotVerified
        );
        assert_eq!(projection.history().observations(), observations);
    }

    #[test]
    fn project_proof_verifications_changed_baseline_preserves_stale_history() {
        let selector = selector();
        let mut old = observation(
            &selector,
            1,
            ProofVerificationOutcome::Verified,
            "old-baseline.json",
        );
        old.baseline.content_revision = "commit-16".into();
        old.baseline.content_digest = "sha256:workspace-content-16".into();
        let artifacts = [artifact(&selector)];

        let projection =
            project_proof_verifications(&selector, &artifacts, &[old.clone()]).unwrap();

        assert_eq!(
            projection.state(),
            ProofVerificationState::StaleCompatibleHistorical
        );
        assert_eq!(projection.history().observations(), [old]);
    }

    #[test]
    fn project_proof_verifications_other_workspace_is_not_historical() {
        let selector = selector();
        let mut foreign = observation(
            &selector,
            1,
            ProofVerificationOutcome::Verified,
            "foreign-workspace.json",
        );
        foreign.baseline.workspace = "workspace-beta".into();
        foreign.baseline.content_revision = "commit-17".into();
        let artifacts = [artifact(&selector)];

        let projection = project_proof_verifications(&selector, &artifacts, &[foreign]).unwrap();

        assert_eq!(
            projection.state(),
            ProofVerificationState::PresentNotVerified
        );
        assert_eq!(projection.history().observations(), []);
    }

    #[test]
    fn project_proof_verifications_mismatched_contract_is_not_trusted() {
        let selector = selector();
        let artifacts = [artifact(&selector)];
        let mut mismatched_claim = observation(
            &selector,
            1,
            ProofVerificationOutcome::Verified,
            "claim.json",
        );
        mismatched_claim.claim.revision += 1;
        let mut mismatched_verifier = observation(
            &selector,
            2,
            ProofVerificationOutcome::Verified,
            "verifier.json",
        );
        mismatched_verifier.verifier.version = "3.2.2".into();
        let mut mismatched_policy = observation(
            &selector,
            3,
            ProofVerificationOutcome::Verified,
            "policy.json",
        );
        mismatched_policy.policy.revision += 1;
        let observations = [mismatched_claim, mismatched_verifier, mismatched_policy];

        let projection = project_proof_verifications(&selector, &artifacts, &observations).unwrap();

        assert_eq!(
            projection.state(),
            ProofVerificationState::PresentNotVerified
        );
        assert_eq!(projection.history().observations(), []);
    }

    #[test]
    fn project_proof_verifications_refused_reference_is_preserved_not_opened() {
        let selector = selector();
        let artifacts = [ProofArtifactRecord {
            identity: selector.artifact.clone(),
            evidence_reference: ProofEvidenceReference::Refused {
                reason: "not-authorized".into(),
            },
        }];

        let projection = project_proof_verifications(&selector, &artifacts, &[]).unwrap();

        assert_eq!(
            projection.artifact_reference(),
            &ProofEvidenceReference::Refused {
                reason: "not-authorized".into(),
            }
        );
        assert_eq!(
            projection.state(),
            ProofVerificationState::PresentNotVerified
        );
    }

    #[test]
    fn project_proof_verifications_duplicate_artifact_identity_is_refused() {
        let selector = selector();
        let artifacts = [artifact(&selector), artifact(&selector)];

        assert_eq!(
            project_proof_verifications(&selector, &artifacts, &[]),
            Err(ProofVerificationProjectionError::ArtifactIdentityConflict)
        );
    }

    #[test]
    fn project_proof_verifications_ambiguous_order_is_refused() {
        let selector = selector();
        let artifacts = [artifact(&selector)];
        let observations = [
            observation(
                &selector,
                9,
                ProofVerificationOutcome::Verified,
                "first.json",
            ),
            observation(
                &selector,
                9,
                ProofVerificationOutcome::Disproven,
                "second.json",
            ),
        ];

        assert_eq!(
            project_proof_verifications(&selector, &artifacts, &observations),
            Err(ProofVerificationProjectionError::ObservationOrderConflict { order: 9 })
        );
    }

    #[test]
    fn project_proof_verifications_reused_observation_id_is_refused() {
        let selector = selector();
        let artifacts = [artifact(&selector)];
        let first = observation(
            &selector,
            7,
            ProofVerificationOutcome::Verified,
            "first.json",
        );
        let mut second = observation(
            &selector,
            8,
            ProofVerificationOutcome::Disproven,
            "second.json",
        );
        second.observation_id = first.observation_id.clone();

        assert_eq!(
            project_proof_verifications(&selector, &artifacts, &[first, second]),
            Err(
                ProofVerificationProjectionError::ObservationIdentityConflict {
                    observation_id: "observation-7".into()
                }
            )
        );
    }

    #[test]
    fn project_proof_verifications_unique_orders_use_latest_without_overwriting_history() {
        let selector = selector();
        let artifacts = [artifact(&selector)];
        let observations = [
            observation(
                &selector,
                11,
                ProofVerificationOutcome::Verified,
                "later.json",
            ),
            observation(
                &selector,
                4,
                ProofVerificationOutcome::Disproven,
                "earlier.json",
            ),
        ];

        let projection = project_proof_verifications(&selector, &artifacts, &observations).unwrap();

        assert_eq!(projection.state(), ProofVerificationState::Verified);
        assert_eq!(
            projection
                .history()
                .observations()
                .iter()
                .map(|observation| observation.observation_order)
                .collect::<Vec<_>>(),
            [4, 11]
        );
    }
}
