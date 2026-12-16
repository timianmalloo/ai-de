//! Explicit local authoring, with one immutable revision fact per committed save.
mod clipboard;
mod editor;
mod projection;

use crate::entries::{EntryKind, EntryStore};
use aide_desktop::history::{History, Stream};
use editor::Editor;
use projection::Document;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::io::{self, Write};

const VERSION: u32 = 1;
// Even with six JSON bytes per control character, this fits the shared event envelope.
const MAX_BODY_BYTES: usize = 128 * 1024;
const HELP: &str = "\
Notebook commands
  notebook new ENTRY          Start a notebook for a work item or investigation.
  notebook line TEXT          Append a line; spaces after the first separator are kept.
  notebook prepare [section LINE | range FROM TO]   Copy saved source using 1-based LINE[:COL], end exclusive.
  notebook save               Save a revision. Unsaved drafts stay in this session.
  notebook list ENTRY         List saved revisions, parents and SHA-256 digests.
  notebook open ENTRY REV     Open a saved revision. Editing history requires a branch to save.
  notebook branch ENTRY REV   Start a draft with the chosen revision as parent.
  notebook drafts             List active and retained scratch drafts.
  notebook resume DRAFT       Resume a retained draft by ID.
  notebook discard            Close the selection and discard its unsaved edits.
  notebook show               Display the selected revision or draft.
  notebook view rich|source   Switch projection and show the document.
  notebook source             Show the exact UTF-8 document as a JSON string.
  notebook outline            List headings and code blocks with line numbers.
  notebook goto LINE[:COL]    Move the caret and reveal the line.
  notebook caret              Show the current line, column and UTF-8 byte offset.
  notebook fold LINE          Toggle a heading section or fenced code block.
  notebook search JSON        Find a literal and jump to its first match.
  notebook paste text         Preview Windows clipboard text at the caret. Original formatting stays on the clipboard.
  notebook insert JSON        Insert at the caret.
  notebook replace END JSON   Replace from the caret to END (LINE[:COL], exclusive).
  notebook ranges FROM..TO ... | JSON   Preview one replacement across selected ranges.
  notebook preview OLD NEW    Preview all non-overlapping literal matches (two JSON strings).
  notebook apply PREVIEW      Apply the numbered preview to this draft.
  notebook undo               Undo the most recent edit in this draft.
  notebook diff ENTRY A B     Compare revision A with revision B or the active draft (B = draft).
Positions start at 1. Columns count Unicode scalar values. LF starts a new line.
Use JSON strings for edits and search, including \\n and \\r escapes for line endings.
Rich view labels headings, lists, fenced code and simple references.
Saves are local. Recognizable credential input is refused.
";

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Revision {
    version: u32,
    owner: u64,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    parent: Option<u64>,
    body: String,
    digest: String,
}

struct Revisions {
    records: BTreeMap<u64, Revision>,
    heads: HashMap<u64, u64>,
}

impl Revisions {
    fn read(entries: &EntryStore, history: &dyn History) -> io::Result<Self> {
        let mut records: BTreeMap<u64, Revision> = BTreeMap::new();
        let mut heads = HashMap::new();
        for (seq, event) in history.read(Stream::Revision)? {
            let revision: Revision = serde_json::from_value(event)
                .map_err(|_| invalid_revision("NOTEBOOK_REVISION_FIELDS"))?;
            if revision.version != VERSION {
                return Err(invalid_revision("NOTEBOOK_REVISION_VERSION"));
            }
            if seq == 0
                || records
                    .last_key_value()
                    .is_some_and(|(last, _)| seq <= *last)
                || entries.get(revision.owner).is_none()
            {
                return Err(invalid_revision("NOTEBOOK_REVISION_IDENTITY"));
            }
            let valid_parent = match revision.parent {
                Some(parent) => records
                    .get(&parent)
                    .is_some_and(|prior| prior.owner == revision.owner),
                None => !heads.contains_key(&revision.owner),
            };
            if !valid_parent {
                return Err(invalid_revision("NOTEBOOK_REVISION_PARENT"));
            }
            if validate_body(&revision.body).is_err() || revision.digest != digest(&revision.body) {
                return Err(invalid_revision("NOTEBOOK_REVISION_BODY"));
            }
            heads.insert(revision.owner, seq);
            records.insert(seq, revision);
        }
        Ok(Self { records, heads })
    }

    fn head(&self, owner: u64) -> Option<u64> {
        self.heads.get(&owner).copied()
    }

    fn get(&self, owner: u64, seq: u64) -> io::Result<&Revision> {
        self.records
            .get(&seq)
            .filter(|record| record.owner == owner)
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "NOTEBOOK_REVISION_NOT_FOUND"))
    }
}

struct Selection {
    owner: u64,
    parent: Option<u64>,
    // Normally the parent. A branch watches the current head while using the
    // explicitly selected revision as its parent.
    expected_head: Option<u64>,
    id: u64,
    editor: Editor,
}

#[derive(Default)]
pub struct Notebook {
    active: Option<Selection>,
    scratch: BTreeMap<u64, Selection>,
    next_draft: u64,
    next_preview: u64,
    rich: bool,
}

impl Notebook {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn handle(
        &mut self,
        entries: &EntryStore,
        args: &str,
        out: &mut dyn Write,
    ) -> io::Result<()> {
        let args = args.trim_start();
        let (command, rest) = args.split_once(char::is_whitespace).unwrap_or((args, ""));
        match command {
            "line" => {
                self.editor()?.line(rest)?;
                return writeln!(out, "Line added.");
            }
            "insert" => return self.insert_suggestion(&editor::decode_one(rest)?, out),
            "replace" => {
                let (end, quoted) = rest
                    .trim_start()
                    .split_once(char::is_whitespace)
                    .ok_or_else(|| input_error("NOTEBOOK_USAGE: replace END JSON"))?;
                let editor = self.editor()?;
                editor.replace(end, &editor::decode_one(quoted)?)?;
                return editor.write_caret(out);
            }
            "paste" if rest.trim() == "text" => {
                self.next_preview += 1;
                let id = self.next_preview;
                let editor = self.editor()?;
                editor.discard_preview();
                let text = clipboard::read()?;
                editor.preview_paste(id, &text, out)?;
                return Ok(());
            }
            "ranges" => {
                self.next_preview += 1;
                let id = self.next_preview;
                return self.editor()?.ranges(id, rest, out);
            }
            "preview" => {
                let (find, replacement) = editor::decode_pair(rest)?;
                self.next_preview += 1;
                let id = self.next_preview;
                return self.editor()?.preview(id, &find, &replacement, out);
            }
            "search" => {
                let editor = self.editor()?;
                if let Some(line) = editor.search(&editor::decode_one(rest)?, out)? {
                    editor.reveal(line);
                }
                return Ok(());
            }
            _ => {}
        }

        let mut fields = rest.split_whitespace();
        match (command, fields.next(), fields.next(), fields.next()) {
            ("" | "help", None, None, None) => out.write_all(HELP.as_bytes()),
            ("new", Some(owner), None, None) => {
                self.select(entries, parse_id(owner)?, None, false, out)
            }
            ("open" | "branch", Some(owner), Some(rev), None) => self.select(
                entries,
                parse_id(owner)?,
                Some(parse_id(rev)?),
                command == "branch",
                out,
            ),
            ("list", Some(owner), None, None) => Self::list(entries, parse_id(owner)?, out),
            ("show", None, None, None) => self.show(entries, out),
            ("view", Some(mode @ ("rich" | "source")), None, None) => {
                self.editor()?;
                self.rich = mode == "rich";
                self.show(entries, out)
            }
            ("source", None, None, None) => {
                writeln!(out, "{}", editor::json(self.editor()?.text())?)
            }
            ("outline", None, None, None) => Document::read(self.editor()?.text()).outline(out),
            ("goto", Some(position), None, None) => {
                let editor = self.editor()?;
                let line = editor.goto(position)?;
                editor.reveal(line);
                editor.write_caret(out)
            }
            ("caret", None, None, None) => self.editor()?.write_caret(out),
            ("fold", Some(line), None, None) => {
                let editor = self.editor()?;
                let line = usize::try_from(parse_id(line)?)
                    .map_err(|_| input_error("NOTEBOOK_FOLD: line is out of range"))?;
                let kind = Document::read(editor.text()).fold_kind(line)?;
                let action = if editor.folds.remove(&line) {
                    "Unfolded"
                } else {
                    editor.folds.insert(line);
                    "Folded"
                };
                writeln!(out, "{action} {kind} at line {line}.")
            }
            ("apply", Some(id), None, None) => self.editor()?.apply(parse_id(id)?, out),
            ("undo", None, None, None) => self.editor()?.undo(out),
            ("drafts", None, None, None) => self.drafts(entries, out),
            ("resume", Some(id), None, None) => self.resume(parse_id(id)?, out),
            ("diff", Some(owner), Some(before), Some(after)) if fields.next().is_none() => {
                self.diff(entries, parse_id(owner)?, parse_id(before)?, after, out)
            }
            ("save", None, None, None) => self.save(entries, out),
            ("discard", None, None, None) => {
                self.active = None;
                writeln!(out, "Notebook selection closed.")
            }
            _ => Err(input_error("NOTEBOOK_USAGE: see notebook help")),
        }
    }

    /// Insert decoded completion text through the same validated path as keyboard insertion.
    pub fn insert_suggestion(&mut self, text: &str, out: &mut dyn Write) -> io::Result<()> {
        let editor = self.editor()?;
        editor.insert(text)?;
        editor.write_caret(out)
    }

    fn editor(&mut self) -> io::Result<&mut Editor> {
        self.active
            .as_mut()
            .map(|active| &mut active.editor)
            .ok_or_else(no_selection)
    }

    /// Return the exact saved text. The caller owns any separate preparation action.
    pub fn prepared(&self) -> io::Result<String> {
        self.prepared_origin()
            .and(self.active.as_ref())
            .and_then(|active| active.editor.body().map(str::to_owned))
            .ok_or_else(|| input_error("NOTEBOOK_UNSAVED: save or open a revision first"))
    }

    /// Identify the exact saved revision returned by `prepared`.
    pub fn prepared_origin(&self) -> Option<(u64, u64)> {
        let active = self
            .active
            .as_ref()
            .filter(|active| active.editor.saved())?;
        Some((active.owner, active.parent?))
    }

    pub fn selection(&self, args: &str) -> io::Result<(String, Option<[usize; 2]>)> {
        let body = self.prepared()?;
        let fields = args.split_whitespace().collect::<Vec<_>>();
        let (start, end) = match fields.as_slice() {
            [] => return Ok((body, None)),
            ["range", a, b] => (editor::offset(&body, a)?, editor::offset(&body, b)?),
            ["section", a] => {
                let line = a
                    .parse::<usize>()
                    .map_err(|_| input_error("Expected heading or code fence line"))?;
                let end = Document::read(&body).section_end(line)?;
                (
                    editor::offset(&body, a)?,
                    body.split_inclusive('\n').take(end).map(str::len).sum(),
                )
            }
            _ => {
                return Err(input_error(
                    "Use notebook prepare [section LINE | range FROM TO]",
                ));
            }
        };
        if end <= start {
            return Err(input_error("Choose a nonempty forward range"));
        }
        Ok((body[start..end].to_owned(), Some([start, end])))
    }

    pub fn discard_preview(&mut self) {
        if let Some(active) = &mut self.active {
            active.editor.discard_preview();
        }
    }

    pub fn current(entries: &EntryStore, owner: u64, revision: u64) -> bool {
        Revisions::read(entries, entries.history().as_ref())
            .is_ok_and(|rows| rows.head(owner) == Some(revision))
    }

    fn select(
        &mut self,
        entries: &EntryStore,
        owner: u64,
        revision: Option<u64>,
        branch: bool,
        out: &mut dyn Write,
    ) -> io::Result<()> {
        let kind = owner_kind(entries, owner)?;
        let history = entries.history();
        let revisions = Revisions::read(entries, history.as_ref())?;
        let head = revisions.head(owner);
        let body = match revision {
            Some(seq) => Some(revisions.get(owner, seq)?.body.clone()),
            None if head.is_none() => None,
            None => {
                return Err(input_error(
                    "NOTEBOOK_EXISTS: use notebook list, open or branch",
                ));
            }
        };
        self.next_draft += 1;
        self.activate(Selection {
            owner,
            parent: revision,
            expected_head: if branch { head } else { revision },
            id: self.next_draft,
            editor: Editor::new(body, revision.is_some() && !branch),
        });
        match revision {
            Some(seq) if branch => {
                writeln!(out, "Branch draft for {kind} {owner} from revision {seq}.")
            }
            Some(seq) => writeln!(out, "Opened revision {seq} for {kind} {owner}."),
            None => writeln!(out, "New notebook for {kind} {owner}."),
        }
    }

    fn activate(&mut self, selection: Selection) {
        if let Some(previous) = self.active.replace(selection)
            && !previous.editor.saved()
            && previous.editor.body().is_some()
        {
            self.scratch.insert(previous.id, previous);
        }
    }

    fn drafts(&self, entries: &EntryStore, out: &mut dyn Write) -> io::Result<()> {
        let drafts = self.scratch.values().map(|draft| (draft, false));
        let active = self.active.as_ref().filter(|draft| !draft.editor.saved());
        if self.scratch.is_empty() && active.is_none() {
            return writeln!(out, "No scratch drafts.");
        }
        for (draft, active) in active.into_iter().map(|draft| (draft, true)).chain(drafts) {
            let kind = owner_kind(entries, draft.owner)?;
            write!(out, "Draft {} for {kind} {}", draft.id, draft.owner)?;
            if let Some(parent) = draft.parent {
                write!(out, " from revision {parent}")?;
            }
            writeln!(out, " ({}).", if active { "active" } else { "retained" })?;
        }
        Ok(())
    }

    fn resume(&mut self, id: u64, out: &mut dyn Write) -> io::Result<()> {
        let selection = self
            .scratch
            .remove(&id)
            .ok_or_else(|| input_error("NOTEBOOK_DRAFT_NOT_FOUND: use notebook drafts"))?;
        self.activate(selection);
        writeln!(out, "Resumed draft {id}.")?;
        self.editor()?.write_caret(out)
    }

    fn diff(
        &self,
        entries: &EntryStore,
        owner: u64,
        before: u64,
        after: &str,
        out: &mut dyn Write,
    ) -> io::Result<()> {
        let kind = owner_kind(entries, owner)?;
        let history = entries.history();
        let revisions = Revisions::read(entries, history.as_ref())?;
        let baseline = &revisions.get(owner, before)?.body;
        let (label, current) = if after == "draft" {
            let draft = self
                .active
                .as_ref()
                .filter(|selection| selection.owner == owner)
                .ok_or_else(|| input_error("NOTEBOOK_DIFF_SCOPE: select a draft for this entry"))?;
            (format!("draft {}", draft.id), draft.editor.text())
        } else {
            let seq = parse_id(after)?;
            (
                format!("revision {seq}"),
                revisions.get(owner, seq)?.body.as_str(),
            )
        };
        writeln!(out, "Diff for {kind} {owner}: revision {before} -> {label}")?;
        projection::diff(baseline, current, out)
    }

    fn save(&mut self, entries: &EntryStore, out: &mut dyn Write) -> io::Result<()> {
        let active = self.active.as_mut().ok_or_else(no_selection)?;
        let kind = owner_kind(entries, active.owner)?;
        let body = active
            .editor
            .body()
            .ok_or_else(|| input_error("NOTEBOOK_EMPTY: add text first"))?;
        validate_body(body)?;
        let history = entries.history();
        let revisions = Revisions::read(entries, history.as_ref())?;
        let head = revisions.head(active.owner);
        if head != active.expected_head {
            return Err(input_error(
                "NOTEBOOK_STALE_PARENT: head changed or parent is historical; inspect the list and explicitly branch",
            ));
        }
        if let Some(parent) = active.parent {
            let prior = revisions.get(active.owner, parent)?;
            if head == Some(parent) && body == prior.body {
                active.editor.mark_saved();
                return writeln!(
                    out,
                    "Already saved as revision {parent} for {kind} {}.",
                    active.owner
                );
            }
        }

        let revision = Revision {
            version: VERSION,
            owner: active.owner,
            parent: active.parent,
            digest: digest(body),
            body: body.to_owned(),
        };
        let seq = history.append(Stream::Revision, &serde_json::to_value(&revision)?)?;
        active.parent = Some(seq);
        active.expected_head = Some(seq);
        active.editor.mark_saved();
        writeln!(
            out,
            "Saved revision {seq} for {kind} {} (sha256 {}).",
            active.owner, revision.digest
        )
    }

    fn list(entries: &EntryStore, owner: u64, out: &mut dyn Write) -> io::Result<()> {
        let kind = owner_kind(entries, owner)?;
        let history = entries.history();
        let revisions = Revisions::read(entries, history.as_ref())?;
        let Some(head) = revisions.head(owner) else {
            return writeln!(out, "No saved revisions for {kind} {owner}.");
        };
        writeln!(out, "Notebook for {kind} {owner} (head {head}):")?;
        for (seq, revision) in revisions
            .records
            .iter()
            .filter(|(_, revision)| revision.owner == owner)
        {
            let parent = revision
                .parent
                .map_or_else(|| "none".to_owned(), |parent| parent.to_string());
            writeln!(
                out,
                "revision {seq} parent {parent} sha256 {}",
                revision.digest
            )?;
        }
        Ok(())
    }

    fn show(&self, entries: &EntryStore, out: &mut dyn Write) -> io::Result<()> {
        let active = self.active.as_ref().ok_or_else(no_selection)?;
        let kind = owner_kind(entries, active.owner)?;
        match active.parent {
            Some(seq) if active.editor.saved() => {
                writeln!(out, "Revision {seq} for {kind} {}.", active.owner)?
            }
            Some(seq) => writeln!(
                out,
                "Draft for {kind} {} from revision {seq}.",
                active.owner
            )?,
            None => writeln!(out, "Draft for {kind} {}.", active.owner)?,
        }
        if self.rich {
            Document::read(active.editor.text()).render(&active.editor.folds, out)?;
            active.editor.write_caret(out)?;
        } else if let Some(body) = active.editor.body() {
            for line in body.split('\n') {
                writeln!(out, "{}", super::escape_terminal_controls(line))?;
            }
        }
        Ok(())
    }
}

fn owner_kind(entries: &EntryStore, owner: u64) -> io::Result<&'static str> {
    let entry = entries
        .get(owner)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "NOTEBOOK_ENTRY_NOT_FOUND"))?;
    Ok(match entry.kind {
        EntryKind::Work => "work",
        EntryKind::Investigation => "investigation",
    })
}

fn parse_id(text: &str) -> io::Result<u64> {
    super::positive_id(text).map_err(|_| input_error("NOTEBOOK_ID: use a positive integer"))
}

fn digest(body: &str) -> String {
    format!("{:x}", Sha256::digest(body.as_bytes()))
}

fn validate_body(body: &str) -> io::Result<()> {
    if body.len() > MAX_BODY_BYTES {
        return Err(body_limit());
    }
    let lower = body.to_ascii_lowercase();
    let assignment = lower.match_indices(['=', ':']).any(|(index, _)| {
        let key = lower[..index]
            .trim_end_matches(|ch: char| ch.is_whitespace() || matches!(ch, '\'' | '"'))
            .rsplit(|ch: char| !ch.is_ascii_alphanumeric() && !matches!(ch, '_' | '-'))
            .next()
            .unwrap_or_default();
        super::is_secret_key(key)
    });
    let private_key = lower.lines().any(|line| {
        let line = line.trim();
        line.starts_with("-----begin ") && line.ends_with("private key-----")
    });
    if assignment || aide_core::privacy::contains_sensitive(body.as_bytes()) || private_key {
        return Err(input_error(
            "NOTEBOOK_CREDENTIAL: recognizable credential input refused; discard the draft if needed",
        ));
    }
    Ok(())
}

fn no_selection() -> io::Error {
    input_error("NOTEBOOK_NO_SELECTION: use notebook new or open")
}

fn body_limit() -> io::Error {
    input_error("NOTEBOOK_BODY_LIMIT: notebook text is limited to 128 KiB")
}

fn input_error(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

fn invalid_revision(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

#[cfg(test)]
mod tests {
    use super::Notebook;
    use crate::entries::{EntryKind, EntryStore};
    use crate::store::tests::Temp;
    use aide_desktop::history::Stream;
    use serde_json::json;
    use std::{fs, io};

    fn entry_store(temp: &Temp) -> EntryStore {
        let mut entries = EntryStore::open(&temp.data(), temp.path()).unwrap();
        entries
            .save(7, EntryKind::Work, "goal", Some("proof"))
            .unwrap();
        entries
    }

    fn command(notebook: &mut Notebook, entries: &EntryStore, args: &str) -> io::Result<()> {
        notebook.handle(entries, args, &mut io::sink())
    }

    #[test]
    fn prepared_is_exact_and_requires_a_saved_selection() {
        let temp = Temp::new();
        let entries = entry_store(&temp);
        let mut notebook = Notebook::new();
        assert!(notebook.prepared().is_err());
        for input in ["new 7", "line", "line   λ\t  ", "line", "save"] {
            command(&mut notebook, &entries, input).unwrap();
        }
        let prepared = notebook.prepared().unwrap();
        assert_eq!(prepared.as_bytes(), "\n  λ\t  \n".as_bytes());
        command(&mut notebook, &entries, "line more").unwrap();
        assert!(notebook.prepared().is_err());
        assert!(command(&mut notebook, &entries, "open 7 999").is_err());
        command(&mut notebook, &entries, "save").unwrap();
        assert_eq!(notebook.prepared().unwrap(), "\n  λ\t  \n\nmore");
        command(&mut notebook, &entries, "open 7 2").unwrap();
        assert_eq!(notebook.prepared().unwrap(), prepared);
        assert!(entries.history().read(Stream::Attempt).unwrap().is_empty());
    }

    #[test]
    fn prepared_origin_tracks_saved_identity_and_suggestion_edits() {
        let temp = Temp::new();
        let entries = entry_store(&temp);
        let mut notebook = Notebook::new();
        assert_eq!(notebook.prepared_origin(), None);
        for input in [
            "new 7",
            "line λ",
            "save",
            "view rich",
            "goto 1:2",
            "preview \"λ\" \"other\"",
        ] {
            command(&mut notebook, &entries, input).unwrap();
        }
        assert_eq!(notebook.prepared_origin(), Some((7, 2)));
        let mut output = Vec::new();
        notebook.insert_suggestion("🦀\t ", &mut output).unwrap();
        assert_eq!(notebook.prepared_origin(), None);
        assert!(
            command(&mut notebook, &entries, "apply 1")
                .unwrap_err()
                .to_string()
                .contains("NOTEBOOK_STALE_PREVIEW")
        );
        command(&mut notebook, &entries, "undo").unwrap();
        assert_eq!(notebook.prepared_origin(), None);
        assert!(notebook.prepared().is_err());
        command(&mut notebook, &entries, "save").unwrap();
        assert_eq!(notebook.prepared_origin(), Some((7, 2)));
        assert_eq!(notebook.prepared().unwrap(), "λ");

        notebook.insert_suggestion("🦀\t ", &mut output).unwrap();
        command(&mut notebook, &entries, "save").unwrap();
        assert_eq!(notebook.prepared_origin(), Some((7, 3)));
        assert_eq!(notebook.prepared().unwrap(), "λ🦀\t ");
    }

    #[test]
    fn branch_conflicts_if_the_head_moves_after_it_is_opened() {
        let temp = Temp::new();
        let entries = entry_store(&temp);
        let mut left = Notebook::new();
        let mut right = Notebook::new();
        for input in [
            "new 7",
            "line base",
            "save",
            "line next",
            "save",
            "line newer",
        ] {
            command(&mut left, &entries, input).unwrap();
        }
        command(&mut right, &entries, "branch 7 2").unwrap();
        command(&mut right, &entries, "line divergent").unwrap();
        command(&mut left, &entries, "save").unwrap();
        let error = command(&mut right, &entries, "save").unwrap_err();
        assert!(error.to_string().contains("NOTEBOOK_STALE_PARENT"));
        assert!(right.prepared().is_err());
        assert_eq!(entries.history().read(Stream::Revision).unwrap().len(), 3);
    }

    #[test]
    fn a_failed_append_cannot_publish_preparation_or_a_save_receipt() {
        let temp = Temp::new();
        let entries = entry_store(&temp);
        let mut notebook = Notebook::new();
        command(&mut notebook, &entries, "new 7").unwrap();
        command(&mut notebook, &entries, "line payload").unwrap();
        fs::create_dir(temp.data().join("pending")).unwrap();
        let mut receipt = Vec::new();
        assert!(notebook.handle(&entries, "save", &mut receipt).is_err());
        assert!(receipt.is_empty());
        assert!(notebook.prepared().is_err());
        assert!(entries.history().read(Stream::Revision).unwrap().is_empty());
    }

    #[test]
    fn invalid_revision_events_fail_closed_without_rewriting_history() {
        for invalid in [
            json!({"version": 2, "owner": 7, "parent": null, "body": "x", "digest": "unknown"}),
            json!({"version": 1, "owner": 7, "parent": null, "body": "x", "digest": "incorrect"}),
            json!({"version": 1, "owner": 7, "parent": 1, "body": "x", "digest":
                "2d711642b726b04401627ca9fbac32f5c8530fb1903cc4db02258717921a4881"}),
            json!({"version": 1, "owner": 7, "body": "x", "digest":
                "2d711642b726b04401627ca9fbac32f5c8530fb1903cc4db02258717921a4881"}),
        ] {
            let temp = Temp::new();
            let entries = entry_store(&temp);
            let history = entries.history();
            history.append(Stream::Revision, &invalid).unwrap();
            let mut notebook = Notebook::new();
            assert_eq!(
                command(&mut notebook, &entries, "list 7")
                    .unwrap_err()
                    .kind(),
                io::ErrorKind::InvalidData
            );
            assert!(notebook.prepared().is_err());
            assert_eq!(history.read(Stream::Revision).unwrap(), [(2, invalid)]);
        }
    }
}
