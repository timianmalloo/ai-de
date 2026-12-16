//! The terminal focuses one view at a time. Layout changes preserve live owners.
mod layout;
mod scoped;

use super::entries::{EntryKind, EntryStore};
use super::store::Store;
use layout::{Layout, MAX_ROWS, MIN_ROWS, Slot, pin_id};
use sha2::{Digest, Sha256};
use std::{
    borrow::Cow,
    io::{self, Write},
    path::Path,
};

pub const HELP: &str = "view list | view NAME | view next|previous | view back | view save
view hide|show NAME | view move NAME POSITION | view size NAME ROWS|full
view pin NAME ID | view link [NAME]
Names: factory, source, review, notebook, execution, checklist.
Use . ARGS with the focused tool. Size sets the number of lines shown per read.
The terminal shows one focused view. Floating is unavailable.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Factory,
    Source,
    Review,
    Notebook,
    Execution,
    Checklist,
}

const VIEWS: [View; 6] = [
    View::Factory,
    View::Source,
    View::Review,
    View::Notebook,
    View::Execution,
    View::Checklist,
];

impl View {
    fn name(self) -> &'static str {
        match self {
            Self::Factory => "factory",
            Self::Source => "source",
            Self::Review => "review",
            Self::Notebook => "notebook",
            Self::Execution => "execution",
            Self::Checklist => "checklist",
        }
    }

    fn named(name: &str) -> Option<Self> {
        VIEWS.into_iter().find(|view| view.name() == name)
    }

    fn title(self) -> &'static str {
        match self {
            Self::Factory => "Factory",
            Self::Source => "Source",
            Self::Review => "Review",
            Self::Notebook => "Notebook",
            Self::Execution => "Execution",
            Self::Checklist => "Checklist",
        }
    }

    fn usage(self) -> &'static str {
        match self {
            Self::Factory => "draft, preview, run, status, stop",
            Self::Source => ". inspect [PATH] | . edges latest | . source latest EDGE",
            Self::Review => ". BASELINE tests|coverage|evals|proofs | . trx FILE",
            Self::Notebook => ". help | . show | . list WORK",
            Self::Execution => ". status [ID] | . history [ID]",
            Self::Checklist => ". show for the active work's obligation",
        }
    }

    pub fn prompt(self) -> &'static str {
        match self {
            Self::Factory => "aide> ",
            Self::Source => "aide [source]> ",
            Self::Review => "aide [review]> ",
            Self::Notebook => "aide [notebook]> ",
            Self::Execution => "aide [execution]> ",
            Self::Checklist => "aide [checklist]> ",
        }
    }
}

pub struct Views {
    key: String,
    review_available: bool,
    entries_available: bool,
    layout: Layout,
    current: View,
    previous: Vec<View>,
}

impl Views {
    pub fn new(
        workspace: &Path,
        review_available: bool,
        entries_available: bool,
        store: &Store,
    ) -> Self {
        let scope = format!(
            "{:x}",
            Sha256::digest(workspace.as_os_str().as_encoded_bytes())
        );
        let key = format!("layout-v2-{scope}-");
        let legacy = format!("layout-v1-{scope}-");
        let saved = store.records().iter().rev().find_map(|(id, value)| {
            if id.starts_with(&key) {
                Some(Layout::load(value))
            } else if id.starts_with(&legacy) {
                Some(Layout::legacy(value))
            } else {
                None
            }
        });
        let mut views = Self {
            key,
            review_available,
            entries_available,
            layout: Layout::default(),
            current: View::Factory,
            previous: Vec::new(),
        };
        match saved {
            Some(Some(layout)) => {
                views.layout = layout;
                let requested = &views.layout.selected;
                if let Some(view) = View::named(requested).filter(|&view| views.focusable(view)) {
                    views.select(view);
                } else if let Some(view) = View::named(requested) {
                    println!(
                        "Saved {} unavailable. Factory is active. {}",
                        view.title(),
                        views
                            .unavailable(view)
                            .unwrap_or("Use view show to make it visible.")
                    );
                } else {
                    println!(
                        "Saved view {requested} unavailable. Factory is active. Use view list to manage the saved layout."
                    );
                }
            }
            Some(None) => println!(
                "Saved layout is incompatible. Factory is active. Use view save to replace it."
            ),
            None => (),
        }
        views
    }

    pub fn current(&self) -> View {
        self.current
    }

    fn unavailable(&self, view: View) -> Option<&'static str> {
        match view {
            View::Review if !self.review_available => Some("Reopen with --evidence DIR."),
            View::Notebook | View::Checklist if !self.entries_available => {
                Some("Reopen with --entries DIR.")
            }
            View::Execution if !cfg!(windows) => Some("Comparison requires Windows."),
            _ => None,
        }
    }

    fn current_slot(&self) -> &Slot {
        &self.layout.slots[self
            .layout
            .index(self.current.name())
            .expect("built-in view slot")]
    }

    fn focusable(&self, view: View) -> bool {
        self.unavailable(view).is_none()
            && self
                .layout
                .index(view.name())
                .is_some_and(|index| !self.layout.slots[index].hidden)
    }

    fn select(&mut self, view: View) {
        if self.current != view {
            self.previous.retain(|old| *old != view);
            self.previous.push(self.current);
            self.current = view;
        }
        self.layout.selected = view.name().into();
        if let Some(id) = &self.current_slot().pin {
            println!("{} — pinned {id}. Use . help for commands.", view.title());
        } else {
            println!("{} — {}", view.title(), view.usage());
        }
    }

    fn list(&self) {
        for (position, slot) in self.layout.slots.iter().enumerate() {
            let view = View::named(&slot.id);
            let title = match view {
                Some(view) => view.title(),
                None => &slot.id,
            };
            let state = if slot.hidden {
                "Hidden"
            } else if view == Some(self.current) {
                "Active"
            } else if view.is_none_or(|view| self.unavailable(view).is_some()) {
                "Unavailable"
            } else {
                "Ready"
            };
            let scope = slot
                .pin
                .as_ref()
                .map_or_else(|| "linked".into(), |id| format!("pinned {id}"));
            let size = slot
                .rows
                .map_or_else(|| "full output".into(), |rows| format!("{rows} rows"));
            let saved = if slot.id == self.layout.selected && view != Some(self.current) {
                " | saved focus"
            } else {
                ""
            };
            println!(
                "{}. {title} — {state} | {scope} | {size}{saved}",
                position + 1
            );
            if let Some(reason) = view.and_then(|view| self.unavailable(view)) {
                println!("   {reason}");
            }
        }
        println!("Use view NAME to focus or view help for layout controls.");
    }

    pub fn handle(&mut self, args: &str, store: &mut Store) -> io::Result<()> {
        let args = args.split_whitespace().collect::<Vec<_>>();
        match args.as_slice() {
            [] | ["list"] => self.list(),
            ["help"] => println!("{HELP}"),
            ["save"] => {
                // The existing exclusive store lock serializes complete layout facts.
                let id = format!("{}{}", self.key, store.records().len());
                store.append(&id, &serde_json::to_string(&self.layout)?)?;
                println!("Saved layout for this workspace.");
            }
            ["next"] => self.cycle(true),
            ["previous"] => self.cycle(false),
            ["back"] => {
                let mut target = View::Factory;
                while let Some(view) = self.previous.pop() {
                    if self.focusable(view) {
                        target = view;
                        break;
                    }
                }
                // Back consumes history without adding the view we just left.
                if self.current != target {
                    self.current = target;
                    self.select(target);
                }
            }
            ["float", ..] => println!("Floating views are unavailable in the terminal."),
            ["link"] => self.arrange("link", self.current.name(), ""),
            [action @ ("hide" | "show" | "link"), name] => self.arrange(action, name, ""),
            [action @ ("move" | "size" | "pin"), name, value] => self.arrange(action, name, value),
            [name] => match View::named(name) {
                Some(view) if self.focusable(view) => self.select(view),
                Some(view) => println!(
                    "{} unavailable. {} Selection unchanged.",
                    view.title(),
                    self.unavailable(view)
                        .unwrap_or("Use view show NAME to reveal it."),
                ),
                None => println!("Unknown view. Use view list or view help."),
            },
            _ => println!("{HELP}"),
        }
        Ok(())
    }

    fn cycle(&mut self, forward: bool) {
        let index = self
            .layout
            .index(self.current.name())
            .expect("built-in view slot");
        let count = self.layout.slots.len();
        let next = (1..count)
            .map(|distance| {
                let offset = if forward { distance } else { count - distance };
                &self.layout.slots[(index + offset) % count]
            })
            .filter_map(|slot| View::named(&slot.id))
            .find(|&view| self.focusable(view));
        if let Some(view) = next {
            self.select(view);
        } else {
            println!("No other visible, available views.");
        }
    }

    fn arrange(&mut self, action: &str, name: &str, value: &str) {
        let Some(index) = self.layout.index(name) else {
            println!("Unknown view. Use view list.");
            return;
        };
        match action {
            "hide" if name == View::Factory.name() => {
                println!("Factory stays visible as the fallback view.");
                return;
            }
            "hide" => {
                self.layout.slots[index].hidden = true;
                if self.current.name() == name {
                    self.current = View::Factory;
                    self.select(View::Factory);
                }
            }
            "show" => self.layout.slots[index].hidden = false,
            "move" => {
                let Some(position) = value
                    .parse::<usize>()
                    .ok()
                    .filter(|n| (1..=self.layout.slots.len()).contains(n))
                else {
                    println!(
                        "Position must be between 1 and {}.",
                        self.layout.slots.len()
                    );
                    return;
                };
                let slot = self.layout.slots.remove(index);
                self.layout.slots.insert(position - 1, slot);
            }
            "size" if name == View::Factory.name() => {
                println!("Factory uses the terminal's full output.");
                return;
            }
            "size" if value == "full" => self.layout.slots[index].rows = None,
            "size" => {
                let Some(rows) = value
                    .parse::<usize>()
                    .ok()
                    .filter(|n| (MIN_ROWS..=MAX_ROWS).contains(n))
                else {
                    println!("Size must be {MIN_ROWS} to {MAX_ROWS} rows, or full.");
                    return;
                };
                self.layout.slots[index].rows = Some(rows);
            }
            "pin" => {
                let Some(id) = View::named(name).and_then(|view| pin_id(view, value)) else {
                    println!(
                        "Use view pin source SNAPSHOT (64 hex), view pin review BASELINE, or view pin execution COMPARISON_ID."
                    );
                    return;
                };
                println!("{name} — pinned {id}.");
                self.layout.slots[index].pin = Some(id);
                return;
            }
            "link" => {
                self.layout.slots[index].pin = None;
                println!("{name} — linked to the tool's regular selection.");
                return;
            }
            _ => unreachable!("validated layout command"),
        }
        self.list();
    }

    pub fn scoped_args<'a>(&self, args: &'a str) -> Option<Cow<'a, str>> {
        if self.current == View::Factory || !self.focusable(self.current) {
            println!("Select a visible tool with view NAME. Use view list for available views.");
            return None;
        }
        scoped::args(self.current, self.current_slot().pin.as_deref(), args)
    }

    pub fn output(&self, limit_rows: bool) -> impl Write + use<> {
        scoped::Output::new(
            self.current,
            self.current_slot().rows.filter(|_| limit_rows),
        )
    }
}

pub fn notebook_read(args: &str) -> bool {
    matches!(
        super::split_once_word(args).0,
        "show" | "source" | "outline" | "list" | "drafts" | "diff"
    )
}

pub fn checklist(
    entries: Option<&EntryStore>,
    active: Option<(EntryKind, u64)>,
    args: &str,
    out: &mut dyn Write,
) -> io::Result<()> {
    match args.trim() {
        "" | "show" => (),
        _ => return writeln!(out, "Checklist: use work open ID, then . show."),
    }
    let Some((EntryKind::Work, id)) = active else {
        return writeln!(
            out,
            "Open a work item with work open ID to read its checklist."
        );
    };
    let Some(obligation) = entries
        .and_then(|store| store.get(id))
        .and_then(|entry| entry.obligation.as_deref())
    else {
        return writeln!(out, "No recorded obligation for work {id}.");
    };
    writeln!(out, "Work {id} checklist\nRequired: {obligation}")
}
