//! Workspace-bound history for the CLI development slice.
//!
//! One record is one immutable work item or investigation, in acceptance order.
//! A confirmed proposal adds a work record with the investigation's identity;
//! the source record remains intact.

use super::store::Store;
use aide_core::journeys::promotion::{
    Finding, FindingId, Investigation, InvestigationId, Obligation, PromotionPreview,
    ScopeSnapshot, WorkId,
};
use aide_desktop::history::{History, Stream};
use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};
use std::{cell::RefCell, rc::Rc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryKind {
    Work,
    Investigation,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Assignment {
    pub source: u64,
    pub baseline: String,
    pub report: String,
    pub base: String,
    pub head: String,
    pub manifest: String,
    pub packet: String,
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub assignment: Option<Assignment>,
    pub id: u64,
    pub kind: EntryKind,
    pub text: String,
    pub obligation: Option<String>,
    pub origin: Option<u64>,
}

pub struct EntryStore {
    store: Rc<Journal>,
    workspace: PathBuf,
    entries: Vec<Entry>,
}

impl EntryStore {
    pub fn open(dir: &Path, workspace: &Path) -> io::Result<Self> {
        let workspace = workspace.canonicalize()?;
        if !workspace.metadata()?.is_dir() {
            return Err(invalid_input("ENTRY_WORKSPACE_DIRECTORY"));
        }
        let (store, entries) = Store::open_entries(dir, &workspace, replay)?;
        Ok(Self {
            store: Rc::new(Journal(RefCell::new(store))),
            workspace,
            entries,
        })
    }

    pub fn workspace(&self) -> &Path {
        &self.workspace
    }

    pub fn history(&self) -> Rc<dyn History> {
        self.store.clone()
    }

    pub fn save(
        &mut self,
        id: u64,
        kind: EntryKind,
        text: &str,
        obligation: Option<&str>,
    ) -> io::Result<Entry> {
        self.commit(Entry {
            assignment: None,
            id,
            kind,
            text: text.to_owned(),
            obligation: obligation.map(str::to_owned),
            origin: None,
        })
    }

    pub fn all(&self) -> &[Entry] {
        &self.entries
    }

    pub fn get(&self, id: u64) -> Option<&Entry> {
        self.all().iter().find(|entry| entry.id == id)
    }

    pub fn promote(
        &mut self,
        source: u64,
        id: u64,
        goal: &str,
        obligation: &str,
    ) -> io::Result<Entry> {
        let entry = self
            .get(source)
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "ENTRY_SOURCE_NOT_FOUND"))?;
        if entry.kind != EntryKind::Investigation {
            return Err(invalid_input("ENTRY_SOURCE_KIND"));
        }
        // The CLI provides workspace identity alone. The domain adapter uses it
        // for this local proposal and never projects or persists snapshot details.
        let investigation = Investigation::new(
            InvestigationId::new(source),
            ScopeSnapshot::new("", self.workspace.to_string_lossy().into_owned(), "", false),
            "",
            "",
            Finding::new(FindingId::new(source), entry.text.clone()),
        );
        let proposal = PromotionPreview::from_investigation(
            &investigation,
            goal.to_owned(),
            vec![Obligation::new(obligation.to_owned(), true)],
        )
        .confirm(WorkId::new(id))
        .map_err(|_| invalid_input("ENTRY_SOURCE_ID_REUSED"))?;

        self.commit(Entry {
            assignment: None,
            id: proposal.id().value(),
            kind: EntryKind::Work,
            text: proposal.goal().to_owned(),
            obligation: Some(obligation.to_owned()),
            origin: Some(proposal.origin().investigation_id().value()),
        })
    }

    pub fn assign(&mut self, id: u64, link: Assignment) -> io::Result<Entry> {
        if self.get(link.source).is_none() || id == link.source {
            return Err(invalid_input("ASSIGNMENT_SOURCE"));
        }
        self.commit(Entry {
            id,
            kind: EntryKind::Work,
            text: format!(
                "Review {} at {}..{} from entry {}",
                link.report, link.base, link.head, link.source
            ),
            obligation: Some(
                "Record a reasoned local review disposition at the pinned base and head.".into(),
            ),
            origin: None,
            assignment: Some(link),
        })
    }

    fn commit(&mut self, entry: Entry) -> io::Result<Entry> {
        entry.validate()?;
        if let Some(source) = entry.origin
            && self
                .all()
                .iter()
                .any(|old| old.origin == Some(source) && old.id != entry.id)
        {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "ENTRY_SOURCE_PROMOTED",
            ));
        }
        // Store owns exact idempotency and the reopen requirement following an
        // uncertain I/O result. Publish the typed view only after it acknowledges.
        let is_new = self.get(entry.id).is_none();
        self.store
            .0
            .borrow_mut()
            .append(&entry.id.to_string(), &entry.encode())?;
        if is_new {
            self.entries.push(entry.clone());
        }
        Ok(entry)
    }
}

impl Entry {
    fn validate(&self) -> io::Result<()> {
        if self.id == 0 {
            return Err(invalid_input("ENTRY_ID"));
        }
        if self.text.trim().is_empty() {
            return Err(invalid_input("ENTRY_TEXT"));
        }
        match self.kind {
            EntryKind::Work
                if self
                    .obligation
                    .as_deref()
                    .is_none_or(|text| text.trim().is_empty()) =>
            {
                Err(invalid_input("ENTRY_OBLIGATION_REQUIRED"))
            }
            EntryKind::Investigation if self.obligation.is_some() || self.origin.is_some() => {
                Err(invalid_input("ENTRY_INVESTIGATION_FIELDS"))
            }
            _ => Ok(()),
        }
    }

    // The entries marker versions the payload: kind, origin (0 if absent),
    // obligation byte length, then exact obligation and text UTF-8 bytes.
    fn encode(&self) -> String {
        let kind = match self.kind {
            EntryKind::Work => "work",
            EntryKind::Investigation => "investigation",
        };
        if let Some(link) = &self.assignment {
            return format!(
                "review-v1\n{}\n{}\n{}",
                serde_json::to_string(link).expect("serializable assignment"),
                self.obligation.as_deref().unwrap_or_default(),
                self.text
            );
        }
        let origin = self.origin.unwrap_or(0);
        let obligation = self.obligation.as_deref().unwrap_or_default();
        format!(
            "{kind}\n{origin}\n{}\n{obligation}{}",
            obligation.len(),
            self.text
        )
    }

    fn decode(id: &str, payload: &str) -> Option<Self> {
        let mut parts = payload.splitn(4, '\n');
        let tag = parts.next()?;
        if tag == "review-v1" {
            let link: Assignment = serde_json::from_str(parts.next()?).ok()?;
            let e = Self {
                id: decimal(id)?,
                assignment: Some(link),
                kind: EntryKind::Work,
                origin: None,
                obligation: Some(parts.next()?.to_owned()),
                text: parts.next()?.to_owned(),
            };
            e.validate().ok()?;
            return Some(e);
        }
        let kind = match tag {
            "work" => EntryKind::Work,
            "investigation" => EntryKind::Investigation,
            _ => return None,
        };
        let origin = decimal(parts.next()?)?;
        let len = usize::try_from(decimal(parts.next()?)?).ok()?;
        let (obligation, text) = parts.next()?.split_at_checked(len)?;
        let entry = Self {
            assignment: None,
            id: decimal(id)?,
            kind,
            text: text.to_owned(),
            obligation: (!obligation.is_empty()).then(|| obligation.to_owned()),
            origin: (origin != 0).then_some(origin),
        };
        entry.validate().ok()?;
        Some(entry)
    }
}

fn decimal(text: &str) -> Option<u64> {
    let value: u64 = text.parse().ok()?;
    (text == value.to_string()).then_some(value)
}

const MAX_EVENT_BYTES: usize = 1024 * 1024;
const MAX_HISTORY_BYTES: usize = 32 * MAX_EVENT_BYTES;

fn prefix(stream: Stream) -> &'static str {
    match stream {
        Stream::Revision => "event-v1:revision:",
        Stream::Disposition => "event-v1:disposition:",
        Stream::Attempt => "event-v1:attempt:",
        Stream::Context => "event-v1:context:",
        Stream::Inquiry => "event-v1:inquiry:",
    }
}

fn event_value(payload: &str) -> io::Result<serde_json::Value> {
    if payload.len() > MAX_EVENT_BYTES {
        return Err(invalid_input("HISTORY_EVENT_LIMIT"));
    }
    let value: serde_json::Value = serde_json::from_str(payload)?;
    if !value.is_object() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "HISTORY_EVENT_TYPE",
        ));
    }
    Ok(value)
}

struct Journal(RefCell<Store>);

impl History for Journal {
    fn append(&self, stream: Stream, event: &serde_json::Value) -> io::Result<u64> {
        let payload = serde_json::to_string(event)?;
        event_value(&payload)?;
        let mut store = self
            .0
            .try_borrow_mut()
            .map_err(|_| io::Error::other("HISTORY_BUSY"))?;
        let size = store
            .records()
            .iter()
            .filter(|(key, _)| key.starts_with("event-v1:"))
            .fold(payload.len(), |sum, (_, body)| {
                sum.saturating_add(body.len())
            });
        if size > MAX_HISTORY_BYTES {
            return Err(invalid_input("HISTORY_LIMIT"));
        }
        let seq = store.records().len() as u64 + 1;
        store.append(&format!("{}{seq}", prefix(stream)), &payload)?;
        Ok(seq)
    }

    fn read(&self, stream: Stream) -> io::Result<Vec<(u64, serde_json::Value)>> {
        let store = self
            .0
            .try_borrow()
            .map_err(|_| io::Error::other("HISTORY_BUSY"))?;
        store
            .records()
            .iter()
            .enumerate()
            .filter(|(_, (id, _))| id.starts_with(prefix(stream)))
            .map(|(index, (_, payload))| Ok((index as u64 + 1, event_value(payload)?)))
            .collect()
    }
}

fn replay(records: &[(String, String)]) -> io::Result<Vec<Entry>> {
    let mut entries = Vec::with_capacity(records.len());
    let mut investigations = HashSet::new();
    let mut promoted = HashSet::new();
    let mut history_bytes = 0usize;
    for (i, (id, payload)) in records.iter().enumerate() {
        if id.starts_with("event-v1:") {
            let valid = [
                Stream::Revision,
                Stream::Disposition,
                Stream::Attempt,
                Stream::Context,
                Stream::Inquiry,
            ]
            .into_iter()
            .any(|kind| id.strip_prefix(prefix(kind)).and_then(decimal) == Some(i as u64 + 1));
            history_bytes = history_bytes.saturating_add(payload.len());
            if !valid || history_bytes > MAX_HISTORY_BYTES {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "HISTORY_RECORD"));
            }
            event_value(payload)?;
            continue;
        }
        let entry = Entry::decode(id, payload)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "ENTRY_RECORD"))?;
        if let Some(link) = &entry.assignment
            && !entries.iter().any(|e: &Entry| e.id == link.source)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "ASSIGNMENT_SOURCE",
            ));
        }
        if let Some(source) = entry.origin
            && (!investigations.contains(&source) || !promoted.insert(source))
        {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "ENTRY_ORIGIN"));
        }
        if entry.kind == EntryKind::Investigation {
            investigations.insert(entry.id);
        }
        entries.push(entry);
    }
    Ok(entries)
}

fn invalid_input(code: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, code)
}

#[cfg(test)]
mod tests {
    use super::{EntryKind::*, *};
    use crate::store::tests::{Temp, await_ready, spawn_child};
    use std::fs;

    #[test]
    fn domain_events_share_the_writer_and_immutable_global_order() {
        use aide_desktop::history::Stream;
        let temp = Temp::new();
        let dir = temp.data();
        let mut store = EntryStore::open(&dir, temp.path()).unwrap();
        store.save(3, Investigation, "why?", None).unwrap();
        let log = store.history();
        let event = serde_json::json!({"revision": 1, "body": "é\n第二"});
        assert_eq!(log.append(Stream::Revision, &event).unwrap(), 2);
        store.save(4, Work, "restore", Some("test")).unwrap();
        assert_eq!(
            log.append(Stream::Attempt, &serde_json::json!({"state":"unknown"}))
                .unwrap(),
            4
        );
        assert!(
            log.append(Stream::Attempt, &serde_json::Value::Null)
                .is_err()
        );
        drop(store);
        assert!(EntryStore::open(&dir, temp.path()).is_err());
        drop(log);
        let reopened = EntryStore::open(&dir, temp.path()).unwrap();
        assert_eq!(reopened.all().len(), 2);
        assert_eq!(
            reopened.history().read(Stream::Revision).unwrap(),
            vec![(2, event)]
        );
        assert_eq!(reopened.history().read(Stream::Attempt).unwrap().len(), 1);
        assert!(
            reopened
                .history()
                .read(Stream::Disposition)
                .unwrap()
                .is_empty()
        );
    }

    fn open_error(dir: &Path, workspace: &Path) -> io::Error {
        EntryStore::open(dir, workspace)
            .err()
            .expect("open should refuse")
    }

    #[test]
    fn ordered_reopen_and_exact_payload_retries() {
        let temp = Temp::new();
        let dir = temp.data();
        let workspace = temp.path();
        let mut store = EntryStore::open(&dir, workspace).unwrap();
        assert!(store.all().is_empty());
        let text: String = (0..=0x10ffff)
            .step_by(997)
            .filter_map(char::from_u32)
            .collect();
        let goal = format!("  \r\n|| {text}  ");
        let obligation = format!("\0🦀|é\t\n{text}");
        let max = u64::MAX;
        store.save(max, Work, &goal, Some(&obligation)).unwrap();
        store.save(2, Investigation, "Check order.", None).unwrap();
        for _ in 0..2 {
            let retry = store.save(max, Work, &goal, Some(&obligation)).unwrap();
            assert_eq!(retry.id, max);
            assert_eq!(retry.origin, None);
            assert_eq!(
                store.all().iter().map(|entry| entry.id).collect::<Vec<_>>(),
                [max, 2]
            );
            assert_eq!(store.get(max).unwrap().text, goal);
            assert_eq!(
                store.get(max).unwrap().obligation.as_deref(),
                Some(obligation.as_str())
            );
            assert_eq!(store.get(2).unwrap().kind, Investigation);
            assert!(store.get(3).is_none());
            for (kind, text, obligation) in [
                (Work, "Different goal.", Some(obligation.as_str())),
                (Work, goal.as_str(), Some("Different obligation.")),
                (Investigation, goal.as_str(), None),
            ] {
                assert_eq!(
                    store.save(max, kind, text, obligation).unwrap_err().kind(),
                    io::ErrorKind::AlreadyExists
                );
            }
            drop(store);
            store = EntryStore::open(&dir, workspace).unwrap();
        }
        assert_eq!(store.all().len(), 2);
    }

    #[test]
    fn invalid_entries_leave_no_history() {
        let temp = Temp::new();
        let mut store = EntryStore::open(&temp.data(), temp.path()).unwrap();
        for (id, kind, text, obligation) in [
            (0, Work, "Goal", Some("Proof")),
            (1, Work, "", Some("Proof")),
            (1, Work, "Goal", None),
            (1, Work, "Goal", Some(" \t")),
            (1, Investigation, " \n", None),
            (1, Investigation, "Finding", Some("Proof")),
        ] {
            assert_eq!(
                store.save(id, kind, text, obligation).unwrap_err().kind(),
                io::ErrorKind::InvalidInput
            );
        }
        drop(store);
        assert!(
            EntryStore::open(&temp.data(), temp.path())
                .unwrap()
                .all()
                .is_empty()
        );
    }

    #[test]
    fn confirmed_promotion_is_linked_once_and_retries_after_reopen() {
        let temp = Temp::new();
        let dir = temp.data();
        let workspace = temp.path();
        let mut store = EntryStore::open(&dir, workspace).unwrap();
        store
            .save(5, Investigation, "Keep this finding.", None)
            .unwrap();
        store.save(3, Work, "Direct work", Some("Proof")).unwrap();
        for (source, id, goal, obligation) in [
            (5, 0, "Goal", "Proof"),
            (5, 5, "Goal", "Proof"),
            (5, 7, "", "Proof"),
            (5, 7, "Goal", " "),
            (3, 7, "Goal", "Proof"),
        ] {
            assert_eq!(
                store
                    .promote(source, id, goal, obligation)
                    .unwrap_err()
                    .kind(),
                io::ErrorKind::InvalidInput
            );
        }
        assert_eq!(
            store.promote(9, 7, "Goal", "Proof").unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        assert_eq!(
            store
                .promote(5, 3, "Direct work", "Proof")
                .unwrap_err()
                .kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(store.all().len(), 2);
        store.promote(5, 7, "Goal", "Proof").unwrap();
        drop(store);

        let mut store = EntryStore::open(&dir, workspace).unwrap();
        let replayed = store.get(7).unwrap();
        assert_eq!((replayed.kind, replayed.origin), (Work, Some(5)));
        let promoted = store.promote(5, 7, "Goal", "Proof").unwrap();
        assert_eq!(promoted.id, 7);
        assert_eq!(promoted.kind, Work);
        assert_eq!(promoted.text, "Goal");
        assert_eq!(promoted.obligation.as_deref(), Some("Proof"));
        assert_eq!(promoted.origin, Some(5));
        for (id, goal, obligation) in [
            (8, "Goal", "Proof"),
            (7, "Different", "Proof"),
            (7, "Goal", "Different"),
        ] {
            assert_eq!(
                store.promote(5, id, goal, obligation).unwrap_err().kind(),
                io::ErrorKind::AlreadyExists
            );
        }
        assert_eq!(
            store
                .save(7, Work, "Goal", Some("Proof"))
                .unwrap_err()
                .kind(),
            io::ErrorKind::AlreadyExists
        );
        let original = store.get(5).unwrap();
        assert_eq!(original.kind, Investigation);
        assert_eq!(original.text, "Keep this finding.");
        assert_eq!(original.obligation, None);
        assert_eq!(original.origin, None);
        assert_eq!(
            store.all().iter().map(|entry| entry.id).collect::<Vec<_>>(),
            [5, 3, 7]
        );
    }

    #[test]
    fn workspace_binding_uses_canonical_directory_and_refuses_missing_workspace() {
        let temp = Temp::new();
        let workspace = temp.path().join("workspace");
        let alias = workspace.join("child").join("..");
        fs::create_dir_all(workspace.join("child")).unwrap();
        let dir = temp.data();
        assert_eq!(
            open_error(&dir, &temp.path().join("missing")).kind(),
            io::ErrorKind::NotFound
        );
        assert!(!dir.exists());
        let non_directory = temp.path().join("file");
        fs::write(&non_directory, b"synthetic").unwrap();
        assert_eq!(
            open_error(&dir, &non_directory).kind(),
            io::ErrorKind::InvalidInput
        );
        assert!(!dir.exists());
        drop(EntryStore::open(&dir, &alias).unwrap());
        assert_eq!(
            open_error(&dir, temp.path()).kind(),
            io::ErrorKind::InvalidData
        );
        assert!(EntryStore::open(&dir, &workspace).unwrap().all().is_empty());
    }

    #[test]
    fn notes_and_entries_refuse_each_other_without_changing_files() {
        let temp = Temp::new();
        let notes = temp.path().join("notes");
        let mut note_store = Store::open(&notes).unwrap();
        note_store.append("note", "synthetic note").unwrap();
        drop(note_store);
        let marker = notes.join("store.lock");
        assert_eq!(fs::read(&marker).unwrap(), b"AIDE-LOCAL-STORE-1\n");
        let pending = notes.join("pending");
        fs::write(&pending, b"synthetic staged notes").unwrap();
        assert_eq!(
            open_error(&notes, temp.path()).kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(fs::read(&marker).unwrap(), b"AIDE-LOCAL-STORE-1\n");
        assert_eq!(fs::read(&pending).unwrap(), b"synthetic staged notes");
        assert_eq!(
            Store::open(&notes).unwrap().records(),
            &[("note".into(), "synthetic note".into())]
        );

        let dir = temp.data();
        drop(EntryStore::open(&dir, temp.path()).unwrap());
        let marker = dir.join("store.lock");
        let typed = fs::read(&marker).unwrap();
        assert_ne!(typed, b"AIDE-LOCAL-STORE-1\n");
        let pending = dir.join("pending");
        fs::write(&pending, b"synthetic staged entries").unwrap();
        assert_eq!(
            Store::open(&dir).err().unwrap().kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(fs::read(marker).unwrap(), typed);
        assert_eq!(fs::read(pending).unwrap(), b"synthetic staged entries");
    }

    #[test]
    fn committed_payload_and_binding_corruption_refuse_before_cleanup() {
        let temp = Temp::new();
        let dir = temp.data();
        let workspace = temp.path().canonicalize().unwrap();
        let mut entries = EntryStore::open(&dir, &workspace).unwrap();
        entries.save(1, Investigation, "Finding", None).unwrap();
        drop(entries);

        let (store, ()) = Store::open_entries(&dir, &workspace, |_| Ok(())).unwrap();
        assert_eq!(
            store.records(),
            &[("1".into(), "investigation\n0\n0\nFinding".into())]
        );
        drop(store);
        let marker = dir.join("store.lock");
        let valid_marker = fs::read(&marker).unwrap();
        let first = dir.join("00000000000000000000.rec");
        let valid_record = fs::read(&first).unwrap();
        let pending = dir.join("pending");
        fs::write(&pending, b"synthetic staging").unwrap();

        for offset in 0..valid_marker.len() {
            let mut damaged = valid_marker.clone();
            damaged[offset] ^= 1;
            fs::write(&marker, damaged).unwrap();
            assert_eq!(
                open_error(&dir, &workspace).kind(),
                io::ErrorKind::InvalidData
            );
            assert_eq!(fs::read(&pending).unwrap(), b"synthetic staging");
        }
        fs::write(&marker, valid_marker).unwrap();

        let mut damaged = valid_record.clone();
        damaged[32] ^= 1;
        fs::write(&first, &damaged).unwrap();
        assert_eq!(open_error(&dir, &workspace).to_string(), "STORE_CHECKSUM");
        let other = workspace.join("other");
        fs::create_dir(&other).unwrap();
        assert_eq!(open_error(&dir, &other).to_string(), "STORE_WORKSPACE");
        assert_eq!(fs::read(&first).unwrap(), damaged);
        assert_eq!(fs::read(&pending).unwrap(), b"synthetic staging");
        fs::write(first, valid_record).unwrap();
        assert_eq!(EntryStore::open(&dir, &workspace).unwrap().all().len(), 1);
        assert!(!pending.exists());
    }

    #[test]
    fn committed_history_refuses_well_framed_invalid_entries_and_links() {
        for (id, payload, error) in [
            ("01", "investigation\n0\n0\nFinding", "ENTRY_RECORD"),
            ("0", "investigation\n0\n0\nFinding", "ENTRY_RECORD"),
            ("2", "unknown\n0\n0\nFinding", "ENTRY_RECORD"),
            ("2", "investigation\n0\n1\nxFinding", "ENTRY_RECORD"),
            ("2", "investigation\n1\n0\nFinding", "ENTRY_RECORD"),
            ("2", "work\n0\n0\nGoal", "ENTRY_RECORD"),
            ("2", "work\n0\n1\néGoal", "ENTRY_RECORD"),
            ("2", "work\n0\n9999\nProof", "ENTRY_RECORD"),
            ("2", "work\n7\n5\nProofGoal", "ENTRY_ORIGIN"),
            ("2", "work\n1\n5\nProofGoal", "ENTRY_ORIGIN"),
            ("2", "work\n3\n5\nProofGoal", "ENTRY_ORIGIN"),
        ] {
            let temp = Temp::new();
            let dir = temp.data();
            let workspace = temp.path().canonicalize().unwrap();
            let (mut raw, ()) = Store::open_entries(&dir, &workspace, |_| Ok(())).unwrap();
            raw.append("1", "work\n0\n5\nProofDirect work").unwrap();
            raw.append(id, payload).unwrap();
            raw.append("3", "investigation\n0\n0\nLater finding")
                .unwrap();
            drop(raw);
            let pending = dir.join("pending");
            fs::write(&pending, b"synthetic staging").unwrap();
            let refusal = open_error(&dir, &workspace);
            assert_eq!(refusal.kind(), io::ErrorKind::InvalidData);
            assert_eq!(refusal.to_string(), error, "fixture {payload:?}");
            assert_eq!(fs::read(&pending).unwrap(), b"synthetic staging");
        }

        let temp = Temp::new();
        let dir = temp.data();
        let workspace = temp.path().canonicalize().unwrap();
        let mut entries = EntryStore::open(&dir, &workspace).unwrap();
        entries.save(1, Investigation, "Finding", None).unwrap();
        entries.promote(1, 2, "Goal", "Proof").unwrap();
        drop(entries);
        let (mut raw, ()) = Store::open_entries(&dir, &workspace, |_| Ok(())).unwrap();
        raw.append("3", "work\n1\n5\nProofSecond proposal").unwrap();
        drop(raw);
        assert_eq!(open_error(&dir, &workspace).to_string(), "ENTRY_ORIGIN");
    }

    #[test]
    fn entries_promotion_recovery_respects_commit_boundary_and_workspace() {
        for (point, committed) in [("linked", false), ("published", true)] {
            let temp = Temp::new();
            let dir = temp.data();
            let workspace = temp.path();
            let mut store = EntryStore::open(&dir, workspace).unwrap();
            store.save(1, Investigation, "Finding", None).unwrap();
            drop(store);
            let other = workspace.join("other");
            fs::create_dir(&other).unwrap();
            let mut process = spawn_child(&temp, module_path!(), "entries_crash", point);
            await_ready(&mut process, &temp);
            assert_eq!(
                open_error(&dir, workspace).kind(),
                io::ErrorKind::WouldBlock
            );
            process.0.kill().unwrap();
            assert!(!process.0.wait().unwrap().success());

            let staged = fs::read(dir.join("pending")).unwrap();
            let record = fs::read(dir.join("00000000000000000001.rec")).unwrap();
            assert_eq!(open_error(&dir, &other).kind(), io::ErrorKind::InvalidData);
            assert_eq!(fs::read(dir.join("pending")).unwrap(), staged);
            assert_eq!(
                fs::read(dir.join("00000000000000000001.rec")).unwrap(),
                record
            );

            let mut store = EntryStore::open(&dir, workspace).unwrap();
            assert_eq!(store.get(2).is_some(), committed, "cutpoint {point}");
            assert_eq!(
                dir.join("00000000000000000001.rec").exists(),
                committed,
                "cutpoint {point}"
            );
            assert!(!dir.join("pending").exists());
            assert_eq!(
                store.promote(1, 2, "Goal", "Proof").unwrap().origin,
                Some(1)
            );
            drop(store);
            let reopened = EntryStore::open(&dir, workspace).unwrap();
            assert_eq!(reopened.all().len(), 2);
            assert_eq!(reopened.get(1).unwrap().text, "Finding");
            assert_eq!(reopened.get(2).unwrap().origin, Some(1));
        }
    }

    #[test]
    #[ignore = "independent-process helper, invoked explicitly by parent test"]
    fn process_child() {
        let root = PathBuf::from(std::env::var_os("AIDE_STORE_CHILD_ROOT").unwrap());
        let mut store = EntryStore::open(&root.join("data"), &root).unwrap();
        store.promote(1, 2, "Goal", "Proof").unwrap();
    }
}
