use std::collections::HashSet;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ViewId(String);

impl ViewId {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ViewAvailability {
    Available,
    Unavailable,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RestoredView {
    id: ViewId,
    availability: ViewAvailability,
}

impl RestoredView {
    pub fn id(&self) -> &ViewId {
        &self.id
    }

    pub fn availability(&self) -> ViewAvailability {
        self.availability
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RestoredLayout {
    views: Vec<RestoredView>,
    selection: Option<usize>,
}

impl RestoredLayout {
    pub fn views(&self) -> &[RestoredView] {
        &self.views
    }

    pub fn selection(&self) -> Option<&RestoredView> {
        self.selection.map(|index| &self.views[index])
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LayoutRestoreError {
    DuplicateSavedId(ViewId),
    DuplicateAvailableId(ViewId),
    SelectionNotInSavedLayout(ViewId),
}

pub fn restore_layout(
    saved: &[ViewId],
    available: &[ViewId],
    selection: Option<&ViewId>,
) -> Result<RestoredLayout, LayoutRestoreError> {
    let mut saved_ids = HashSet::with_capacity(saved.len());
    for id in saved {
        if !saved_ids.insert(id.clone()) {
            return Err(LayoutRestoreError::DuplicateSavedId(id.clone()));
        }
    }

    let mut available_ids = HashSet::with_capacity(available.len());
    for id in available {
        if !available_ids.insert(id.clone()) {
            return Err(LayoutRestoreError::DuplicateAvailableId(id.clone()));
        }
    }

    if let Some(selected) = selection {
        if !saved_ids.contains(selected) {
            return Err(LayoutRestoreError::SelectionNotInSavedLayout(
                selected.clone(),
            ));
        }
    }

    let views = saved
        .iter()
        .map(|id| RestoredView {
            id: id.clone(),
            availability: if available_ids.contains(id) {
                ViewAvailability::Available
            } else {
                ViewAvailability::Unavailable
            },
        })
        .collect();

    let selection = selection.and_then(|selected| saved.iter().position(|id| id == selected));
    Ok(RestoredLayout { views, selection })
}
