#[path = "schema.rs"]
mod schema;

use crate::paths::{self, PENDING, RECOVERY, Root};
use crate::{Result, write_json};
use rusqlite::config::DbConfig;
use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Phase {
    Imported,
    Candidate,
    Recovered,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Status {
    workspace: String,
    source_sha256: String,
    phase: Phase,
    pub(crate) epoch: i64,
    token: String,
    pub(crate) ingress_sequence: i64,
}

impl Status {
    pub(crate) fn check_fence(&self, token: &str, phase: Phase) -> Result<()> {
        if self.token != token {
            return Err("STALE_TOKEN");
        }
        if self.phase != phase {
            return Err("INVALID_PHASE");
        }
        Ok(())
    }
}

#[derive(Serialize)]
pub struct Receipt {
    sequence: i64,
    replayed: bool,
}

pub fn workspace_id(path: &str) -> Result<String> {
    let path = path.replace('/', "\\");
    let path = path.trim_end_matches('\\');
    let bytes = path.as_bytes();
    if !bytes.is_ascii()
        || bytes.len() < 4
        || !bytes[0].is_ascii_alphabetic()
        || &bytes[1..3] != b":\\"
        || path[3..].split('\\').any(|part| {
            part.is_empty()
                || part.ends_with([' ', '.'])
                || part
                    .bytes()
                    .any(|byte| byte.is_ascii_control() || b":*?\"<>|".contains(&byte))
        })
    {
        return Err("UNSAFE_WORKSPACE_PATH");
    }
    let sum = Sha256::digest(path.to_ascii_lowercase().as_bytes());
    Ok(format!(
        "aide.{:032x}",
        u128::from_be_bytes(sum[..16].try_into().unwrap())
    ))
}

pub fn import(root: &Root, workspace: &str) -> Result<Status> {
    if paths::exists_plain(&root.file(RECOVERY))? {
        return Err("ALREADY_IMPORTED");
    }
    let source = root.source()?;
    stage(root, source, false, |pending, digest| {
        let base_ingress = {
            // The staged bytes may have a WAL-mode header from a clean legacy shutdown.
            let db = open_immutable(pending)?;
            schema::verify_schema(&db, false)?;
            schema::check_scope(&db, workspace)?;
            schema::verify_history(&db)?
        };
        root.no_sidecars(paths::LEGACY)?;
        let mut db = open_write(pending, true)?;
        let tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| "SQLITE_FAILED")?;
        tx.execute_batch(schema::RECOVERY_DDL)
            .map_err(|_| "SQLITE_FAILED")?;
        tx.execute(
            "INSERT INTO recovery_origin VALUES (1, ?1, ?2, lower(hex(randomblob(16))), ?3)",
            params![workspace, digest, base_ingress],
        )
        .map_err(|_| "SQLITE_FAILED")?;
        tx.execute("INSERT INTO recovery_epoch VALUES (1)", [])
            .map_err(|_| "SQLITE_FAILED")?;
        let state = status(&tx, root, workspace)?;
        tx.commit().map_err(|_| "COMMIT_FAILED")?;
        Ok((state, true))
    })
}

pub enum View<'a> {
    Status,
    History,
    Notebook(&'a str),
}

pub(crate) fn with_read<T>(
    root: &Root,
    workspace: &str,
    operation: impl FnOnce(&Connection, &Status) -> Result<T>,
) -> Result<T> {
    let (_pinned, db, state) = checked_snapshot(root, workspace)?;
    operation(&db, &state)
}

fn checked_snapshot(root: &Root, workspace: &str) -> Result<(File, Connection, Status)> {
    let pinned = root.managed()?;
    let db = open_immutable(&root.file(RECOVERY))?;
    schema::verify_schema(&db, true)?;
    let state = status(&db, root, workspace)?;
    schema::check_scope(&db, workspace)?;
    Ok((pinned, db, state))
}
pub fn read(root: &Root, workspace: &str, view: View<'_>, out: &mut dyn Write) -> Result<()> {
    with_read(root, workspace, |db, state| match view {
        View::History => {
            schema::verify_history(db)?;
            export_history(db, state, out)
        }
        View::Notebook(notebook) => read_notebook(db, state, notebook, out),
        View::Status => write_json(out, state),
    })
}

pub fn transition(root: &Root, workspace: &str, token: &str, command: &str) -> Result<Status> {
    let phase = if command == "upgrade" {
        Phase::Imported
    } else {
        Phase::Candidate
    };
    edit(root, workspace, token, phase, |db, state| {
        db.execute("INSERT INTO recovery_epoch VALUES (?1)", [state.epoch + 1])
            .map_err(|_| "SQLITE_FAILED")?;
        Ok((status(db, root, workspace)?, true))
    })
}

pub fn append(
    root: &Root,
    workspace: &str,
    token: &str,
    notebook: &str,
    revision: i64,
    mut stdin: impl Read,
) -> Result<Receipt> {
    validate_notebook(notebook)?;
    edit(root, workspace, token, Phase::Candidate, |db, state| {
        let (base_ingress, head): (i64, Option<i64>) = db.query_row(
            "SELECT base_ingress, (SELECT max(revision_no) FROM prompt_revision_fact WHERE draft_id=?1)
             FROM recovery_origin WHERE id=1",
            [notebook], |row| Ok((row.get(0)?, row.get(1)?)),
        ).map_err(|_| "SQLITE_FAILED")?;

        let existing: Option<(String, i64)> = db.query_row(
            "SELECT body, ingress_seq FROM prompt_revision_fact WHERE draft_id=?1 AND revision_no=?2",
            params![notebook, revision], |row| Ok((row.get(0)?, row.get(1)?)),
        ).optional().map_err(|_| "SQLITE_FAILED")?;
        if let Some((saved, sequence)) = existing {
            if sequence <= base_ingress || saved != body(&mut stdin)? {
                return Err("REVISION_CONFLICT");
            }
            return Ok((
                Receipt {
                    sequence,
                    replayed: true,
                },
                false,
            ));
        }

        require_notebook(db, notebook)?;
        if head.unwrap_or(0).checked_add(1) != Some(revision) {
            return Err("REVISION_ORDER");
        }

        let sequence = advance_ingress(db, state.ingress_sequence)?;
        let body = body(&mut stdin)?;
        insert_revision(db, notebook, revision, head, sequence, &body)?;
        Ok((
            Receipt {
                sequence,
                replayed: false,
            },
            true,
        ))
    })
}

pub(crate) const MAX_BODY: usize = 1024 * 1024;

pub(crate) fn validate_notebook(notebook: &str) -> Result<()> {
    if notebook.is_empty() || notebook.len() > 512 || notebook.chars().any(char::is_control) {
        return Err("INVALID_NOTEBOOK");
    }
    Ok(())
}

pub(crate) fn require_notebook(db: &Connection, notebook: &str) -> Result<()> {
    let known: bool = db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM notebook_dim WHERE notebook_id=?1)",
            [notebook],
            |row| row.get(0),
        )
        .map_err(|_| "SQLITE_FAILED")?;
    if !known {
        return Err("UNKNOWN_NOTEBOOK");
    }
    Ok(())
}

pub(crate) fn advance_ingress(db: &Connection, current: i64) -> Result<i64> {
    let next = current.checked_add(1).ok_or("SEQUENCE_EXHAUSTED")?;
    db.execute("UPDATE core_state SET ingress_seq=?1 WHERE id=1", [next])
        .map_err(|_| "SQLITE_FAILED")?;
    Ok(next)
}

pub(crate) fn insert_revision(
    db: &Connection,
    notebook: &str,
    revision: i64,
    parent: Option<i64>,
    sequence: i64,
    body: &str,
) -> Result<()> {
    let sha = format!("{:x}", Sha256::digest(body.as_bytes()));
    db.execute(
        "INSERT INTO prompt_revision_fact
         (draft_id, revision_no, body, saved_at, ingress_seq, parent_revision_no, body_sha)
         VALUES (?1, ?2, ?3, strftime('%Y-%m-%dT%H:%M:%f0000+00:00','now'), ?4, ?5, ?6)",
        params![notebook, revision, body, sequence, parent, sha],
    )
    .map_err(|_| "REVISION_WRITE_FAILED")?;
    Ok(())
}

fn body(stdin: &mut impl Read) -> Result<String> {
    writeln!(
        io::stderr().lock(),
        r#"{{"event":"awaiting_body","limit_bytes":{MAX_BODY}}}"#
    )
    .map_err(|_| "OUTPUT_FAILED")?;
    let mut body = Vec::new();
    stdin
        .take(MAX_BODY as u64 + 1)
        .read_to_end(&mut body)
        .map_err(|_| "INVALID_BODY")?;
    if body.is_empty() || body.len() > MAX_BODY {
        return Err("INVALID_BODY");
    }
    String::from_utf8(body).map_err(|_| "INVALID_BODY")
}

pub(crate) fn edit<T>(
    root: &Root,
    workspace: &str,
    token: &str,
    phase: Phase,
    operation: impl FnOnce(&Connection, &Status) -> Result<(T, bool)>,
) -> Result<T> {
    let (published, db, state) = checked_snapshot(root, workspace)?;
    state.check_fence(token, phase)?;
    drop(db);
    stage(root, published, true, |pending, _| {
        let mut db = open_write(pending, false)?;
        let tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| "SQLITE_FAILED")?;
        let result = operation(&tx, &state)?;
        tx.commit().map_err(|_| "COMMIT_FAILED")?;
        Ok(result)
    })
}

fn stage<T>(
    root: &Root,
    mut source: File,
    replace: bool,
    action: impl FnOnce(&Path, &str) -> Result<(T, bool)>,
) -> Result<T> {
    root.clean_pending()?;
    let pending = root.file(PENDING);
    let result = (|| {
        let (staged, digest) = paths::copy_closed(&mut source, &pending)?;
        let (value, changed) = action(&pending, &digest)?;
        if changed {
            root.no_sidecars(PENDING)?;
            paths::sync_staged(&staged)?;
            drop(staged);
            if replace {
                drop(source);
            }
            root.publish(replace)?;
        }
        Ok(value)
    })();
    let cleanup = root.clean_pending();
    result.and_then(|value| cleanup.map(|()| value))
}

fn open_write(path: &Path, legacy: bool) -> Result<Connection> {
    let db = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NOFOLLOW,
    )
    .map_err(|_| "INVALID_DATABASE")?;
    db.set_db_config(DbConfig::SQLITE_DBCONFIG_DEFENSIVE, true)
        .map_err(|_| "SQLITE_FAILED")?;
    db.execute_batch(
        "PRAGMA trusted_schema=OFF; PRAGMA foreign_keys=ON;
                      PRAGMA recursive_triggers=ON; PRAGMA synchronous=FULL;",
    )
    .map_err(|_| "SQLITE_FAILED")?;
    let sql = if legacy {
        "PRAGMA journal_mode=DELETE"
    } else {
        "PRAGMA journal_mode"
    };
    let mode: String = db
        .query_row(sql, [], |row| row.get(0))
        .map_err(|_| "SQLITE_FAILED")?;
    if mode != "delete" {
        return Err("UNSUPPORTED_JOURNAL_MODE");
    }
    Ok(db)
}

fn open_immutable(path: &Path) -> Result<Connection> {
    let mut uri = String::from("file:/");
    for byte in path.to_str().ok_or("UNSAFE_PATH")?.bytes() {
        match byte {
            b'\\' => uri.push('/'),
            b'/' | b':' | b'-' | b'_' | b'.' | b'0'..=b'9' | b'A'..=b'Z' | b'a'..=b'z' => {
                uri.push(char::from(byte));
            }
            _ => {
                use std::fmt::Write;
                write!(uri, "%{byte:02X}").unwrap();
            }
        }
    }
    uri.push_str("?mode=ro&immutable=1");
    let db = Connection::open_with_flags(
        uri,
        OpenFlags::SQLITE_OPEN_READ_ONLY
            | OpenFlags::SQLITE_OPEN_URI
            | OpenFlags::SQLITE_OPEN_NOFOLLOW,
    )
    .map_err(|_| "INVALID_DATABASE")?;
    db.execute_batch("PRAGMA query_only=ON; PRAGMA trusted_schema=OFF;")
        .map_err(|_| "INVALID_DATABASE")?;
    Ok(db)
}

fn status(db: &Connection, root: &Root, expected: &str) -> Result<Status> {
    let (workspace, source_sha256, instance, base): (String, String, String, i64) = db.query_row(
        "SELECT workspace_id, source_sha256, instance, base_ingress FROM recovery_origin WHERE id=1",
        [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
    ).map_err(|_| "INVALID_RECOVERY_STATE")?;
    if workspace != expected {
        return Err("WRONG_WORKSPACE");
    }
    let (epoch, count): (i64, i64) = db
        .query_row("SELECT max(epoch), count(*) FROM recovery_epoch", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .map_err(|_| "INVALID_RECOVERY_STATE")?;
    let phase = match (epoch, count) {
        (1, 1) => Phase::Imported,
        (2, 2) => Phase::Candidate,
        (3, 3) => Phase::Recovered,
        _ => return Err("INVALID_RECOVERY_STATE"),
    };
    let ingress_sequence = schema::ingress(db)?;
    if ingress_sequence < base || (epoch == 1 && ingress_sequence != base) {
        return Err("INVALID_RECOVERY_STATE");
    }

    // A fence is a compare-and-swap value for one disposable copy, never a credential.
    let path = root.path().to_str().ok_or("UNSAFE_PATH")?;
    let input = format!(
        "aide-recover/1\n{}\n{instance}\n{workspace}\n{epoch}",
        path.to_lowercase()
    );
    let token = format!("{:x}", Sha256::digest(input.as_bytes()));
    Ok(Status {
        workspace,
        source_sha256,
        phase,
        epoch,
        token,
        ingress_sequence,
    })
}

fn write_header(out: &mut dyn Write, state: &Status) -> Result<()> {
    write_json(
        out,
        &json!({
            "kind": "header", "format": "aide-recovery/1", "workspace": state.workspace,
            "source_sha256": state.source_sha256, "phase": state.phase,
            "ingress_sequence": state.ingress_sequence,
        }),
    )
}

fn read_notebook(
    db: &Connection,
    state: &Status,
    notebook: &str,
    out: &mut dyn Write,
) -> Result<()> {
    let known: bool = db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM notebook_dim WHERE notebook_id=?1)",
            [notebook],
            |r| r.get(0),
        )
        .map_err(|_| "READ_FAILED")?;
    if !known {
        return Err("UNKNOWN_NOTEBOOK");
    }
    let mut stmt = db.prepare("SELECT * FROM prompt_revision_fact WHERE draft_id=?1 ORDER BY ingress_seq, revision_no")
        .map_err(|_| "READ_FAILED")?;
    let columns: Vec<_> = stmt.column_names().map(str::to_owned).collect();
    let mut rows = stmt.query([notebook]).map_err(|_| "READ_FAILED")?;
    write_header(out, state)?;
    let mut count = 0_u64;
    while let Some(row) = rows.next().map_err(|_| "READ_FAILED")? {
        write_record(
            out,
            "prompt_revision_fact",
            row.get("ingress_seq").map_err(|_| "READ_FAILED")?,
            &columns,
            row,
        )?;
        count += 1;
    }
    write_json(out, &json!({"kind": "end", "count": count}))
}

fn export_history(db: &Connection, state: &Status, out: &mut dyn Write) -> Result<()> {
    write_header(out, state)?;
    let tables: Vec<_> = schema::ordered_tables().collect();
    let order_sql = tables
        .iter()
        .enumerate()
        .map(|(index, (table, column))| {
            format!("SELECT {index} AS source, rowid AS id, {column} AS seq FROM {table}")
        })
        .collect::<Vec<_>>()
        .join(" UNION ALL ")
        + " ORDER BY seq, source, id";
    let mut ordered = db.prepare(&order_sql).map_err(|_| "EXPORT_FAILED")?;
    let mut rows = ordered.query([]).map_err(|_| "EXPORT_FAILED")?;
    let mut readers = Vec::new();
    for (table, _) in tables {
        let stmt = db
            .prepare(&format!("SELECT * FROM {table} WHERE rowid=?1"))
            .map_err(|_| "EXPORT_FAILED")?;
        let columns: Vec<_> = stmt.column_names().map(str::to_owned).collect();
        readers.push((table, stmt, columns));
    }
    let mut count = 0_u64;
    while let Some(position) = rows.next().map_err(|_| "EXPORT_FAILED")? {
        let source: u32 = position.get(0).map_err(|_| "EXPORT_FAILED")?;
        let id: i64 = position.get(1).map_err(|_| "EXPORT_FAILED")?;
        let sequence: i64 = position.get(2).map_err(|_| "EXPORT_FAILED")?;
        let (table, stmt, columns) = &mut readers[source as usize];
        let mut current = stmt.query([id]).map_err(|_| "EXPORT_FAILED")?;
        let row = current
            .next()
            .map_err(|_| "EXPORT_FAILED")?
            .ok_or("EXPORT_FAILED")?;
        write_record(out, table, sequence, columns, row)?;
        count += 1;
    }
    write_json(out, &json!({"kind": "end", "count": count}))
}

fn write_record(
    out: &mut dyn Write,
    table: &str,
    sequence: i64,
    columns: &[String],
    row: &rusqlite::Row<'_>,
) -> Result<()> {
    use rusqlite::types::ValueRef;
    let mut values = Map::new();
    for (index, column) in columns.iter().enumerate() {
        let value = match row.get_ref(index).map_err(|_| "INVALID_HISTORY")? {
            ValueRef::Null => Value::Null,
            ValueRef::Integer(value) => json!(value),
            ValueRef::Text(bytes) => {
                json!(std::str::from_utf8(bytes).map_err(|_| "INVALID_HISTORY")?)
            }
            _ => return Err("INVALID_HISTORY"),
        };
        values.insert(column.clone(), value);
    }
    write_json(
        out,
        &json!({
            "kind": "record", "table": table, "sequence": sequence, "values": values,
        }),
    )
}
