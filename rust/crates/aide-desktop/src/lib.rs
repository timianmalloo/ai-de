//! Dependency-free state for the offline desktop shell.
//!
//! This model neither reads files nor owns a provider, transport, or focus API.
//! Selecting Files is not proof that a filesystem operation succeeded.

pub mod history;
pub mod review_proof_detail;

use std::num::NonZeroU64;

use aide_core::assurance::test_attempts::{
    TestAttemptProjection, TestAttemptProjectionError, TestAttemptResult, TestAttemptSelector,
    project_test_attempts,
};

/// Render a pure review of one test case's typed attempt projection.
pub fn render_review_test_attempts(
    selector: &TestAttemptSelector<'_>,
    observations: &[aide_core::assurance::test_attempts::TestAttemptObservation],
) -> Result<String, TestAttemptProjectionError> {
    let projection = project_test_attempts(selector, observations)?;
    let header = format!(
        "Producer: {} | Invocation: {} | Case: {} | Baseline: {}",
        selector.producer, selector.invocation, selector.case, selector.baseline
    );

    let TestAttemptProjection::Recorded(history) = projection else {
        return Ok(format!("{header}\nNot recorded"));
    };
    let mut rendered = format!(
        "{header}\nFirst: {} | Final: {}",
        render_test_attempt_result(history.first_result()),
        render_test_attempt_result(history.final_result())
    );
    for attempt in history.attempts() {
        rendered.push_str(&format!(
            "\n{}. {}",
            attempt.occurrence_ordinal,
            render_test_attempt_result(attempt.result)
        ));
    }
    Ok(rendered)
}

fn render_test_attempt_result(result: TestAttemptResult) -> &'static str {
    match result {
        TestAttemptResult::Passed => "Passed",
        TestAttemptResult::Failed => "Failed",
        TestAttemptResult::Skipped => "Skipped",
        TestAttemptResult::Cancelled => "Cancelled",
        TestAttemptResult::Errored => "Errored",
        TestAttemptResult::NotRun => "Not run",
    }
}

/// The selected shell surface, not the operating system's keyboard focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    Files,
    Draft,
}

/// Identity of a native recipient supplied by the host; not a liveness guarantee.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NativeRecipient(NonZeroU64);

impl NativeRecipient {
    pub const fn new(id: NonZeroU64) -> Self {
        Self(id)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DraftError {
    NotOpened,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReturnError {
    NoNativeRecipient,
}

/// A request for the host to attempt focus restoration, not proof it occurred.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReturnIntent {
    FocusNative(NativeRecipient),
}

/// Pure shell selection and transient draft state; no effectful dependencies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellState {
    surface: Surface,
    draft: Option<String>,
    native_recipient: Option<NativeRecipient>,
}

impl ShellState {
    /// Create a usable Files surface even when indexing and providers are absent.
    pub fn new(native_recipient: Option<NativeRecipient>) -> Self {
        Self {
            surface: Surface::Files,
            draft: None,
            native_recipient,
        }
    }

    pub fn surface(&self) -> Surface {
        self.surface
    }

    pub fn draft(&self) -> Option<&str> {
        self.draft.as_deref()
    }

    pub fn select_files(&mut self) {
        self.surface = Surface::Files;
    }

    /// Explicitly open a transient draft; does not request focus or dispatch.
    pub fn open_draft(&mut self) {
        self.draft.get_or_insert_with(String::new);
        self.surface = Surface::Draft;
    }

    /// Replace only the explicitly opened draft; does not request effects.
    pub fn edit_draft(&mut self, text: &str) -> Result<(), DraftError> {
        if self.surface != Surface::Draft {
            return Err(DraftError::NotOpened);
        }
        let draft = self.draft.as_mut().ok_or(DraftError::NotOpened)?;
        *draft = text.to_owned();
        Ok(())
    }

    /// Forget only the selected recipient when the host reports that identity lost.
    pub fn recipient_lost(&mut self, recipient: NativeRecipient) {
        if self.native_recipient == Some(recipient) {
            self.native_recipient = None;
        }
    }

    /// Refuse without a native recipient; never synthesize another route.
    pub fn return_to_native(&self) -> Result<ReturnIntent, ReturnError> {
        self.native_recipient
            .map(ReturnIntent::FocusNative)
            .ok_or(ReturnError::NoNativeRecipient)
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU64;

    use super::{DraftError, NativeRecipient, ReturnError, ReturnIntent, ShellState, Surface};

    #[test]
    fn offline_files_is_selectable_without_index_or_provider() {
        let mut shell = ShellState::new(None);

        assert_eq!(shell.surface(), Surface::Files);
        assert_eq!(shell.draft(), None);
        shell.open_draft();
        shell
            .edit_draft("offline\nnotes")
            .expect("draft explicitly opened");
        assert_eq!(shell.surface(), Surface::Draft);
        shell.select_files();
        assert_eq!(shell.surface(), Surface::Files);
        assert_eq!(shell.draft(), Some("offline\nnotes"));
    }

    #[test]
    fn draft_edit_requires_explicit_open_and_changes_only_draft() {
        let recipient = NativeRecipient::new(NonZeroU64::MIN);
        let mut shell = ShellState::new(Some(recipient));

        assert_eq!(shell.edit_draft("not opened"), Err(DraftError::NotOpened));
        assert_eq!(shell.draft(), None);
        shell.open_draft();
        let return_before_edit = shell.return_to_native();
        assert_eq!(shell.surface(), Surface::Draft);
        assert_eq!(shell.draft(), Some(""));

        assert_eq!(shell.edit_draft("first line\nsecond line"), Ok(()));
        assert_eq!(shell.draft(), Some("first line\nsecond line"));
        assert_eq!(shell.surface(), Surface::Draft);
        assert_eq!(shell.return_to_native(), return_before_edit);
    }

    #[test]
    fn missing_native_recipient_refuses_without_fallback() {
        let mut shell = ShellState::new(None);
        shell.open_draft();
        shell
            .edit_draft("keep\nthis")
            .expect("draft explicitly opened");

        assert_eq!(
            shell.return_to_native(),
            Err(ReturnError::NoNativeRecipient)
        );
        assert_eq!(shell.surface(), Surface::Draft);
        assert_eq!(shell.draft(), Some("keep\nthis"));
    }

    #[test]
    fn native_return_is_an_intent_not_a_focus_or_dispatch_claim() {
        for id in [7, 41] {
            let recipient = NativeRecipient::new(NonZeroU64::new(id).expect("constant nonzero"));
            let shell = ShellState::new(Some(recipient));

            assert_eq!(
                shell.return_to_native(),
                Ok(ReturnIntent::FocusNative(recipient))
            );
            assert_eq!(shell.surface(), Surface::Files);
        }
    }

    #[test]
    fn recipient_lost_other_identity_preserves_return_intent_and_draft() {
        for (a_id, b_id) in [(7, 41), (41, 7)] {
            let recipient_a = NativeRecipient::new(NonZeroU64::new(a_id).expect("nonzero"));
            let recipient_b = NativeRecipient::new(NonZeroU64::new(b_id).expect("nonzero"));
            let mut shell = ShellState::new(Some(recipient_a));
            shell.open_draft();
            shell.edit_draft("first line\nsecond line").expect("opened");

            shell.recipient_lost(recipient_b);

            assert_eq!(
                shell.return_to_native(),
                Ok(ReturnIntent::FocusNative(recipient_a))
            );
            assert_eq!(shell.surface(), Surface::Draft);
            assert_eq!(shell.draft(), Some("first line\nsecond line"));
        }
    }

    #[test]
    fn recipient_lost_selected_identity_refuses_and_preserves_draft() {
        for a_id in [7, 41] {
            let recipient_a = NativeRecipient::new(NonZeroU64::new(a_id).expect("nonzero"));
            let mut shell = ShellState::new(Some(recipient_a));
            shell.open_draft();
            shell.edit_draft("first line\nsecond line").expect("opened");

            shell.recipient_lost(recipient_a);

            assert_eq!(
                shell.return_to_native(),
                Err(ReturnError::NoNativeRecipient)
            );
            assert_eq!(shell.surface(), Surface::Draft);
            assert_eq!(shell.draft(), Some("first line\nsecond line"));

            shell.recipient_lost(recipient_a);

            assert_eq!(
                shell.return_to_native(),
                Err(ReturnError::NoNativeRecipient)
            );
            assert_eq!(shell.surface(), Surface::Draft);
            assert_eq!(shell.draft(), Some("first line\nsecond line"));
        }
    }

    #[test]
    fn recipient_lost_selected_identity_preserves_files_selection_and_draft() {
        let recipient_a = NativeRecipient::new(NonZeroU64::new(7).expect("nonzero"));
        let mut shell = ShellState::new(Some(recipient_a));
        shell.open_draft();
        shell.edit_draft("first line\nsecond line").expect("opened");
        shell.select_files();

        shell.recipient_lost(recipient_a);

        assert_eq!(
            shell.return_to_native(),
            Err(ReturnError::NoNativeRecipient)
        );
        assert_eq!(shell.surface(), Surface::Files);
        assert_eq!(shell.draft(), Some("first line\nsecond line"));
    }
}

pub mod layout_restore;
pub mod offline_host;
pub mod scan_scope;
pub use layout_restore::{
    LayoutRestoreError, RestoredLayout, RestoredView, ViewAvailability, ViewId, restore_layout,
};
