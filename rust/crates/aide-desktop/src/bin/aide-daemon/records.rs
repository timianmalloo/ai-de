use crate::{Result, paths::Root, store};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const SAVE_KIND: &str = "aide.daemon.notebook.save/1";

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Save {
    pub token: String,
    pub command_id: String,
    pub notebook: String,
    pub parent: i64,
    pub body: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    command_id: String,
    notebook: String,
    revision: i64,
    revision_sequence: i64,
    receipt_sequence: i64,
}

// The existing receipt outcome column carries this versioned result. The body has
// one durable home, in the revision fact. The receipt links to it by identity/order.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Outcome {
    fingerprint: String,
    notebook: String,
    revision: i64,
    revision_sequence: i64,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Revision {
    notebook: String,
    revision: i64,
    parent: Option<i64>,
    sequence: i64,
    body_sha: Option<String>,
    body: String,
}

impl Outcome {
    fn receipt(self, command_id: String, receipt_sequence: i64) -> Receipt {
        Receipt {
            command_id,
            notebook: self.notebook,
            revision: self.revision,
            revision_sequence: self.revision_sequence,
            receipt_sequence,
        }
    }
}

pub fn save(root: &Root, workspace: &str, principal: &str, save: Save) -> Result<Receipt> {
    validate_command_id(&save.command_id)?;
    store::validate_notebook(&save.notebook)?;
    if save.parent < 0 {
        return Err("INVALID_REVISION");
    }
    if save.body.is_empty() || save.body.len() > store::MAX_BODY {
        return Err("INVALID_BODY");
    }

    let (fingerprint, completed) = store::with_read(root, workspace, |db, state| {
        state.check_fence(&save.token, store::Phase::Candidate)?;
        // Correlation IDs, grants, pipe names and process IDs never participate
        // in durable command identity.
        let payload = serde_json::to_vec(&(state.epoch, &save.notebook, save.parent, &save.body))
            .map_err(|_| "INVALID_BODY")?;
        let completed = lookup(db, workspace, principal, &save.command_id)?;
        Ok((format!("{:x}", Sha256::digest(payload)), completed))
    })?;
    if let Some((receipt, sequence)) = completed {
        if receipt.fingerprint != fingerprint {
            return Err("COMMAND_CONFLICT");
        }
        return Ok(receipt.receipt(save.command_id, sequence));
    }

    // The daemon owns the recovery lock and serves one request at a time.
    // The shared edit path validates the fence again before making any changes.
    store::edit(
        root,
        workspace,
        &save.token,
        store::Phase::Candidate,
        |db, state| {
            store::require_notebook(db, &save.notebook)?;
            let head: Option<i64> = db
                .query_row(
                    "SELECT max(revision_no) FROM prompt_revision_fact WHERE draft_id=?1",
                    [&save.notebook],
                    |row| row.get(0),
                )
                .map_err(|_| "READ_FAILED")?;
            if head != (save.parent != 0).then_some(save.parent) {
                return Err("STALE_PARENT");
            }
            let revision = head
                .unwrap_or(0)
                .checked_add(1)
                .ok_or("REVISION_EXHAUSTED")?;
            let revision_sequence = store::advance_ingress(db, state.ingress_sequence)?;
            store::insert_revision(
                db,
                &save.notebook,
                revision,
                head,
                revision_sequence,
                &save.body,
            )?;
            let sequence = store::advance_ingress(db, revision_sequence)?;
            let outcome = Outcome {
                fingerprint,
                notebook: save.notebook,
                revision,
                revision_sequence,
            };
            let encoded = serde_json::to_string(&outcome).map_err(|_| "RECEIPT_WRITE_FAILED")?;
            db.execute(
                "INSERT INTO command_receipt_fact
                (workspace_id, caller_principal, command_type, command_id, outcome, error_code,
                 recorded_at, ingress_seq)
             VALUES (?1, ?2, ?3, ?4, ?5, NULL, strftime('%Y-%m-%dT%H:%M:%f0000+00:00','now'), ?6)",
                params![
                    workspace,
                    principal,
                    SAVE_KIND,
                    save.command_id,
                    encoded,
                    sequence
                ],
            )
            .map_err(|_| "RECEIPT_WRITE_FAILED")?;
            Ok((outcome.receipt(save.command_id, sequence), true))
        },
    )
}

pub fn get(root: &Root, workspace: &str, principal: &str, command_id: String) -> Result<Receipt> {
    validate_command_id(&command_id)?;
    store::with_read(root, workspace, |db, _| {
        let (receipt, sequence) =
            lookup(db, workspace, principal, &command_id)?.ok_or("COMMAND_NOT_FOUND")?;
        Ok(receipt.receipt(command_id, sequence))
    })
}

fn validate_command_id(id: &str) -> Result<()> {
    if !id.is_empty()
        && id.len() <= 128
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
    {
        Ok(())
    } else {
        Err("INVALID_COMMAND_ID")
    }
}

fn lookup(
    db: &Connection,
    workspace: &str,
    principal: &str,
    id: &str,
) -> Result<Option<(Outcome, i64)>> {
    let saved = db
        .query_row(
            "SELECT command_receipt_fact.ingress_seq, base_ingress, error_code IS NULL,
                    CASE WHEN length(CAST(outcome AS BLOB)) <= 4096 THEN outcome END
             FROM command_receipt_fact CROSS JOIN recovery_origin
             WHERE recovery_origin.id=1 AND command_receipt_fact.workspace_id=?1
               AND caller_principal=?2 AND command_type=?3 AND command_id=?4",
            params![workspace, principal, SAVE_KIND, id],
            |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, bool>(2)?,
                    row.get::<_, Option<String>>(3)?,
                ))
            },
        )
        .optional()
        .map_err(|_| "READ_FAILED")?;
    let Some((sequence, base, success, encoded)) = saved else {
        return Ok(None);
    };
    // The command type is private to this daemon. Imported facts cannot stand in
    // for a completed command against this recovery instance.
    if sequence <= base || !success {
        return Err("INVALID_RECEIPT");
    }
    let outcome: Outcome =
        serde_json::from_str(&encoded.ok_or("INVALID_RECEIPT")?).map_err(|_| "INVALID_RECEIPT")?;
    let linked: bool = db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM prompt_revision_fact
             WHERE draft_id=?1 AND revision_no=?2 AND ingress_seq=?3)",
            params![
                outcome.notebook,
                outcome.revision,
                outcome.revision_sequence
            ],
            |row| row.get(0),
        )
        .map_err(|_| "READ_FAILED")?;
    if !linked
        || outcome.revision_sequence <= base
        || outcome.revision_sequence.checked_add(1) != Some(sequence)
    {
        return Err("INVALID_RECEIPT");
    }
    Ok(Some((outcome, sequence)))
}

pub fn open(
    root: &Root,
    workspace: &str,
    notebook: String,
    revision: Option<i64>,
) -> Result<Revision> {
    store::validate_notebook(&notebook)?;
    if revision.is_some_and(|revision| revision <= 0) {
        return Err("INVALID_REVISION");
    }
    store::with_read(root, workspace, |db, _| {
        store::require_notebook(db, &notebook)?;
        let sql = if revision.is_some() {
            "SELECT revision_no, parent_revision_no, ingress_seq, body_sha, body
             FROM prompt_revision_fact WHERE draft_id=?1 AND revision_no=?2"
        } else {
            "SELECT revision_no, parent_revision_no, ingress_seq, body_sha, body
             FROM prompt_revision_fact WHERE draft_id=?1 ORDER BY revision_no DESC LIMIT 1"
        };
        let mut statement = db.prepare(sql).map_err(|_| "READ_FAILED")?;
        let mut rows = match revision {
            Some(exact) => statement.query(params![notebook, exact]),
            None => statement.query([&notebook]),
        }
        .map_err(|_| "READ_FAILED")?;
        let row = rows
            .next()
            .map_err(|_| "READ_FAILED")?
            .ok_or("REVISION_NOT_FOUND")?;
        let body = row
            .get_ref(4)
            .and_then(|value| Ok(value.as_str()?))
            .map_err(|_| "INVALID_HISTORY")?;
        if body.len() > store::MAX_BODY {
            return Err("BODY_LIMIT");
        }
        let body_sha: Option<String> = row.get(3).map_err(|_| "INVALID_HISTORY")?;
        if body_sha
            .as_ref()
            .is_some_and(|sha| *sha != format!("{:x}", Sha256::digest(body)))
        {
            return Err("INVALID_HISTORY");
        }
        Ok(Revision {
            notebook,
            revision: row.get(0).map_err(|_| "INVALID_HISTORY")?,
            parent: row.get(1).map_err(|_| "INVALID_HISTORY")?,
            sequence: row.get(2).map_err(|_| "INVALID_HISTORY")?,
            body_sha,
            body: body.to_owned(),
        })
    })
}
