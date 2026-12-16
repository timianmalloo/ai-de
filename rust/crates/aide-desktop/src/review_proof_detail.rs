use aide_core::assurance::proof_verifications::{
    ProofArtifactRecord, ProofVerificationObservation, ProofVerificationOutcome,
    ProofVerificationProjectionError, ProofVerificationSelector, ProofVerificationState,
    project_proof_verifications,
};

pub fn render_review_proof_detail(
    selector: &ProofVerificationSelector,
    artifacts: &[ProofArtifactRecord],
    observations: &[ProofVerificationObservation],
    observation_id: &str,
) -> Result<String, ProofVerificationProjectionError> {
    let projection = project_proof_verifications(selector, artifacts, observations)?;
    let Some(observation) = projection
        .history()
        .observations()
        .iter()
        .find(|observation| observation.observation_id == observation_id)
    else {
        return Ok("Observation unavailable".into());
    };

    Ok(format!(
        "Observation: {}\nRecorded result: {}\nRecorded baseline: {} ({})\nCurrent proof state: {}",
        observation.observation_id,
        render_outcome(observation.outcome),
        observation.baseline.content_revision,
        observation.baseline.content_digest,
        render_state(projection.state())
    ))
}

fn render_outcome(outcome: ProofVerificationOutcome) -> &'static str {
    match outcome {
        ProofVerificationOutcome::Verified => "Verified",
        ProofVerificationOutcome::Disproven => "Disproven",
        ProofVerificationOutcome::NotVerified => "Not verified",
    }
}

fn render_state(state: ProofVerificationState) -> &'static str {
    match state {
        ProofVerificationState::NoArtifact => "No artifact",
        ProofVerificationState::PresentNotVerified => "Present not verified",
        ProofVerificationState::Verified => "Verified",
        ProofVerificationState::Disproven => "Disproven",
        ProofVerificationState::StaleCompatibleHistorical => "Stale compatible historical",
    }
}
