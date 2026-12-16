#[cfg(windows)]
mod paths;
#[cfg(windows)]
mod store;

use std::env;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

const HELP: &str = "\
aide-recover — rehearse recovery of a closed v2 workspace store on Windows

  aide-recover import   ROOT WORKSPACE_PATH
  aide-recover read     ROOT WORKSPACE_PATH [NOTEBOOK]
  aide-recover export   ROOT WORKSPACE_PATH
  aide-recover upgrade  ROOT WORKSPACE_PATH TOKEN
  aide-recover append   ROOT WORKSPACE_PATH TOKEN NOTEBOOK REVISION < BODY
  aide-recover rollback ROOT WORKSPACE_PATH TOKEN

Create a fresh disposable directory named aide-recovery-* directly under the system
temporary directory. Put a closed synthetic v2 copy at ROOT/legacy.db, without SQLite
sidecars. WORKSPACE_PATH is its original absolute ASCII Windows drive path, used only
to check the legacy workspace ID in scope-bearing records. Import refuses unbound
stores. Only recovery.db in ROOT receives committed changes.

Read reports the phase and current fence token. Supply NOTEBOOK to read its revisions.
Upgrade admits the copy's candidate writer. Append adds the next notebook revision.
Send UTF-8 on stdin and close it (limit 1 MiB). An exact retry returns the sequence
of the existing candidate revision. The database size limit is 1 GiB.
If a reply was lost, read the current phase/token before retrying. Rollback permanently
fences the candidate in this copy. Read and export still include candidate-era history.

Export writes JSON Lines: a header, legacy dimension and fact records in ingress
order, and an end record with the count. Rows retain their table identity and column
values. Accept an export only after a successful exit and the end record. The
rebuildable claim cache stays in the SQLite copy. Unresolved attempts stay unresolved.

This tool operates on private disposable copies. It has no live transfer or cutover
command. Keep the directory private, including any redirected exports.
";

type Result<T> = std::result::Result<T, &'static str>;

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if matches!(args.as_slice(), [flag] if flag == "--help" || flag == "-h") {
        return match io::stdout().lock().write_all(HELP.as_bytes()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        };
    }

    let started = Instant::now();
    let command = args.first().and_then(|arg| arg.to_str()).unwrap_or("");
    let command = match command {
        "import" | "read" | "export" | "upgrade" | "append" | "rollback" => command,
        _ => "usage",
    };
    let result = run(command, &args);
    // Never log workspace paths, content, or tokens. Stdout is the machine-readable reply.
    let _ = writeln!(
        io::stderr().lock(),
        r#"{{"event":"recovery_command","command":"{command}","code":"{}","elapsed_ms":{}}}"#,
        result.as_ref().err().unwrap_or(&"OK"),
        started.elapsed().as_millis()
    );
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err("USAGE") => ExitCode::from(2),
        Err(_) => ExitCode::FAILURE,
    }
}

fn run(command: &str, args: &[std::ffi::OsString]) -> Result<()> {
    let expected = match command {
        "read" if args.len() == 4 => 4,
        "import" | "read" | "export" => 3,
        "upgrade" | "rollback" => 4,
        "append" => 6,
        _ => return Err("USAGE"),
    };
    if args.len() != expected {
        return Err("USAGE");
    }
    platform_run(command, Path::new(&args[1]), &args[2..])
}

#[cfg(not(windows))]
fn platform_run(_: &str, _: &Path, _: &[std::ffi::OsString]) -> Result<()> {
    Err("WINDOWS_REQUIRED")
}

#[cfg(windows)]
fn platform_run(command: &str, root: &Path, args: &[std::ffi::OsString]) -> Result<()> {
    let workspace_path = args[0].to_str().ok_or("UNSAFE_WORKSPACE_PATH")?;
    let workspace = store::workspace_id(workspace_path)?;
    let root = paths::Root::lock(root)?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    match command {
        "import" => write_json(&mut out, &store::import(&root, &workspace)?)?,
        "read" | "export" => {
            let view = match args.get(1) {
                Some(notebook) => {
                    store::View::Notebook(notebook.to_str().ok_or("INVALID_NOTEBOOK")?)
                }
                None if command == "export" => store::View::History,
                None => store::View::Status,
            };
            store::read(&root, &workspace, view, &mut out)?;
        }
        "upgrade" | "rollback" => {
            let token = args[1].to_str().ok_or("STALE_TOKEN")?;
            write_json(
                &mut out,
                &store::transition(&root, &workspace, token, command)?,
            )?;
        }
        "append" => {
            let token = args[1].to_str().ok_or("STALE_TOKEN")?;
            let notebook = args[2].to_str().ok_or("INVALID_NOTEBOOK")?;
            let revision = args[3]
                .to_str()
                .and_then(|arg| arg.parse::<i64>().ok())
                .filter(|value| *value > 0)
                .ok_or("INVALID_REVISION")?;
            let result = store::append(
                &root,
                &workspace,
                token,
                notebook,
                revision,
                io::stdin().lock(),
            )?;
            write_json(&mut out, &result)?;
        }
        _ => unreachable!(),
    }
    out.flush().map_err(|_| "OUTPUT_FAILED")
}

#[cfg(windows)]
fn write_json(out: &mut dyn Write, value: &impl serde::Serialize) -> Result<()> {
    serde_json::to_writer(&mut *out, value).map_err(|_| "OUTPUT_FAILED")?;
    out.write_all(b"\n").map_err(|_| "OUTPUT_FAILED")
}
