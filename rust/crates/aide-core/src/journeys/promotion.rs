use std::borrow::Cow;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct InvestigationId(u64);

impl InvestigationId {
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    pub const fn value(self) -> u64 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WorkId(u64);

impl WorkId {
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    pub const fn value(self) -> u64 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FindingId(u64);

impl FindingId {
    pub const fn new(value: u64) -> Self {
        Self(value)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopeSnapshot {
    repository: Cow<'static, str>,
    worktree: Cow<'static, str>,
    head: Cow<'static, str>,
    dirty: bool,
}

impl ScopeSnapshot {
    pub fn new(
        repository: impl Into<Cow<'static, str>>,
        worktree: impl Into<Cow<'static, str>>,
        head: impl Into<Cow<'static, str>>,
        dirty: bool,
    ) -> Self {
        Self {
            repository: repository.into(),
            worktree: worktree.into(),
            head: head.into(),
            dirty,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    id: FindingId,
    summary: Cow<'static, str>,
}

impl Finding {
    pub fn new(id: FindingId, summary: impl Into<Cow<'static, str>>) -> Self {
        Self {
            id,
            summary: summary.into(),
        }
    }

    pub const fn id(&self) -> FindingId {
        self.id
    }

    pub fn summary(&self) -> &str {
        &self.summary
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Investigation {
    id: InvestigationId,
    scope: ScopeSnapshot,
    draft: Cow<'static, str>,
    uncertainty: Cow<'static, str>,
    finding: Finding,
}

impl Investigation {
    pub fn new(
        id: InvestigationId,
        scope: ScopeSnapshot,
        draft: impl Into<Cow<'static, str>>,
        uncertainty: impl Into<Cow<'static, str>>,
        finding: Finding,
    ) -> Self {
        Self {
            id,
            scope,
            draft: draft.into(),
            uncertainty: uncertainty.into(),
            finding,
        }
    }

    pub const fn id(&self) -> InvestigationId {
        self.id
    }

    pub const fn scope(&self) -> &ScopeSnapshot {
        &self.scope
    }

    pub fn draft(&self) -> &str {
        &self.draft
    }

    pub fn uncertainty(&self) -> &str {
        &self.uncertainty
    }

    pub const fn finding(&self) -> &Finding {
        &self.finding
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Obligation {
    text: Cow<'static, str>,
    mandatory: bool,
}

impl Obligation {
    pub fn new(text: impl Into<Cow<'static, str>>, mandatory: bool) -> Self {
        Self {
            text: text.into(),
            mandatory,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OriginKind {
    PromotedFrom,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PromotionOrigin {
    kind: OriginKind,
    investigation_id: InvestigationId,
    finding_id: FindingId,
    draft: Cow<'static, str>,
    uncertainty: Cow<'static, str>,
}

impl PromotionOrigin {
    pub const fn kind(&self) -> OriginKind {
        self.kind
    }

    pub const fn investigation_id(&self) -> InvestigationId {
        self.investigation_id
    }

    pub const fn finding_id(&self) -> FindingId {
        self.finding_id
    }

    pub fn draft(&self) -> &str {
        &self.draft
    }

    pub fn uncertainty(&self) -> &str {
        &self.uncertainty
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PromotionPreview {
    goal: Cow<'static, str>,
    scope: ScopeSnapshot,
    obligations: Vec<Obligation>,
    origin: PromotionOrigin,
}

impl PromotionPreview {
    pub fn from_investigation(
        investigation: &Investigation,
        goal: impl Into<Cow<'static, str>>,
        obligations: Vec<Obligation>,
    ) -> Self {
        Self {
            goal: goal.into(),
            scope: investigation.scope.clone(),
            obligations,
            origin: PromotionOrigin {
                kind: OriginKind::PromotedFrom,
                investigation_id: investigation.id,
                finding_id: investigation.finding.id,
                draft: investigation.draft.clone(),
                uncertainty: investigation.uncertainty.clone(),
            },
        }
    }

    pub fn goal(&self) -> &str {
        &self.goal
    }

    pub const fn scope(&self) -> &ScopeSnapshot {
        &self.scope
    }

    pub fn obligations(&self) -> &[Obligation] {
        &self.obligations
    }

    pub const fn origin(&self) -> &PromotionOrigin {
        &self.origin
    }

    pub fn cancel(self) -> PromotionCancellation {
        PromotionCancellation {
            investigation_id: self.origin.investigation_id,
        }
    }

    pub fn confirm(self, work_id: WorkId) -> Result<ProposedWork, PromotionError> {
        if work_id.value() == self.origin.investigation_id.value() {
            return Err(PromotionError::SourceIdentityReused);
        }

        Ok(ProposedWork {
            id: work_id,
            state: WorkState::Proposed,
            goal: self.goal,
            scope: self.scope,
            obligations: self.obligations,
            origin: self.origin,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PromotionCancellation {
    investigation_id: InvestigationId,
}

impl PromotionCancellation {
    pub const fn investigation_id(self) -> InvestigationId {
        self.investigation_id
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkState {
    Proposed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProposedWork {
    id: WorkId,
    state: WorkState,
    goal: Cow<'static, str>,
    scope: ScopeSnapshot,
    obligations: Vec<Obligation>,
    origin: PromotionOrigin,
}

impl ProposedWork {
    pub const fn id(&self) -> WorkId {
        self.id
    }

    pub const fn state(&self) -> WorkState {
        self.state
    }

    pub fn goal(&self) -> &str {
        &self.goal
    }

    pub const fn scope(&self) -> &ScopeSnapshot {
        &self.scope
    }

    pub fn obligations(&self) -> &[Obligation] {
        &self.obligations
    }

    pub const fn origin(&self) -> &PromotionOrigin {
        &self.origin
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PromotionError {
    SourceIdentityReused,
}

#[cfg(test)]
mod tests {
    use super::{
        Finding, FindingId, Investigation, InvestigationId, Obligation, OriginKind, PromotionError,
        PromotionPreview, ScopeSnapshot, WorkId, WorkState,
    };

    fn fixture() -> Investigation {
        Investigation::new(
            InvestigationId::new(7),
            ScopeSnapshot::new(
                "synthetic/repository",
                "synthetic/worktree",
                "synthetic-head",
                false,
            ),
            "Keep the original investigation draft.",
            "The finding remains uncertain.",
            Finding::new(FindingId::new(11), "Synthetic promotion candidate"),
        )
    }

    #[test]
    fn preview_exposes_proposed_shape_without_changing_investigation() {
        let investigation = fixture();
        let before = investigation.clone();
        let obligations = vec![Obligation::new("Verify the retained uncertainty.", true)];

        let preview = PromotionPreview::from_investigation(
            &investigation,
            "Resolve the synthetic finding.",
            obligations.clone(),
        );

        assert_eq!(preview.goal(), "Resolve the synthetic finding.");
        assert_eq!(preview.scope(), investigation.scope());
        assert_eq!(preview.obligations(), obligations);
        assert_eq!(preview.origin().kind(), OriginKind::PromotedFrom);
        assert_eq!(preview.origin().investigation_id(), investigation.id());
        assert_eq!(preview.origin().finding_id(), investigation.finding().id());
        assert_eq!(investigation, before);
    }

    #[test]
    fn cancel_creates_nothing_and_preserves_the_source() {
        let investigation = fixture();
        let before = investigation.clone();
        let preview = PromotionPreview::from_investigation(
            &investigation,
            "A proposal that is not confirmed.",
            vec![],
        );

        let cancellation = preview.cancel();

        assert_eq!(cancellation.investigation_id(), investigation.id());
        assert_eq!(investigation, before);
    }

    #[test]
    fn confirm_creates_distinct_proposed_work_with_retained_origin() {
        let investigation = fixture();
        let before = investigation.clone();
        let obligations = vec![Obligation::new(
            "Prove the narrow promotion boundary.",
            true,
        )];
        let preview = PromotionPreview::from_investigation(
            &investigation,
            "Turn the finding into proposed work.",
            obligations.clone(),
        );

        let work = preview.confirm(WorkId::new(8)).expect("distinct work id");

        assert_eq!(work.id(), WorkId::new(8));
        assert_eq!(work.state(), WorkState::Proposed);
        assert_eq!(work.goal(), "Turn the finding into proposed work.");
        assert_eq!(work.scope(), investigation.scope());
        assert_eq!(work.obligations(), obligations);
        assert_eq!(work.origin().kind(), OriginKind::PromotedFrom);
        assert_eq!(work.origin().investigation_id(), investigation.id());
        assert_eq!(work.origin().finding_id(), investigation.finding().id());
        assert_eq!(work.origin().draft(), investigation.draft());
        assert_eq!(work.origin().uncertainty(), investigation.uncertainty());
        assert_eq!(investigation, before);
    }

    #[test]
    fn confirm_refuses_reusing_the_source_identity() {
        let investigation = fixture();
        let preview =
            PromotionPreview::from_investigation(&investigation, "This must be refused.", vec![]);

        assert_eq!(
            preview.confirm(WorkId::new(investigation.id().value())),
            Err(PromotionError::SourceIdentityReused)
        );
    }
}
