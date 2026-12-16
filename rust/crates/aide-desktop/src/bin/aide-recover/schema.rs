use crate::Result;
use rusqlite::types::ValueRef;
use rusqlite::{Connection, OptionalExtension};
use sha2::{Digest, Sha256};

// WorkspaceSchema.CreateSql + V2Sql + TriggerSql, including the ALTER-produced DDL.
// The Windows fixture executes the original C# literals through both v2 creation paths.
const V2_DDL_SHA: &str = "8d31b38bb932e6cc5bd05e2ffe3797d40647c970bfc966a3cf2454edb8e617dc";

pub const RECOVERY_DDL: &str = "
CREATE TABLE recovery_origin (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    workspace_id TEXT NOT NULL,
    source_sha256 TEXT NOT NULL CHECK (length(source_sha256) = 64),
    instance TEXT NOT NULL CHECK (length(instance) = 32),
    base_ingress INTEGER NOT NULL CHECK (base_ingress >= 0)
);
CREATE TABLE recovery_epoch (
    epoch INTEGER PRIMARY KEY CHECK (epoch BETWEEN 1 AND 3)
);
CREATE TRIGGER recovery_origin_no_update BEFORE UPDATE ON recovery_origin
    BEGIN SELECT RAISE(ABORT, 'RECOVERY_IMMUTABLE'); END;
CREATE TRIGGER recovery_origin_no_delete BEFORE DELETE ON recovery_origin
    BEGIN SELECT RAISE(ABORT, 'RECOVERY_IMMUTABLE'); END;
CREATE TRIGGER recovery_epoch_no_update BEFORE UPDATE ON recovery_epoch
    BEGIN SELECT RAISE(ABORT, 'RECOVERY_IMMUTABLE'); END;
CREATE TRIGGER recovery_epoch_no_delete BEFORE DELETE ON recovery_epoch
    BEGIN SELECT RAISE(ABORT, 'RECOVERY_IMMUTABLE'); END;
CREATE TRIGGER recovery_epoch_order BEFORE INSERT ON recovery_epoch
    WHEN NEW.epoch <> (SELECT coalesce(max(epoch), 0) + 1 FROM recovery_epoch)
    BEGIN SELECT RAISE(ABORT, 'RECOVERY_EPOCH_ORDER'); END;
";

// Rebuildable caches and control tables are preserved in SQLite and excluded from history export.
pub const DIMENSIONS: &[&str] = &["workspace_dim", "node_dim", "session_dim"];
pub const FACTS: &[&str] = &[
    "assessment_fact",
    "checklist_obligation_fact",
    "command_receipt_fact",
    "dispatch_attempt_fact",
    "dispatch_outcome_fact",
    "disposition_fact",
    "evidence_assertion_fact",
    "evidence_link_fact",
    "harness_profile_dim",
    "journey_dim",
    "notebook_dim",
    "permission_decision_fact",
    "profile_observation_fact",
    "prompt_revision_fact",
    "scope_generation_desired_fact",
    "scope_snapshot_committed_fact",
];

pub fn verify_schema(db: &Connection, managed: bool) -> Result<()> {
    let encoding: String = db
        .query_row("PRAGMA encoding", [], |row| row.get(0))
        .map_err(|_| "INVALID_DATABASE")?;
    if encoding != "UTF-8" {
        return Err("UNSUPPORTED_SCHEMA");
    }
    let (legacy, recovery) = sql_digests(db)?;
    if legacy != V2_DDL_SHA {
        return Err("UNSUPPORTED_SCHEMA");
    }
    if managed {
        let expected = Connection::open_in_memory().map_err(|_| "SQLITE_FAILED")?;
        expected
            .execute_batch(RECOVERY_DDL)
            .map_err(|_| "SQLITE_FAILED")?;
        if recovery != sql_digests(&expected)?.1 {
            return Err("UNSUPPORTED_RECOVERY_SCHEMA");
        }
    } else if recovery != format!("{:x}", Sha256::digest([])) {
        return Err("UNSUPPORTED_SCHEMA");
    }

    let mut versions = db
        .prepare("SELECT version FROM schema_version ORDER BY version")
        .map_err(|_| "UNSUPPORTED_SCHEMA")?;
    let versions = versions
        .query_map([], |row| row.get::<_, i64>(0))
        .and_then(Iterator::collect::<rusqlite::Result<Vec<_>>>)
        .map_err(|_| "UNSUPPORTED_SCHEMA")?;
    if versions != [2] && versions != [1, 2] {
        return Err("UNSUPPORTED_SCHEMA");
    }
    Ok(())
}

fn sql_digests(db: &Connection) -> Result<(String, String)> {
    let mut legacy = Sha256::new();
    let mut recovery = Sha256::new();
    let mut stmt = db.prepare(
        "SELECT type, name, tbl_name, sql FROM sqlite_schema WHERE sql IS NOT NULL ORDER BY type, name",
    ).map_err(|_| "INVALID_DATABASE")?;
    let mut rows = stmt.query([]).map_err(|_| "INVALID_DATABASE")?;
    while let Some(row) = rows.next().map_err(|_| "INVALID_DATABASE")? {
        let kind: String = row.get(0).map_err(|_| "INVALID_DATABASE")?;
        let name: String = row.get(1).map_err(|_| "INVALID_DATABASE")?;
        let table: String = row.get(2).map_err(|_| "INVALID_DATABASE")?;
        let sql: String = row.get(3).map_err(|_| "INVALID_DATABASE")?;
        let digest = if name.starts_with("recovery_") {
            &mut recovery
        } else {
            &mut legacy
        };
        digest.update(format!(
            "{kind}\n{name}\n{table}\n{}\n",
            canonical_sql(&sql)
        ));
    }
    Ok((
        format!("{:x}", legacy.finalize()),
        format!("{:x}", recovery.finalize()),
    ))
}

// SQLite keeps source formatting in sqlite_schema. Normalize layout outside quoted
// values only, so a change inside a constraint string is still a schema change.
fn canonical_sql(sql: &str) -> String {
    let mut result = String::with_capacity(sql.len());
    let mut quote = None;
    let mut space = false;
    for ch in sql.chars() {
        if quote.is_none() && ch.is_ascii_whitespace() {
            space = !result.is_empty();
            continue;
        }
        if space {
            result.push(' ');
            space = false;
        }
        match quote {
            Some(delimiter) if ch == delimiter => quote = None,
            None if ch == '\'' || ch == '"' || ch == '\x60' => quote = Some(ch),
            _ => {}
        }
        result.push(ch);
    }
    result
}

pub fn check_scope(db: &Connection, workspace: &str) -> Result<()> {
    let mut found = false;
    let mut stmt = db
        .prepare(
            "SELECT workspace_id, root_path FROM workspace_dim
         UNION
         SELECT workspace_id, NULL FROM command_receipt_fact
         UNION
         SELECT workspace_id, NULL FROM dispatch_attempt_fact",
        )
        .map_err(|_| "INVALID_DATABASE")?;
    let mut rows = stmt.query([]).map_err(|_| "INVALID_DATABASE")?;
    while let Some(row) = rows.next().map_err(|_| "INVALID_DATABASE")? {
        let id: String = row.get(0).map_err(|_| "INVALID_DATABASE")?;
        let path: Option<String> = row.get(1).map_err(|_| "INVALID_DATABASE")?;
        if id != workspace
            || path.is_some_and(|p| super::workspace_id(&p).as_deref() != Ok(workspace))
        {
            return Err("WRONG_WORKSPACE");
        }
        found = true;
    }
    if !found {
        return Err("UNBOUND_WORKSPACE");
    }
    Ok(())
}

pub fn verify_history(db: &Connection) -> Result<i64> {
    let integrity: String = db
        .query_row("PRAGMA integrity_check", [], |r| r.get(0))
        .map_err(|_| "INVALID_DATABASE")?;
    if integrity != "ok" || has_row(db, "PRAGMA foreign_key_check")? {
        return Err("INVALID_HISTORY");
    }
    // Include SQLite's trigger-enforced references, which foreign_key_check cannot see.
    if has_row(db, "
        SELECT 1 FROM dispatch_attempt_fact a WHERE NOT EXISTS (
            SELECT 1 FROM prompt_revision_fact r WHERE r.draft_id=a.draft_id AND r.revision_no=a.revision_no)
        UNION ALL SELECT 1 FROM prompt_revision_fact r WHERE NOT EXISTS (
            SELECT 1 FROM notebook_dim n WHERE n.notebook_id=r.draft_id)
        UNION ALL SELECT 1 FROM prompt_revision_fact r WHERE r.parent_revision_no IS NOT NULL AND
            NOT EXISTS (SELECT 1 FROM prompt_revision_fact p WHERE p.draft_id=r.draft_id
                AND p.revision_no=r.parent_revision_no)
        UNION ALL SELECT 1 FROM notebook_dim n WHERE n.owner_journey_id IS NOT NULL AND
            NOT EXISTS (SELECT 1 FROM journey_dim j WHERE j.journey_id=n.owner_journey_id)
        LIMIT 1
    ")? {
        return Err("INVALID_HISTORY");
    }

    let head = ingress(db)?;
    let mut columns = db
        .prepare("SELECT type FROM pragma_table_info(?1) ORDER BY cid")
        .map_err(|_| "INVALID_HISTORY")?;
    for (table, column) in ordered_tables() {
        let types = columns
            .query_map([table], |row| row.get::<_, String>(0))
            .and_then(Iterator::collect::<rusqlite::Result<Vec<_>>>)
            .map_err(|_| "INVALID_HISTORY")?;
        let mut stmt = db
            .prepare(&format!("SELECT * FROM {table}"))
            .map_err(|_| "INVALID_HISTORY")?;
        let position = stmt.column_index(column).map_err(|_| "INVALID_HISTORY")?;
        let mut rows = stmt.query([]).map_err(|_| "INVALID_HISTORY")?;
        while let Some(row) = rows.next().map_err(|_| "INVALID_HISTORY")? {
            let seq: i64 = row.get(position).map_err(|_| "INVALID_HISTORY")?;
            if !(0..=head).contains(&seq) {
                return Err("INVALID_HISTORY");
            }
            for (index, ty) in types.iter().enumerate() {
                match (
                    ty.as_str(),
                    row.get_ref(index).map_err(|_| "INVALID_HISTORY")?,
                ) {
                    (_, ValueRef::Null) | ("INTEGER", ValueRef::Integer(_)) => (),
                    ("TEXT", ValueRef::Text(bytes)) if std::str::from_utf8(bytes).is_ok() => (),
                    _ => return Err("INVALID_HISTORY"),
                }
            }
        }
    }

    let mut stmt = db
        .prepare("SELECT body, body_sha FROM prompt_revision_fact")
        .map_err(|_| "INVALID_HISTORY")?;
    let mut revisions = stmt.query([]).map_err(|_| "INVALID_HISTORY")?;
    while let Some(row) = revisions.next().map_err(|_| "INVALID_HISTORY")? {
        let body = row
            .get_ref(0)
            .and_then(|value| Ok(value.as_str()?))
            .map_err(|_| "INVALID_HISTORY")?;
        let saved: Option<String> = row.get(1).map_err(|_| "INVALID_HISTORY")?;
        if saved.is_some_and(|sha| sha != format!("{:x}", Sha256::digest(body.as_bytes()))) {
            return Err("INVALID_HISTORY");
        }
    }
    Ok(head)
}

pub fn ordered_tables() -> impl Iterator<Item = (&'static str, &'static str)> {
    DIMENSIONS
        .iter()
        .map(|&table| (table, "valid_from_seq"))
        .chain(FACTS.iter().map(|&table| (table, "ingress_seq")))
}

pub fn ingress(db: &Connection) -> Result<i64> {
    let (epoch, seq) = db
        .query_row(
            "SELECT core_epoch, ingress_seq FROM core_state WHERE id=1",
            [],
            |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)),
        )
        .map_err(|_| "INVALID_HISTORY")?;
    if epoch < 0 || seq < 0 {
        return Err("INVALID_HISTORY");
    }
    Ok(seq)
}

fn has_row(db: &Connection, sql: &str) -> Result<bool> {
    db.query_row(sql, [], |_| Ok(()))
        .optional()
        .map(|row| row.is_some())
        .map_err(|_| "INVALID_HISTORY")
}
