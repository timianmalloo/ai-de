use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{io::Read, path::Path, time::Duration};
pub struct Context {
    db: Option<Connection>,
    session: String,
    generation: i64,
    write: bool,
}
impl Context {
    pub fn open(args: &[String]) -> Result<Self, Box<dyn std::error::Error>> {
        let mut dir = None;
        let mut init = false;
        let mut session = String::new();
        let mut generation = 0;
        let mut write = false;
        let mut i = 0;
        while i < args.len() {
            match args[i].as_str() {
                "--init-local" | "--local" => {
                    init = args[i] == "--init-local";
                    i += 1;
                    dir = Some(args.get(i).ok_or("missing directory")?.clone());
                }
                "--session" => {
                    i += 1;
                    session = args.get(i).ok_or("missing session")?.clone();
                }
                "--generation" => {
                    i += 1;
                    generation = args.get(i).ok_or("missing generation")?.parse()?;
                }
                "--allow-write" => write = true,
                _ => return Err("unknown option; use --help".into()),
            }
            i += 1;
        }
        let mut ctx = Self {
            db: None,
            session,
            generation,
            write,
        };
        if let Some(dir) = dir {
            if ctx.session.is_empty() || ctx.session.len() > 128 {
                return Err("session required (1..128 bytes)".into());
            }
            let path = Path::new(&dir);
            if init {
                std::fs::create_dir(path)?;
            }
            if std::fs::symlink_metadata(path)?.file_type().is_symlink() {
                return Err("linked directory refused".into());
            }
            let file = path.join("local-mcp.sqlite");
            if !init && std::fs::symlink_metadata(&file)?.file_type().is_symlink() {
                return Err("linked store refused".into());
            }
            // The local format uses rollback journals. Read-only SQLite WAL opens
            // can create SHM/WAL sidecars; refuse that format before opening SQLite.
            // Do not use immutable=1: it could hide a live writer's committed WAL.
            if !init && !write {
                let mut header = [0u8; 20];
                std::fs::File::open(&file)?.read_exact(&mut header)?;
                if header[18] != 1 || header[19] != 1 {
                    return Err("read-only local store requires rollback journal format".into());
                }
            }
            let flags = if init {
                OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE
            } else if write {
                OpenFlags::SQLITE_OPEN_READ_WRITE
            } else {
                OpenFlags::SQLITE_OPEN_READ_ONLY
            };
            let db = Connection::open_with_flags(file, flags)?;
            db.busy_timeout(Duration::from_secs(5))?;
            if init {
                db.execute_batch("PRAGMA journal_mode=DELETE; PRAGMA synchronous=FULL; CREATE TABLE authority(session TEXT PRIMARY KEY,generation INTEGER NOT NULL); CREATE TABLE requests(id TEXT PRIMARY KEY,digest TEXT NOT NULL,response TEXT NOT NULL); CREATE TABLE events(seq INTEGER PRIMARY KEY,kind TEXT NOT NULL,body TEXT NOT NULL); PRAGMA user_version=1;")?;
                db.execute("INSERT INTO authority VALUES(?1,1)", [&ctx.session])?;
                return Ok(ctx);
            }
            let version: i64 = db.query_row("PRAGMA user_version", [], |r| r.get(0))?;
            if version != 1 {
                return Err("unsupported store version".into());
            }
            ctx.db = Some(db);
        } else if !args.is_empty() {
            return Err("--local required".into());
        }
        Ok(ctx)
    }
    pub fn call(&mut self, r: &Value) -> String {
        let id = r["id"].clone();
        let wrap = |v: Value| json!({"jsonrpc":"2.0","id":id,"result":v}).to_string();
        let Some(db) = self.db.as_mut() else {
            return wrap(super::text(
                "This is not an AI-DE session. Use --help to opt into isolated local authority.",
            ));
        };
        let result = (|| -> Result<String, Box<dyn std::error::Error>> {
            let tx = db.transaction_with_behavior(if self.write {
                TransactionBehavior::Immediate
            } else {
                TransactionBehavior::Deferred
            })?;
            let (session, generation): (String, i64) =
                tx.query_row("SELECT session,generation FROM authority", [], |r| {
                    Ok((r.get(0)?, r.get(1)?))
                })?;
            if session != self.session {
                return Ok(wrap(super::text(
                    "denied: launcher session does not match local authority",
                )));
            }
            if generation != self.generation {
                return Ok(wrap(super::text(
                    "stale: launcher generation does not match local authority",
                )));
            }
            // Readers neither consume writer IDs nor replay a prior writer's
            // accepted mutation. The connection itself also forbids writes.
            if !self.write {
                let response = wrap(match tools_call(&tx, &session, generation, false, r) {
                    Ok(v) => v,
                    Err(e) => super::text(&format!("refused: {e}")),
                });
                return Ok(if response.len() > 2 * 1024 * 1024 {
                    wrap(super::text("output bound exceeded; narrow limit"))
                } else {
                    response
                });
            }
            let key = id.to_string();
            let digest = format!("{:x}", Sha256::digest(r.to_string().as_bytes()));
            if let Some((old, response)) = tx
                .query_row(
                    "SELECT digest,response FROM requests WHERE id=?1",
                    [&key],
                    |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
                )
                .optional()?
            {
                return Ok(if old == digest {
                    response
                } else {
                    super::error(id.clone(), -32600, "request ID reused with changed request")
                        .to_string()
                });
            }
            let count: i64 = tx.query_row("SELECT count(*) FROM requests", [], |r| r.get(0))?;
            if count >= 10000 {
                return Ok(wrap(super::text("capacity reached: request refused")));
            }
            tx.execute_batch("SAVEPOINT tool_effect")?;
            let body = tools_call(&tx, &session, self.generation, self.write, r);
            if body.is_err() {
                tx.execute_batch("ROLLBACK TO tool_effect")?;
            }
            tx.execute_batch("RELEASE tool_effect")?;
            let response = wrap(match body {
                Ok(v) => v,
                Err(e) => super::text(&format!("refused: {e}")),
            });
            if response.len() > 2 * 1024 * 1024 {
                return Ok(wrap(super::text("output bound exceeded; narrow limit")));
            }
            tx.execute(
                "INSERT INTO requests VALUES(?1,?2,?3)",
                params![key, digest, response],
            )?;
            tx.commit()?;
            Ok(response)
        })();
        result.unwrap_or_else(|_| {
            wrap(super::text(
                "store unavailable: transaction refused; retry same request ID",
            ))
        })
    }
}
fn tools_call(
    tx: &rusqlite::Transaction<'_>,
    session: &str,
    generation: i64,
    write: bool,
    r: &Value,
) -> Result<Value, String> {
    super::tools::call(tx, session, generation, write, &r["params"])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reader_connection_enforces_sqlite_readonly() {
        let dir = std::env::temp_dir().join(format!("aide-mcp-readonly-{}", std::process::id()));
        let path = dir.to_str().unwrap().to_string();
        Context::open(&[
            "--init-local".into(),
            path.clone(),
            "--session".into(),
            "alice".into(),
        ])
        .unwrap();
        let ctx = Context::open(&[
            "--local".into(),
            path,
            "--session".into(),
            "alice".into(),
            "--generation".into(),
            "1".into(),
        ])
        .unwrap();
        let db = ctx.db.as_ref().unwrap();
        assert!(db.is_readonly("main").unwrap());
        let error = db
            .execute("INSERT INTO events VALUES(1,'board','{}')", [])
            .unwrap_err();
        assert_eq!(
            error.sqlite_error_code(),
            Some(rusqlite::ErrorCode::ReadOnly)
        );
        drop(ctx);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
