use super::{Describe, FRAME_LIMIT, LIMIT, Major};
use crate::Result;
use rusqlite::{Connection, OptionalExtension, Row, ffi, params, types::ValueRef};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

pub(super) const READ_FAILED: &str = "LEGACY_READ_FAILED";
const DESCRIBE_MAX_BYTES: usize = 64 * 1024;
const LATEST: &str = "
    WITH latest AS (
        SELECT scope_id, max(generation) AS generation
        FROM scope_snapshot_committed_fact WHERE complete = 1 GROUP BY scope_id
    )
";
const CURRENT: &str = "
    FROM evidence_assertion_fact a
    JOIN latest l ON l.scope_id = a.scope_id AND l.generation = a.generation
";

// The stores use immutable assertion, revision and outcome facts. Convert
// their existing columns to the pinned IPC DTOs within the recovery snapshot.
pub(super) fn describe(db: &Connection, input: Describe, major: Major) -> Result<Value> {
    let node = input.node_id;
    let limit = input.max_neighbors.clamp(1, 50);
    let (kind, label) = node_attributes(db, &node)?;
    let order = if major == Major::Three {
        "CASE WHEN subject = ?1 AND predicate IN ('has_type','node_class','declared_in','owned_by','review_by')
              THEN 0 WHEN subject = ?1 THEN 1 ELSE 2 END,"
    } else {
        ""
    };
    let columns = "subject, predicate, object, status, origin, artifact_revision,
                   artifact_path_id, source_location, extractor_id, extractor_version, observed_at";
    let outgoing = format!("{CURRENT} WHERE a.subject = ?1");
    let incoming = format!("{CURRENT} WHERE a.object = ?1 AND a.subject <> ?1");
    let mut query = db
        .prepare(&format!(
            "{LATEST} SELECT * FROM (
            SELECT {columns} {outgoing} UNION ALL SELECT {columns} {incoming}
         ) ORDER BY {order} subject, predicate, object LIMIT ?2"
        ))
        .map_err(read_error)?;
    let mut rows = query.query(params![node, limit]).map_err(read_error)?;
    let mut revision = None;
    let mut edges = Vec::new();
    let mut neighbors = Map::new();
    let mut evidence_bytes = 0;
    let mut wire_bytes = 0;
    let mut byte_capped = false;
    while let Some(row) = rows.next().map_err(read_error)? {
        let subject = read_text(row, 0)?;
        let predicate = read_text(row, 1)?;
        let object = read_text(row, 2)?;
        let status = read_text(row, 3)?;
        let origin = read_text(row, 4)?;
        let edge_revision = source_revision(read_text(row, 5)?, major);
        let artifact = read_text(row, 6)?;
        if revision.is_none() {
            revision = Some(edge_revision.to_owned());
        }
        evidence_bytes += subject.len() + predicate.len() + object.len() + artifact.len();
        if evidence_bytes > DESCRIBE_MAX_BYTES {
            byte_capped = true;
            break;
        }
        if !matches!(status, "Verified" | "Inferred" | "Unverified")
            || !matches!(origin, "Static" | "Runtime")
        {
            return Err(READ_FAILED);
        }
        let edge = json!({
            "subject": subject, "predicate": predicate, "object": object,
            "status": status, "origin": origin, "artifactRevision": edge_revision,
            "provenance": {
                "artifactPathId": artifact, "sourceLocation": optional_text(row, 7).map_err(read_error)?,
                "extractorId": read_text(row, 8)?, "extractorVersion": read_text(row, 9)?,
                "observedAt": observed_at(read_text(row, 10)?)?,
            }
        });
        add_size(&mut wire_bytes, &edge)?;
        edges.push(edge);
        for id in [subject, object] {
            if id != node && !neighbors.contains_key(id) {
                let (kind, _) = node_attributes(db, id)?;
                let kind = json!(kind);
                wire_bytes += id.len();
                add_size(&mut wire_bytes, &kind)?;
                neighbors.insert(id.to_owned(), kind);
            }
        }
    }
    let total: i32 = db
        .query_row(
            &format!("{LATEST} SELECT (SELECT count(*) {outgoing}) + (SELECT count(*) {incoming})"),
            [&node],
            |row| row.get(0),
        )
        .map_err(read_error)?;
    let revision = match revision {
        Some(value) => value,
        None => {
            let value = db
                .query_row(
                    "SELECT artifact_revision FROM scope_snapshot_committed_fact
                 WHERE complete = 1 ORDER BY generation DESC, scope_id LIMIT 1",
                    [],
                    |row| Ok(text(row, 0)?.to_owned()),
                )
                .optional()
                .map_err(read_error)?
                .unwrap_or_else(|| "none".into());
            source_revision(&value, major).to_owned()
        }
    };
    let mut result = json!({
        "node": {"nodeId": node, "nodeKind": kind, "displayLabel": label},
        "neighbors": edges,
        "bounds": {
            "maxNodes": 1, "maxEdges": limit, "maxBytes": DESCRIBE_MAX_BYTES,
            "returnedNodes": 1, "omittedNodes": 0,
            "returnedEdges": edges.len(), "omittedEdges": total.saturating_sub(edges.len() as i32),
            "byteCapped": byte_capped, "nextCursor": null,
        },
        "sourceRevision": revision,
        "neighborKinds": neighbors,
    });
    if major == Major::Three {
        let (members, declared) = members(db, &node, &mut wire_bytes)?;
        result["members"] = json!(members);
        result["membersDeclared"] = json!(declared);
        result["knowledgeIds"] = knowledge_ids(db, &node, neighbors.keys().map(String::as_str))?;
    }
    Ok(result)
}

fn source_revision(value: &str, major: Major) -> &str {
    let base = strip_stamp(value, "+x");
    if major == Major::Three {
        strip_stamp(base, "+d:")
    } else {
        base
    }
}

fn strip_stamp<'a>(value: &'a str, marker: &str) -> &'a str {
    value
        .rfind(marker)
        .filter(|start| *start > 0)
        .map_or(value, |start| &value[..start])
}

// WorkspaceStore.Iso writes UTC round-trip timestamps. System.Text.Json's
// DateTimeOffset converter trims trailing fractional zeros on the wire.
fn observed_at(value: &str) -> Result<String> {
    let (second, suffix) = value.split_at_checked(19).ok_or(READ_FAILED)?;
    let (fraction, offset) = suffix
        .split_at_checked(suffix.find(['+', '-', 'Z']).ok_or(READ_FAILED)?)
        .ok_or(READ_FAILED)?;
    let offset = if offset == "Z" { "+00:00" } else { offset };
    let fraction = fraction.trim_end_matches('0').trim_end_matches('.');
    Ok(format!("{second}{fraction}{offset}"))
}

fn node_attributes(db: &Connection, id: &str) -> Result<(String, String)> {
    let result = db.query_row(
        "SELECT node_kind, display_label FROM node_dim WHERE node_id = ?1 AND valid_to_seq IS NULL",
        [id], |row| Ok((optional_text(row, 0)?.map(str::to_owned), optional_text(row, 1)?.map(str::to_owned))),
    ).optional().map_err(read_error)?.unwrap_or_default();
    Ok((
        result.0.unwrap_or_else(|| "unknown".into()),
        result.1.unwrap_or_else(|| id.to_owned()),
    ))
}

fn members(db: &Connection, node: &str, wire_bytes: &mut usize) -> Result<(Vec<Value>, i32)> {
    let mut query = db.prepare(&format!(
        "{LATEST} SELECT predicate, object {CURRENT} WHERE subject = ?1 ORDER BY object LIMIT 80"
    )).map_err(read_error)?;
    let mut rows = query.query([node]).map_err(read_error)?;
    let mut members = Vec::new();
    let mut marker = None;
    while let Some(row) = rows.next().map_err(read_error)? {
        match text(row, 0).map_err(read_error)? {
            "has_member" => {
                let value = json!(text(row, 1).map_err(read_error)?);
                add_size(wire_bytes, &value)?;
                members.push(value);
            }
            "members_truncated" if marker.is_none() => {
                marker = Some(text(row, 1).map_err(read_error)?.trim().parse::<i32>().ok());
            }
            _ => {}
        }
    }
    let declared = marker.flatten().unwrap_or(members.len() as i32);
    Ok((members, declared))
}

fn knowledge_ids<'a>(
    db: &Connection,
    node: &'a str,
    neighbors: impl Iterator<Item = &'a str>,
) -> Result<Value> {
    let mut query = db.prepare(&format!(
        "{LATEST} SELECT EXISTS(
            SELECT 1 {CURRENT} WHERE predicate = 'node_class' AND object = 'knowledge' AND subject = ?1
         )"
    )).map_err(read_error)?;
    let mut ids = Vec::new();
    for id in std::iter::once(node).chain(neighbors) {
        if query
            .query_row([id], |row| row.get(0))
            .map_err(read_error)?
        {
            ids.push(id);
        }
    }
    Ok(json!(ids))
}

pub(super) fn latest(db: &Connection, notebook: &str) -> Result<Value> {
    let row = db
        .query_row(
            "SELECT revision_no, body, parent_revision_no, body_sha, ingress_seq, saved_at
         FROM prompt_revision_fact WHERE draft_id = ?1 ORDER BY revision_no DESC LIMIT 1",
            [notebook],
            |row| {
                let number: i32 = row.get(0)?;
                let body = text(row, 1)?;
                let sha = optional_text(row, 3)?;
                if sha.is_some_and(|hash| hash != format!("{:x}", Sha256::digest(body))) {
                    return Err(rusqlite::Error::InvalidQuery);
                }
                Ok(json!({
                    "notebookId": notebook, "revisionNo": number, "body": body,
                    "parentRevisionNo": row.get::<_, Option<i32>>(2)?, "bodySha": sha,
                    "ingressSeq": row.get::<_, i64>(4)?, "savedAt": text(row, 5)?,
                }))
            },
        )
        .optional()
        .map_err(read_error)?;
    Ok(json!({"revision": row}))
}

pub(super) fn attempt(db: &Connection, workspace: &str, key: &str) -> Result<Value> {
    let attempt = db.query_row(
        "SELECT workspace_epoch, draft_id, revision_no, session_id, session_generation,
                projection_sha, route_fingerprint, profile_key, scope_snapshot, parent_dispatch_key,
                queued_after_dispatch_key, ingress_seq, attempted_at
         FROM dispatch_attempt_fact WHERE dispatch_key = ?1 AND workspace_id = ?2",
        params![key, workspace],
        |row| Ok(json!({
            "dispatchKey": key, "workspaceId": workspace,
            "workspaceEpoch": row.get::<_, i64>(0)?, "notebookId": text(row, 1)?,
            "revisionNo": row.get::<_, i32>(2)?, "sessionId": text(row, 3)?,
            "sessionGeneration": row.get::<_, i64>(4)?,
            "projectionSha": optional_text(row, 5)?, "routeFingerprint": optional_text(row, 6)?,
            "profileKey": row.get::<_, Option<i64>>(7)?, "scopeSnapshot": optional_text(row, 8)?,
            "parentDispatchKey": optional_text(row, 9)?, "queuedAfterDispatchKey": optional_text(row, 10)?,
            "ingressSeq": row.get::<_, i64>(11)?, "attemptedAt": text(row, 12)?,
        })),
    ).optional().map_err(read_error)?;
    let Some(attempt) = attempt else {
        return Ok(json!({"receipt": null}));
    };
    let withdraw: bool = db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM command_receipt_fact
         WHERE workspace_id = ?1 AND command_type = 'attempt.withdraw' AND command_id = ?2)",
            params![workspace, key],
            |row| row.get(0),
        )
        .map_err(read_error)?;
    let mut query = db
        .prepare(
            "SELECT state, error_code, cause, detail, ingress_seq, recorded_at
         FROM dispatch_outcome_fact WHERE dispatch_key = ?1 ORDER BY ingress_seq",
        )
        .map_err(read_error)?;
    let mut rows = query.query([key]).map_err(read_error)?;
    let mut outcomes = Vec::new();
    let mut bytes = 0;
    add_size(&mut bytes, &attempt)?;
    while let Some(row) = rows.next().map_err(read_error)? {
        let state = text(row, 0).map_err(read_error)?;
        if !matches!(
            state,
            "Pending"
                | "PtyWriteAccepted"
                | "Rejected"
                | "TimedOut"
                | "Failed"
                | "DeliveryUnknown"
                | "Dispatched"
                | "StopRequested"
                | "PermissionCancelledByStop"
                | "ResponseComplete"
                | "Interrupted"
                | "WorktreeProvisioned"
                | "WorktreeDisposed"
        ) {
            return Err(READ_FAILED);
        }
        let event = json!({
            "dispatchKey": key, "state": state, "errorCode": optional_text(row, 1).map_err(read_error)?,
            "cause": optional_text(row, 2).map_err(read_error)?, "detail": optional_text(row, 3).map_err(read_error)?,
            "ingressSeq": row.get::<_, i64>(4).map_err(read_error)?, "recordedAt": text(row, 5).map_err(read_error)?,
        });
        add_size(&mut bytes, &event)?;
        outcomes.push(event);
    }
    Ok(
        json!({"receipt": {"attempt": attempt, "outcomes": outcomes, "withdrawCompleted": withdraw}}),
    )
}

fn add_size(bytes: &mut usize, value: &Value) -> Result<()> {
    *bytes += serde_json::to_vec(value).map_err(|_| READ_FAILED)?.len() + 1;
    if *bytes > FRAME_LIMIT {
        Err(LIMIT)
    } else {
        Ok(())
    }
}

fn read_text<'a>(row: &'a Row<'_>, index: usize) -> Result<&'a str> {
    text(row, index).map_err(read_error)
}

fn text<'a>(row: &'a Row<'_>, index: usize) -> rusqlite::Result<&'a str> {
    let value = row.get_ref(index)?;
    if let ValueRef::Text(value) = value
        && value.len() > FRAME_LIMIT
    {
        return Err(rusqlite::Error::SqliteFailure(
            ffi::Error::new(ffi::SQLITE_TOOBIG),
            None,
        ));
    }
    value.as_str().map_err(|_| rusqlite::Error::InvalidQuery)
}

fn optional_text<'a>(row: &'a Row<'_>, index: usize) -> rusqlite::Result<Option<&'a str>> {
    if row.get_ref(index)? == ValueRef::Null {
        Ok(None)
    } else {
        text(row, index).map(Some)
    }
}

fn read_error(error: rusqlite::Error) -> &'static str {
    if error.sqlite_error_code() == Some(ffi::ErrorCode::TooBig) {
        LIMIT
    } else {
        READ_FAILED
    }
}
