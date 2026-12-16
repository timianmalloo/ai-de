//! A view owns selection and its local commands. Restoring one grants no data access.
use super::store::Store;
use aide_desktop::{ViewAvailability, ViewId, restore_layout};
use sha2::{Digest, Sha256};
use std::{io, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Factory,
    Source,
    Review,
}

const VIEWS: [View; 3] = [View::Factory, View::Source, View::Review];

impl View {
    fn name(self) -> &'static str {
        match self {
            Self::Factory => "factory",
            Self::Source => "source",
            Self::Review => "review",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::Factory => "Factory — draft, preview, run, status, stop",
            Self::Source => "Source — . inspect [PATH], . edges latest, . source latest EDGE",
            Self::Review => "Review — . trx FILE or . BASELINE tests|coverage|evals|proofs",
        }
    }

    pub fn prompt(self) -> &'static str {
        match self {
            Self::Factory => "aide> ",
            Self::Source => "aide [source]> ",
            Self::Review => "aide [review]> ",
        }
    }
}

pub struct Views {
    key: String,
    review_available: bool,
    current: View,
    previous: Vec<View>,
}

impl Views {
    pub fn new(workspace: &Path, review_available: bool, store: &Store) -> Self {
        let key = format!(
            "layout-v1-{:x}-",
            Sha256::digest(workspace.as_os_str().as_encoded_bytes())
        );
        let mut views = Self {
            key,
            review_available,
            current: View::Factory,
            previous: Vec::new(),
        };
        if let Some((_, selected)) = store
            .records()
            .iter()
            .rev()
            .find(|(id, _)| id.starts_with(&views.key))
        {
            let saved = VIEWS.map(|v| ViewId::new(v.name()));
            let available: Vec<_> = VIEWS
                .into_iter()
                .filter(|v| views.enabled(*v))
                .map(|v| ViewId::new(v.name()))
                .collect();
            let requested = ViewId::new(selected.as_str());
            match restore_layout(&saved, &available, Some(&requested)) {
                Ok(layout) => {
                    if let Some(view) = layout
                        .selection()
                        .filter(|v| v.availability() == ViewAvailability::Available)
                        .and_then(|selection| {
                            VIEWS
                                .into_iter()
                                .find(|v| v.name() == selection.id().as_str())
                        })
                    {
                        views.select(view);
                    } else {
                        println!(
                            "Saved Review unavailable. Factory is active. Reopen with --evidence DIR to restore Review."
                        );
                    }
                }
                Err(_) => println!(
                    "Saved view is incompatible. Factory is active. Use view save to replace the selection."
                ),
            }
        }
        views
    }

    pub fn current(&self) -> View {
        self.current
    }

    fn enabled(&self, view: View) -> bool {
        view != View::Review || self.review_available
    }

    fn select(&mut self, view: View) {
        if self.current != view {
            self.previous.retain(|old| *old != view);
            self.previous.push(self.current);
            self.current = view;
        }
        println!("{}", view.description());
    }

    pub fn handle(&mut self, args: &str, store: &mut Store) -> io::Result<()> {
        match args.trim() {
            "" | "list" => {
                for view in VIEWS {
                    let state = if view == self.current {
                        "active"
                    } else if self.enabled(view) {
                        "ready"
                    } else {
                        "requires --evidence DIR"
                    };
                    println!("{}  [{state}]", view.description());
                }
            }
            "save" => {
                // Sequence is unique under the existing exclusive store lock.
                let id = format!("{}{}", self.key, store.records().len());
                store.append(&id, self.current.name())?;
                println!("Saved view selection for this workspace.");
            }
            "back" => {
                self.current = self.previous.pop().unwrap_or(View::Factory);
                println!("{}", self.current.description());
            }
            name => match VIEWS.into_iter().find(|v| v.name() == name) {
                Some(view) if self.enabled(view) => self.select(view),
                Some(_) => {
                    println!("Review unavailable. Reopen with --evidence DIR. Selection unchanged.")
                }
                None => println!("Usage: view list|factory|source|review|back|save"),
            },
        }
        Ok(())
    }
}
