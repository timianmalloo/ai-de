//! One saved layout fact per explicit save, scoped to a workspace. Each slot
//! is keyed by a stable view ID. Scope IDs are references, never authority.
use super::{VIEWS, View};
use aide_desktop::{ViewId, restore_layout};
use serde::{Deserialize, Serialize};
use std::num::NonZeroU64;

pub(super) const MIN_ROWS: usize = 4;
pub(super) const MAX_ROWS: usize = 100;
const MAX_RETIRED_SLOTS: usize = 64;

#[derive(Deserialize, Serialize)]
pub(super) struct Layout {
    pub selected: String,
    pub slots: Vec<Slot>,
}

#[derive(Deserialize, Serialize)]
pub(super) struct Slot {
    pub id: String,
    pub hidden: bool,
    pub rows: Option<usize>,
    pub pin: Option<String>,
}

impl Slot {
    fn new(view: View) -> Self {
        Self {
            id: view.name().into(),
            hidden: false,
            rows: None,
            pin: None,
        }
    }
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            selected: View::Factory.name().into(),
            slots: VIEWS.into_iter().map(Slot::new).collect(),
        }
    }
}

impl Layout {
    pub fn load(saved: &str) -> Option<Self> {
        let mut layout: Self = serde_json::from_str(saved).ok()?;
        if layout.slots.len() > MAX_RETIRED_SLOTS + VIEWS.len()
            || layout.slots.iter().any(|slot| {
                !valid_token(&slot.id)
                    || slot
                        .rows
                        .is_some_and(|rows| !(MIN_ROWS..=MAX_ROWS).contains(&rows))
                    || slot
                        .pin
                        .as_deref()
                        .is_some_and(|id| match View::named(&slot.id) {
                            Some(view) => pin_id(view, id).as_deref() != Some(id),
                            None => !valid_token(id),
                        })
            })
        {
            return None;
        }
        let saved = layout
            .slots
            .iter()
            .map(|slot| ViewId::new(&slot.id))
            .collect::<Vec<_>>();
        let selected = ViewId::new(&layout.selected);
        restore_layout(&saved, &[], Some(&selected)).ok()?;
        if layout
            .slots
            .iter()
            .filter(|slot| View::named(&slot.id).is_none())
            .count()
            > MAX_RETIRED_SLOTS
        {
            return None;
        }
        for view in VIEWS {
            if layout.index(view.name()).is_none() {
                layout.slots.push(Slot::new(view));
            }
        }
        // Factory is the terminal's safe fallback and is always reachable.
        let factory = layout.index(View::Factory.name())?;
        layout.slots[factory].hidden = false;
        Some(layout)
    }

    pub fn legacy(selected: &str) -> Option<Self> {
        let mut layout = Self::default();
        View::named(selected)?;
        layout.selected = selected.into();
        Some(layout)
    }

    pub fn index(&self, id: &str) -> Option<usize> {
        self.slots.iter().position(|slot| slot.id == id)
    }
}

pub(super) fn pin_id(view: View, id: &str) -> Option<String> {
    if !valid_token(id) {
        return None;
    }
    match view {
        View::Source if id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit()) => {
            Some(id.to_ascii_lowercase())
        }
        View::Review if id != "trx" => Some(id.into()),
        View::Execution => id.parse::<NonZeroU64>().ok().map(|id| id.to_string()),
        _ => None,
    }
}

fn valid_token(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        && !aide_core::privacy::contains_sensitive(id.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_selection_acquires_the_built_in_slots() {
        let layout = Layout::legacy("review").unwrap();
        assert_eq!(layout.selected, "review");
        assert_eq!(layout.slots.len(), VIEWS.len());
        assert!(
            layout
                .slots
                .iter()
                .all(|slot| !slot.hidden && slot.pin.is_none())
        );
    }

    #[test]
    fn retired_focus_and_other_slots_survive_a_resave() {
        let saved = r#"{
            "selected": "proof-detail",
            "slots": [
                {"id":"proof-detail","hidden":false,"rows":6,"pin":"old"},
                {"id":"review","hidden":true,"rows":null,"pin":"prior"}
            ]
        }"#;
        let layout = Layout::load(saved).unwrap();
        let reopened = Layout::load(&serde_json::to_string(&layout).unwrap()).unwrap();
        assert_eq!(reopened.selected, "proof-detail");
        assert_eq!(reopened.slots[0].id, "proof-detail");
        assert_eq!(reopened.slots[0].rows, Some(6));
        assert_eq!(reopened.slots[0].pin.as_deref(), Some("old"));
        assert_eq!(reopened.slots[1].id, "review");
        assert!(reopened.slots[1].hidden);
        assert_eq!(reopened.slots[1].pin.as_deref(), Some("prior"));
        assert!(reopened.index("factory").is_some());
    }
}
