use std::num::NonZeroU64;

use aide_desktop::{
    LayoutRestoreError, NativeRecipient, ReturnIntent, ShellState, Surface, ViewAvailability,
    ViewId, restore_layout,
};

fn id(value: &str) -> ViewId {
    ViewId::new(value)
}

#[test]
fn projects_ordered_saved_views_without_changing_shell_state() {
    let saved = vec![id("A"), id("B"), id("C")];
    let available = vec![id("C"), id("A")];
    let recipient = NativeRecipient::new(NonZeroU64::new(7).expect("nonzero"));
    let mut shell = ShellState::new(Some(recipient));
    shell.open_draft();
    shell
        .edit_draft("first line\nsecond line")
        .expect("edit draft");
    let surface_before = shell.surface();
    let draft_before = shell.draft().map(str::to_owned);
    let return_before = shell.return_to_native();

    let restored = restore_layout(&saved, &available, Some(&saved[0])).expect("restore");

    assert_eq!(restored.views().len(), 3);
    assert_eq!(restored.views()[0].id(), &saved[0]);
    assert_eq!(
        restored.views()[0].availability(),
        ViewAvailability::Available
    );
    assert_eq!(restored.views()[1].id(), &saved[1]);
    assert_eq!(
        restored.views()[1].availability(),
        ViewAvailability::Unavailable
    );
    assert_eq!(restored.views()[2].id(), &saved[2]);
    assert_eq!(
        restored.views()[2].availability(),
        ViewAvailability::Available
    );
    assert_eq!(restored.selection().expect("selection").id(), &saved[0]);
    assert_eq!(
        restored.selection().expect("selection").availability(),
        ViewAvailability::Available
    );
    assert_eq!(shell.surface(), surface_before);
    assert_eq!(shell.draft().map(str::to_owned), draft_before);
    assert_eq!(shell.return_to_native(), return_before);
    assert_eq!(surface_before, Surface::Draft);
    assert_eq!(return_before, Ok(ReturnIntent::FocusNative(recipient)));
}

#[test]
fn keeps_unavailable_selection_identified_and_none_as_none() {
    let saved = vec![id("A"), id("B"), id("C")];
    let available = vec![id("A"), id("C")];

    let selected_missing =
        restore_layout(&saved, &available, Some(&saved[1])).expect("restore missing selection");
    assert_eq!(
        selected_missing.selection().expect("selection").id(),
        &saved[1]
    );
    assert_eq!(
        selected_missing
            .selection()
            .expect("selection")
            .availability(),
        ViewAvailability::Unavailable
    );
    let no_selection = restore_layout(&saved, &available, None).expect("restore without selection");
    assert!(no_selection.selection().is_none());
}

#[test]
fn refuses_duplicate_ids_and_selection_outside_saved_layout() {
    let saved_duplicate = vec![id("A"), id("A")];
    assert!(matches!(
        restore_layout(&saved_duplicate, &[id("A")], None),
        Err(LayoutRestoreError::DuplicateSavedId(value)) if value == id("A")
    ));

    let saved = vec![id("A"), id("B")];
    assert!(matches!(
        restore_layout(&saved, &[id("A"), id("A")], None),
        Err(LayoutRestoreError::DuplicateAvailableId(value)) if value == id("A")
    ));

    assert!(matches!(
        restore_layout(&saved, &[id("A")], Some(&id("C"))),
        Err(LayoutRestoreError::SelectionNotInSavedLayout(value)) if value == id("C")
    ));
}
