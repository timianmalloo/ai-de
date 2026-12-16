use crate::layout_restore::{RestoredLayout, ViewAvailability, ViewId, restore_layout};
use crate::render_review_test_attempts;
use crate::review_proof_detail::render_review_proof_detail;
use aide_core::assurance::proof_verifications::{
    ProofArtifactRecord, ProofVerificationObservation, ProofVerificationProjectionError,
    ProofVerificationSelector,
};
use aide_core::assurance::test_attempts::{
    TestAttemptObservation, TestAttemptProjectionError, TestAttemptSelector,
};

const TEST_ATTEMPTS_ID: &str = "first-party/review-test-attempts";
const PROOF_DETAIL_ID: &str = "first-party/review-proof-detail";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReviewContribution {
    TestAttempts,
    ProofDetail,
}

impl ReviewContribution {
    fn id(self) -> ViewId {
        ViewId::new(match self {
            Self::TestAttempts => TEST_ATTEMPTS_ID,
            Self::ProofDetail => PROOF_DETAIL_ID,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DispatchTrace {
    None,
    TestAttempts,
    ProofDetail,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OfflineRender {
    Unavailable {
        contribution: ReviewContribution,
        id: String,
        dispatch: DispatchTrace,
    },
    Rendered {
        contribution: ReviewContribution,
        text: String,
        dispatch: DispatchTrace,
    },
}

#[derive(Debug)]
pub enum OfflineHostError {
    Attempts(TestAttemptProjectionError),
    Proof(ProofVerificationProjectionError),
    MissingSelection,
    UnknownSelection(String),
}

impl From<TestAttemptProjectionError> for OfflineHostError {
    fn from(error: TestAttemptProjectionError) -> Self {
        Self::Attempts(error)
    }
}

impl From<ProofVerificationProjectionError> for OfflineHostError {
    fn from(error: ProofVerificationProjectionError) -> Self {
        Self::Proof(error)
    }
}

pub struct OfflineReviewInput<'a> {
    pub attempts_selector: &'a TestAttemptSelector<'a>,
    pub attempts: &'a [TestAttemptObservation],
    pub proof_selector: &'a ProofVerificationSelector,
    pub artifacts: &'a [ProofArtifactRecord],
    pub proof_observations: &'a [ProofVerificationObservation],
    pub observation_id: &'a str,
}

pub struct OfflineReviewHost {
    available: Vec<ViewId>,
    layout: RestoredLayout,
}

impl OfflineReviewHost {
    pub fn new(
        attempts_available: bool,
        proof_available: bool,
        selected: ReviewContribution,
    ) -> Self {
        let available = Self::available_ids(attempts_available, proof_available);
        let layout = restore_layout(&Self::saved_ids(), &available, Some(&selected.id()))
            .expect("fixed first-party ids form a valid layout");
        Self { available, layout }
    }

    pub fn layout(&self) -> &RestoredLayout {
        &self.layout
    }

    pub fn select(&mut self, selected: ReviewContribution) {
        self.layout = restore_layout(&Self::saved_ids(), &self.available, Some(&selected.id()))
            .expect("fixed first-party selection belongs to the saved layout");
    }

    pub fn deactivate_selected(&mut self) {
        let selected = self
            .layout
            .selection()
            .expect("host always has a selection")
            .id()
            .clone();
        self.available.retain(|id| id != &selected);
        self.layout = restore_layout(&Self::saved_ids(), &self.available, Some(&selected))
            .expect("deactivation preserves the selected saved id");
    }

    pub fn render_selected(
        &self,
        input: &OfflineReviewInput<'_>,
    ) -> Result<OfflineRender, OfflineHostError> {
        let selected = self
            .layout
            .selection()
            .ok_or(OfflineHostError::MissingSelection)?;
        let contribution = self.contribution(selected.id())?;
        if selected.availability() == ViewAvailability::Unavailable {
            return Ok(OfflineRender::Unavailable {
                contribution,
                id: selected.id().as_str().to_owned(),
                dispatch: DispatchTrace::None,
            });
        }
        self.render_contribution(contribution, input)
    }

    fn render_contribution(
        &self,
        contribution: ReviewContribution,
        input: &OfflineReviewInput<'_>,
    ) -> Result<OfflineRender, OfflineHostError> {
        let (text, dispatch) = match contribution {
            ReviewContribution::TestAttempts => (
                render_review_test_attempts(input.attempts_selector, input.attempts)?,
                DispatchTrace::TestAttempts,
            ),
            ReviewContribution::ProofDetail => (
                render_review_proof_detail(
                    input.proof_selector,
                    input.artifacts,
                    input.proof_observations,
                    input.observation_id,
                )?,
                DispatchTrace::ProofDetail,
            ),
        };
        Ok(OfflineRender::Rendered {
            contribution,
            text,
            dispatch,
        })
    }

    fn contribution(&self, id: &ViewId) -> Result<ReviewContribution, OfflineHostError> {
        match id.as_str() {
            TEST_ATTEMPTS_ID => Ok(ReviewContribution::TestAttempts),
            PROOF_DETAIL_ID => Ok(ReviewContribution::ProofDetail),
            value => Err(OfflineHostError::UnknownSelection(value.to_owned())),
        }
    }

    fn saved_ids() -> [ViewId; 2] {
        [
            ReviewContribution::TestAttempts.id(),
            ReviewContribution::ProofDetail.id(),
        ]
    }

    fn available_ids(attempts: bool, proof: bool) -> Vec<ViewId> {
        let mut ids = Vec::with_capacity(2);
        if attempts {
            ids.push(ReviewContribution::TestAttempts.id());
        }
        if proof {
            ids.push(ReviewContribution::ProofDetail.id());
        }
        ids
    }
}
