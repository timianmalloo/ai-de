use super::{FRAME_LIMIT, LIMIT, STALE};
use crate::{Result, paths::Root, pipe::Sid, store};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fs::OpenOptions;
use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ, FILE_SHARE_WRITE,
};

pub(super) const COLLISION: &str = "AIDE-STORE-JOURNEY-ID-COLLISION";
pub(super) const REFERENCE: &str = "AIDE-STORE-REFERENCE-VIOLATION";
pub(super) const CONFLICT: &str = "LEGACY_COMMAND_CONFLICT";
pub(super) const WRITE_FAILED: &str = "LEGACY_WRITE_FAILED";
const OWNER_REQUIRED: &str = "RECOVERY_OWNER_REQUIRED";
const OPEN_KIND: &str = "aide.daemon.legacy.notebook.open/3";
const SAVE_KIND: &str = "aide.daemon.legacy.notebook.revision.save/3";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct OpenNotebook {
    notebook_id: String,
    journey_title: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct SaveRevision {
    notebook_id: String,
    body: String,
    parent_revision_no: Option<i32>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Head {
    revision_no: i32,
    body_sha: Option<String>,
    saved_at: String,
}

#[derive(Deserialize, Serialize)]
struct Receipt {
    fingerprint: String,
    revision: i32,
}

#[derive(Deserialize, Serialize)]
struct OpenReceipt {
    fingerprint: String,
    // The immutable dimension version is the outcome pointer, including an ownerless notebook.
    notebook_version: i64,
}

struct OpenedNotebook {
    version: i64,
    journey_id: Option<String>,
}

impl OpenedNotebook {
    fn response(self, notebook: &str) -> Value {
        json!({"notebookId": notebook, "journeyId": self.journey_id})
    }
}

pub(super) enum Mutation {
    Open(OpenNotebook),
    Save(SaveRevision),
}

impl Mutation {
    fn validate(&self) -> Result<()> {
        let notebook = match self {
            Self::Open(input) => &input.notebook_id,
            Self::Save(input) => {
                if input.parent_revision_no.is_some_and(|n| n <= 0) {
                    return Err(REFERENCE);
                }
                &input.notebook_id
            }
        };
        super::validate_id(notebook)
    }
}

// This capability exists only after opening an owned recovery root in Candidate.
// The internal copy fence comes from the recovery store and never goes on the wire.
pub(super) struct Candidate {
    token: String,
    principal: String,
}

impl Candidate {
    pub(super) fn open(root: &Root, workspace: &str, owner: &Sid) -> Result<Self> {
        let directory = OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
            .open(root.path())
            .map_err(|_| OWNER_REQUIRED)?;
        if !owner.owns(directory.as_raw_handle()) {
            return Err(OWNER_REQUIRED);
        }
        Self::check_file_owner(root, owner)?;
        let token = store::with_read(root, workspace, |_, state| {
            // Status already exposes the recovery fence to the offline CLI.
            let status = serde_json::to_value(state).map_err(|_| WRITE_FAILED)?;
            let token = status["token"].as_str().ok_or(WRITE_FAILED)?;
            state.check_fence(token, store::Phase::Candidate)?;
            Ok(token.to_owned())
        })?;
        Ok(Self {
            token,
            principal: owner.principal(),
        })
    }

    fn check_file_owner(root: &Root, owner: &Sid) -> Result<()> {
        let file = root.managed()?;
        if !owner.owns(file.as_raw_handle()) {
            return Err(OWNER_REQUIRED);
        }
        Ok(())
    }

    pub(super) fn execute(
        &self,
        root: &Root,
        workspace: &str,
        epoch: i64,
        owner: &Sid,
        command_id: &str,
        operation: Mutation,
    ) -> Result<Value> {
        operation.validate()?;
        Self::check_file_owner(root, owner).map_err(|_| WRITE_FAILED)?;
        // The recovery lock excludes another cooperating writer between this
        // snapshot and edit. Completed commands never depend on writable staging.
        let existing = store::with_read(root, workspace, |db, state| {
            state.check_fence(&self.token, store::Phase::Candidate)?;
            if state.epoch != epoch {
                return Err(STALE);
            }
            match &operation {
                Mutation::Open(input) => {
                    read_receipt(db, workspace, &self.principal, OPEN_KIND, command_id)?
                        .map(|prior| input.replay(db, epoch, &prior))
                        .transpose()
                }
                Mutation::Save(input) => {
                    replay(db, workspace, &self.principal, command_id, epoch, input)
                }
            }
        })
        .map_err(write_code)?;
        if let Some(existing) = existing {
            return Ok(existing);
        }
        store::edit(
            root,
            workspace,
            &self.token,
            store::Phase::Candidate,
            |db, state| {
                if state.epoch != epoch {
                    return Err(STALE);
                }
                match operation {
                    Mutation::Open(input) => {
                        let (notebook, sequence) = open(db, state.ingress_sequence, &input)?;
                        let outcome = serde_json::to_string(&OpenReceipt {
                            fingerprint: input.fingerprint(epoch)?,
                            notebook_version: notebook.version,
                        })
                        .map_err(|_| WRITE_FAILED)?;
                        let result = notebook.response(&input.notebook_id);
                        let response =
                            serde_json::to_vec(&super::Response::success(result.clone()))
                                .map_err(|_| WRITE_FAILED)?;
                        if response.len() > FRAME_LIMIT {
                            return Err(LIMIT);
                        }
                        insert_receipt(
                            db,
                            workspace,
                            &self.principal,
                            OPEN_KIND,
                            command_id,
                            &outcome,
                            sequence,
                        )?;
                        Ok((result, true))
                    }
                    Mutation::Save(input) => {
                        save(db, state, workspace, &self.principal, command_id, input)
                    }
                }
            },
        )
        .map_err(write_code)
    }
}

fn write_code(code: &'static str) -> &'static str {
    match code {
        COLLISION | REFERENCE | CONFLICT | LIMIT | STALE => code,
        "STALE_TOKEN" | "INVALID_PHASE" => STALE,
        _ => WRITE_FAILED,
    }
}

fn lookup_notebook(
    db: &Connection,
    notebook: &str,
    version: Option<i64>,
) -> Result<Option<OpenedNotebook>> {
    db.query_row(
        "SELECT version_no, owner_journey_id FROM notebook_dim
         WHERE notebook_id=?1 AND (?2 IS NULL OR version_no=?2)
         ORDER BY version_no DESC LIMIT 1",
        params![notebook, version],
        |row| {
            Ok(OpenedNotebook {
                version: row.get(0)?,
                journey_id: row.get(1)?,
            })
        },
    )
    .optional()
    .map_err(|_| WRITE_FAILED)
}

fn open(db: &Connection, base: i64, input: &OpenNotebook) -> Result<(OpenedNotebook, i64)> {
    let notebook = &input.notebook_id;
    if let Some(existing) = lookup_notebook(db, notebook, None)? {
        return Ok((existing, base));
    }
    let journey = format!("journey-{notebook}");
    let exists: bool = db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM journey_dim WHERE journey_id=?1)",
            [&journey],
            |row| row.get(0),
        )
        .map_err(|_| WRITE_FAILED)?;
    if journey == "journey-terminal-drafts" || exists {
        return Err(COLLISION);
    }
    let sequence = store::advance_ingress(db, base)?;
    db.execute(
        "INSERT INTO journey_dim (journey_id, version_no, purpose, title, recorded_at, ingress_seq)
         VALUES (?1, 1, 'work', ?2, strftime('%Y-%m-%dT%H:%M:%f0000+00:00','now'), ?3)",
        params![journey, input.journey_title, sequence],
    )
    .map_err(|_| WRITE_FAILED)?;
    let sequence = store::advance_ingress(db, sequence)?;
    db.execute(
        "INSERT INTO notebook_dim (notebook_id, version_no, owner_journey_id, legacy, recorded_at, ingress_seq)
         VALUES (?1, 1, ?2, 0, strftime('%Y-%m-%dT%H:%M:%f0000+00:00','now'), ?3)",
        params![notebook, journey, sequence],
    ).map_err(|_| WRITE_FAILED)?;
    Ok((
        OpenedNotebook {
            version: 1,
            journey_id: Some(journey),
        },
        sequence,
    ))
}

fn save(
    db: &Connection,
    state: &store::Status,
    workspace: &str,
    principal: &str,
    command_id: &str,
    input: SaveRevision,
) -> Result<(Value, bool)> {
    let body_sha = format!("{:x}", Sha256::digest(&input.body));
    let fingerprint = input.fingerprint(state.epoch, &body_sha)?;
    let notebook = input.notebook_id;
    let parent = input.parent_revision_no;

    store::require_notebook(db, &notebook).map_err(|code| match code {
        "UNKNOWN_NOTEBOOK" => REFERENCE,
        _ => WRITE_FAILED,
    })?;
    let current = head(db, &notebook, None)?;
    let current_no = current.as_ref().map(|(head, _)| head.revision_no);

    // The old client may retry with a new envelope ID. The same body at the
    // current head can be saved again against that head or its original parent.
    let mut sequence = state.ingress_sequence;
    let revision = if let Some((head, saved_parent)) = current
        && head.body_sha.as_deref() == Some(&body_sha)
        && (parent == current_no || parent == saved_parent)
    {
        head
    } else {
        if parent != current_no {
            return Err(REFERENCE);
        }
        let next = current_no.unwrap_or(0).checked_add(1).ok_or(WRITE_FAILED)?;
        sequence = store::advance_ingress(db, sequence)?;
        store::insert_revision(
            db,
            &notebook,
            i64::from(next),
            parent.map(i64::from),
            sequence,
            &input.body,
        )?;

        // Refuse a save that would leave the revision too large to read over this wire.
        let latest = super::reads::latest(db, &notebook)?;
        let response =
            serde_json::to_vec(&super::Response::success(latest)).map_err(|_| WRITE_FAILED)?;
        if response.len() > FRAME_LIMIT {
            return Err(LIMIT);
        }
        head(db, &notebook, Some(next))?.ok_or(WRITE_FAILED)?.0
    };

    let outcome = serde_json::to_string(&Receipt {
        fingerprint,
        revision: revision.revision_no,
    })
    .map_err(|_| WRITE_FAILED)?;
    insert_receipt(
        db, workspace, principal, SAVE_KIND, command_id, &outcome, sequence,
    )?;
    Ok((save_result(revision)?, true))
}

impl SaveRevision {
    fn fingerprint(&self, epoch: i64, body_sha: &str) -> Result<String> {
        let encoded =
            serde_json::to_vec(&(epoch, &self.notebook_id, self.parent_revision_no, body_sha))
                .map_err(|_| WRITE_FAILED)?;
        Ok(format!("{:x}", Sha256::digest(encoded)))
    }
}

fn replay(
    db: &Connection,
    workspace: &str,
    principal: &str,
    command_id: &str,
    epoch: i64,
    input: &SaveRevision,
) -> Result<Option<Value>> {
    let Some(encoded) = read_receipt(db, workspace, principal, SAVE_KIND, command_id)? else {
        return Ok(None);
    };
    let previous: Receipt = serde_json::from_str(&encoded).map_err(|_| WRITE_FAILED)?;
    let body_sha = format!("{:x}", Sha256::digest(&input.body));
    if previous.fingerprint != input.fingerprint(epoch, &body_sha)? {
        return Err(CONFLICT);
    }
    let (revision, _) =
        head(db, &input.notebook_id, Some(previous.revision))?.ok_or(WRITE_FAILED)?;
    if revision.body_sha.as_deref() != Some(&body_sha) {
        return Err(WRITE_FAILED);
    }
    save_result(revision).map(Some)
}

fn head(
    db: &Connection,
    notebook: &str,
    revision: Option<i32>,
) -> Result<Option<(Head, Option<i32>)>> {
    db.query_row(
        "SELECT revision_no, body_sha, saved_at, parent_revision_no FROM prompt_revision_fact
         WHERE draft_id=?1 AND (?2 IS NULL OR revision_no=?2) ORDER BY revision_no DESC LIMIT 1",
        params![notebook, revision],
        |row| {
            Ok((
                Head {
                    revision_no: row.get(0)?,
                    body_sha: row.get(1)?,
                    saved_at: row.get(2)?,
                },
                row.get(3)?,
            ))
        },
    )
    .optional()
    .map_err(|_| WRITE_FAILED)
}

fn save_result(head: Head) -> Result<Value> {
    if head.body_sha.is_none() {
        return Err(WRITE_FAILED);
    }
    serde_json::to_value(head).map_err(|_| WRITE_FAILED)
}

impl OpenNotebook {
    fn fingerprint(&self, epoch: i64) -> Result<String> {
        let bytes = serde_json::to_vec(&(epoch, &self.notebook_id, &self.journey_title))
            .map_err(|_| WRITE_FAILED)?;
        Ok(format!("{:x}", Sha256::digest(bytes)))
    }

    fn replay(&self, db: &Connection, epoch: i64, encoded: &str) -> Result<Value> {
        let receipt = match serde_json::from_str::<OpenReceipt>(encoded) {
            Ok(receipt) => receipt,
            Err(_)
                if encoded.len() == 64
                    && encoded
                        .bytes()
                        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) =>
            {
                // The previous receipt format stored only the fingerprint for a new notebook.
                // That command always returned the first immutable notebook version.
                OpenReceipt {
                    fingerprint: encoded.to_owned(),
                    notebook_version: 1,
                }
            }
            Err(_) => return Err(WRITE_FAILED),
        };
        if receipt.fingerprint != self.fingerprint(epoch)? {
            return Err(CONFLICT);
        }
        let notebook = lookup_notebook(db, &self.notebook_id, Some(receipt.notebook_version))?
            .ok_or(WRITE_FAILED)?;
        Ok(notebook.response(&self.notebook_id))
    }
}

fn insert_receipt(
    db: &Connection,
    workspace: &str,
    principal: &str,
    kind: &str,
    command_id: &str,
    outcome: &str,
    sequence: i64,
) -> Result<()> {
    let sequence = store::advance_ingress(db, sequence)?;
    db.execute(
        "INSERT INTO command_receipt_fact
         (workspace_id, caller_principal, command_type, command_id, outcome, error_code, recorded_at, ingress_seq)
         VALUES (?1, ?2, ?3, ?4, ?5, NULL, strftime('%Y-%m-%dT%H:%M:%f0000+00:00','now'), ?6)",
        params![workspace, principal, kind, command_id, outcome, sequence],
    ).map_err(|_| WRITE_FAILED)?;
    Ok(())
}

fn read_receipt(
    db: &Connection,
    workspace: &str,
    principal: &str,
    kind: &str,
    command_id: &str,
) -> Result<Option<String>> {
    let saved = db
        .query_row(
            "SELECT CASE WHEN r.ingress_seq > o.base_ingress AND r.error_code IS NULL
                     AND length(CAST(r.outcome AS BLOB)) <= 4096 THEN r.outcome END
         FROM command_receipt_fact r CROSS JOIN recovery_origin o
         WHERE o.id=1 AND r.workspace_id=?1 AND r.caller_principal=?2
           AND r.command_type=?3 AND r.command_id=?4",
            params![workspace, principal, kind, command_id],
            |row| row.get::<_, Option<String>>(0),
        )
        .optional()
        .map_err(|_| WRITE_FAILED)?;
    saved.map(|row| row.ok_or(WRITE_FAILED)).transpose()
}
