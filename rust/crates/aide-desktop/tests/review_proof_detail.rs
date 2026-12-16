use aide_core::assurance::proof_verifications::{
    ProofArtifactIdentity, ProofArtifactRecord, ProofClaimRevision, ProofEvidenceReference,
    ProofVerificationObservation, ProofVerificationOutcome, ProofVerificationPolicy,
    ProofVerificationProvenance, ProofVerificationSelector, ProofVerifierIdentity,
    WorkspaceContentBaseline,
};
use aide_desktop::review_proof_detail::render_review_proof_detail;

fn selector() -> ProofVerificationSelector {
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

fn fixture() -> (Vec<ProofArtifactRecord>, Vec<ProofVerificationObservation>) {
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
