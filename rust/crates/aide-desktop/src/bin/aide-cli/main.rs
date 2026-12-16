mod active_context;
mod assignments;
mod clients;
mod collaboration;
mod command_line;
mod comparison;
mod disposition;
mod entries;
mod inquiry;
mod intent;
mod local_models;
mod monitor;
mod notebook;
mod profiles;
mod retention;
mod review_artifacts;
mod runtime;
mod source_inspector;
mod store;
mod terminal;
mod views;

use entries::{Entry, EntryKind, EntryStore};
use runtime::{Job, Watcher, excluded_directory, has_dotnet_project};
use std::env;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};
use store::Store;

const MAX_DEPTH: usize = 8;
const MAX_FILES: usize = 1_000;
const MAX_ENTRIES: usize = 10_000;
const MAX_FILE_BYTES: u64 = 1_000_000;
const MAX_MATCHES: usize = 100;
type SourceMatch = (PathBuf, usize, String);
const HELP: &str = "aide-cli — local developer workbench\n\
Usage: aide-cli [--workbench] [--data DIR] [--entries DIR] [--evidence DIR] [--help]\n\
By default, `pwsh -NoProfile` opens first. Exit PowerShell to enter the workbench.\n\
Use --workbench to bypass PowerShell. In the workbench, `shell` opens PowerShell\n\
in the workspace and returns here on exit.\n\
Commands: help, shell, terminal help, retention help, files [PATH], search <TEXT> [PATH], understand <TEXT> [PATH],\n\
          draft <COMMAND>, preview, run, status, stop, changes, note <TEXT>,\n\
          restore, review, workspace, quit\n\
Views: view help for keyboard layout controls. Use . ARGS in a selected tool.\n\
Services: profiles help, coord help, mcp help, daemon help. These clients only read from attached services.\n\
Live updates: watch status|restart. Notices appear at the next command boundary.\n\
              understand refresh captures a new snapshot without changing older IDs.\n\
Source: understand inspect [PATH], understand edges latest, understand graph latest,\n\
        understand source latest EDGE. Use search for literal text.\n\
Review: choose --evidence DIR, then review evidence help or review evidence trx FILE.\n\
Compare: compare help explains separate route previews, grants, runs and Stop.\n\
         compare local lists installed Ollama models. Use compare local NAME MODEL\n\
         to bind one model without granting permission to run it.\n\
         compare warm MODEL loads one model without sending your draft.\n\
         Wait for status to report exit 0 before loading the next model.\n\
Entries (opt in with --entries DIR): work new ID GOAL | OBLIGATION,\n\
          investigate new ID TEXT, work list, investigate list,\n\
          work open ID, investigate open ID, back,\n\
          promote SOURCE ID GOAL | OBLIGATION, confirm, cancel\n\
Promotion previews are memory-only. Only confirm saves linked proposed work.\n\
Review assignment: review assign ID BASELINE REPORT, then work open ID and review assignment.\n\
With --entries, use intent help, inquiry help, suggest help, context help, notebook help, disposition help and review runs [ID].\n\
Notebook: new ENTRY, line TEXT, save, list ENTRY, open ENTRY REV, branch ENTRY REV,\n\
          show. Use notebook prepare to copy a saved revision to the compare draft.\n\
Comparison history records attempt metadata only. It never restores a grant.\n\
Drafts are memory-only and never run until you enter `run`. Jobs execute a\n\
local program directly in the workspace. `stop` ends only the direct child.\n\
Quotes group arguments, including empty arguments. Backslash escapes quotes,\n\
backslash, and unquoted whitespace; other Windows path backslashes stay literal.\n\
Single quotes keep backslashes literal. No shell expansion or pipelines.\n\
An initial double backslash (UNC prefix) stays double, also in double quotes.\n\
Notes and entries directories must be separate; equal or nested roots refuse startup.\n\
Recursive scans skip .git, target, node_modules, artifacts, test-results,\n\
TestResults, graphify-out, and bin/obj beside .NET project files. `changes`\n\
compares bounded snapshots of the workspace; edits between polls can coalesce.\n\
Directories marked by store.lock are reserved for private state.\n\
Without --data, notes are saved to a fresh directory in the OS temp area.\n\
Keep secrets and sensitive text out of notes. Automatic redaction is limited.\n";

#[derive(Debug, Eq, PartialEq)]
struct Options {
    help: bool,
    workbench: bool,
    data: Option<PathBuf>,
    entries: Option<PathBuf>,
    evidence: Option<PathBuf>,
}

struct ActiveJob {
    process: Job,
    launch_command: String,
}

struct JobResult {
    launch_command: String,
    status: std::process::ExitStatus,
}

fn parse_options(args: impl IntoIterator<Item = OsString>) -> Result<Options, String> {
    let mut args = args.into_iter();
    let mut options = Options {
        help: false,
        workbench: false,
        data: None,
        entries: None,
        evidence: None,
    };
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--help" | "-h") => options.help = true,
            Some("--workbench") => options.workbench = true,
            Some("--data" | "--entries" | "--evidence") => {
                let option = arg.to_string_lossy();
                let Some(path) = args.next() else {
                    return Err(format!("{option} requires a directory"));
                };
                if path.is_empty() {
                    return Err(format!("{option} requires a non-empty directory"));
                }
                let slot = match option.as_ref() {
                    "--entries" => &mut options.entries,
                    "--evidence" => &mut options.evidence,
                    _ => &mut options.data,
                };
                if slot.replace(PathBuf::from(path)).is_some() {
                    return Err(format!("provide {option} only once"));
                }
            }
            _ => return Err("unsupported argument".into()),
        }
    }
    Ok(options)
}

fn fresh_data_dir() -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    env::temp_dir().join(format!("aide-cli-{}-{stamp}", std::process::id()))
}

fn main() -> ExitCode {
    match parse_options(env::args_os().skip(1)) {
        Ok(options) if options.help => {
            print!("{HELP}");
            ExitCode::SUCCESS
        }
        Ok(options) => {
            let workspace = match env::current_dir() {
                Ok(path) => path,
                Err(error) => {
                    eprintln!("aide-cli: cannot read current directory: {error}");
                    return ExitCode::FAILURE;
                }
            };
            if !options.workbench {
                let status = match terminal::inline(&workspace) {
                    Ok(status) => status,
                    Err(error) => {
                        eprintln!("aide-cli: could not start pwsh -NoProfile: {error}");
                        return ExitCode::FAILURE;
                    }
                };
                eprintln!(
                    "aide-cli: initial PowerShell session exited with {status}; entering workbench"
                );
            }
            let data_dir = options.data.unwrap_or_else(fresh_data_dir);
            match run_workbench(
                &workspace,
                &data_dir,
                options.entries.as_deref(),
                options.evidence.as_deref(),
            ) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("aide-cli: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        Err(error) => {
            eprintln!("aide-cli: {error}\n{HELP}");
            ExitCode::from(2)
        }
    }
}

fn run_workbench(
    workspace: &Path,
    data_dir: &Path,
    entries_dir: Option<&Path>,
    evidence_dir: Option<&Path>,
) -> io::Result<()> {
    if let Some(entries_dir) = entries_dir {
        let notes = resolve_storage_root(workspace, data_dir)?;
        let entries = resolve_storage_root(workspace, entries_dir)?;
        if storage_contains(&notes, &entries)? || storage_contains(&entries, &notes)? {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "STORAGE_ROOT_OVERLAP: --data and --entries must be separate, non-nested directories; neither store was opened",
            ));
        }
    }
    let mut entries = match entries_dir.map(|dir| EntryStore::open(dir, workspace)) {
        Some(Ok(entries)) => Some(entries),
        Some(Err(error)) => {
            eprintln!(
                "Entries unavailable: {}. Entries disabled; local files, shell and notes remain available.",
                escape_terminal_controls(&error.to_string())
            );
            None
        }
        None => None,
    };
    let mut store = Store::open(data_dir)?;
    let mut monitor = start_monitor(workspace);
    let mut clients = clients::Clients::new(workspace);
    let mut last_notice = None;
    let mut watcher = match Watcher::new(workspace) {
        Ok(watcher) => Some(watcher),
        Err(error) => {
            eprintln!("Watcher unavailable; other workbench commands remain available: {error}");
            None
        }
    };
    let mut job: Option<ActiveJob> = None;
    let mut draft: Option<String> = None;
    let mut job_results: Vec<JobResult> = Vec::new();
    let mut navigation: Vec<(EntryKind, u64)> = Vec::new();
    let mut promotion: Option<PendingPromotion> = None;
    let mut profiles = profiles::Profiles::new();
    let mut collaboration = collaboration::Collaboration::new(workspace);
    let mut suggestions = source_inspector::suggestions::Suggestions::default();
    let mut inspector = source_inspector::Inspector::new(workspace);
    let mut comparison = comparison::Comparison::new(workspace);
    let mut context = active_context::Context::new();
    let mut retention = retention::Retention::new();
    let mut terminal = terminal::Terminal::default();
    let mut notebook = notebook::Notebook::new();
    let mut disposition = disposition::Disposition::new();
    let mut history_failed = match &entries {
        Some(store) => match comparison.attach_history(store.history()) {
            Ok(()) => false,
            Err(error) => {
                eprintln!(
                    "Comparison history unavailable: {}",
                    escape_terminal_controls(&error.to_string())
                );
                true
            }
        },
        None => entries_dir.is_some(),
    };
    let mut review = evidence_dir.map(|dir| review_artifacts::Review::open(workspace, dir));
    let mut views = views::Views::new(
        workspace,
        matches!(review, Some(Ok(_))),
        entries.is_some(),
        &store,
    );

    println!("AI-DE local workbench — {}", workspace.display());
    println!("Data: {} | type `help` for commands", data_dir.display());
    loop {
        if !history_failed && let Err(error) = comparison.sync_history() {
            history_failed = true;
            eprintln!(
                "History write failed: {}. Reopen before another send.",
                escape_terminal_controls(&error.to_string())
            );
        }
        print!("{}", views.current().prompt());
        io::stdout().flush()?;
        let mut line = String::new();
        if io::stdin().read_line(&mut line)? == 0 {
            observe_job(&mut job, &mut job_results)?;
            if let Some(active) = job.as_mut() {
                match active.process.stop() {
                    Ok(status) => {
                        println!(
                            "Input closed. Stop requested; direct child exit observed: {status}"
                        );
                        job_results.push(JobResult {
                            launch_command: active.launch_command.clone(),
                            status,
                        });
                    }
                    Err(error) => {
                        return Err(io::Error::new(
                            error.kind(),
                            format!("input closed while stopping the local job: {error}"),
                        ));
                    }
                }
            }
            break;
        }
        let line = line.trim_end_matches(['\r', '\n']).trim_start();
        if line.is_empty() {
            continue;
        }
        let (verb, rest) = split_once_word(line);
        let from_view = verb == ".";
        let verb = if from_view && views.current() == views::View::Notebook {
            "notebook"
        } else {
            verb
        };
        // No worker thread writes to the terminal or executes a draft. Poll
        // before handling the next command so stale approvals cannot cross it.
        if monitor.is_none() {
            inspector.mark_stale();
        }
        if let Some(notice) = monitor.as_mut().and_then(|monitor| monitor.poll()) {
            inspector.invalidate(&notice);
            comparison.invalidate_context(|file| notice.stale() || notice.affected(file));
            let summary = escape_terminal_controls(&notice.summary());
            println!("Workspace update: {summary}");
            last_notice = Some(summary);
        }
        match verb {
            "help" => print!("{HELP}"),
            "workspace" => println!("{}", workspace.display()),
            "mcp" | "daemon" => render_tool(verb, |out| clients.handle(verb, rest, out)),
            "watch" => match rest.trim() {
                "" | "status" => {
                    println!(
                        "Monitor: {}",
                        if monitor.as_ref().is_some_and(monitor::Monitor::subscribed) {
                            "running"
                        } else {
                            "unavailable"
                        }
                    );
                    if let Some(last) = &last_notice {
                        println!("Last notice: {last}");
                    }
                }
                "restart" => {
                    if let Some(new) = start_monitor(workspace) {
                        monitor = Some(new);
                        inspector.mark_stale();
                        comparison.invalidate_context(|_| true);
                        last_notice = None;
                        println!(
                            "Monitor restarted. Refresh retained views and prepare file-based comparisons again."
                        );
                    }
                }
                _ => println!("Usage: watch status|restart"),
            },
            "suggest" => match &entries {
                None => println!("Suggestions require --entries DIR."),
                Some(_) => render_tool("Suggest", |out| {
                    if let Some(text) = suggestions.handle(&inspector, rest, out)? {
                        let before = notebook.prepared_origin();
                        notebook.insert_suggestion(&text, out)?;
                        if let Some(origin) = before {
                            comparison.invalidate_revision(origin);
                        }
                    }
                    Ok(())
                }),
            },
            "intent" => match &entries {
                Some(store) => {
                    let before = notebook.prepared_origin();
                    let visible = render_tool_to(
                        "Intent",
                        |out| {
                            if rest.trim() == "prepare"
                                && let Some((EntryKind::Work, id)) = navigation.last().copied()
                                && let Some(link) =
                                    store.get(id).and_then(|e| e.assignment.as_ref())
                            {
                                let r = review.as_mut().and_then(|r| r.as_mut().ok()).ok_or_else(
                                    || io::Error::other("ASSIGNMENT_EVIDENCE_UNAVAILABLE"),
                                )?;
                                disposition::checked_basis(store, r, id, &link.baseline)?;
                            }
                            intent::handle(
                                store,
                                navigation.last().copied(),
                                &mut notebook,
                                &mut comparison,
                                rest,
                                out,
                            )
                        },
                        &mut io::stdout(),
                    );
                    if !visible && split_once_word(rest).0 == "prepare" {
                        comparison.disclosure_failed();
                    }
                    if let Some(origin) = before
                        && notebook.prepared_origin() != before
                    {
                        comparison.invalidate_revision(origin);
                    }
                }
                None => println!("Work preparation requires --entries DIR."),
            },
            "inquiry" => match &entries {
                Some(store) => render_tool("Inquiry", |out| {
                    inquiry::handle(store, navigation.last().copied(), rest, out)
                }),
                None => println!("Inquiry requires --entries DIR."),
            },
            "review" if matches!(split_once_word(rest).0, "assign" | "assignment") => {
                match &mut entries {
                    Some(store) => render_tool("Review assignment", |out| {
                        assignments::handle(
                            store,
                            navigation.last().copied(),
                            review.as_mut().and_then(|r| r.as_mut().ok()),
                            rest,
                            out,
                        )
                    }),
                    None => println!("Review assignments require --entries DIR."),
                }
            }
            "context" => match &entries {
                None => println!("Context requires --entries DIR."),
                Some(store) => render_tool("Context", |out| {
                    let work = navigation
                        .last()
                        .and_then(|(kind, id)| (*kind == EntryKind::Work).then_some(*id));
                    if work.is_none() && rest.trim() == "show" {
                        return writeln!(out, "Open a work item first with work open ID.");
                    }
                    context.handle(
                        store,
                        work,
                        review.as_mut().and_then(|r| r.as_mut().ok()),
                        rest,
                        out,
                    )
                }),
            },
            "notebook" => match &entries {
                None => {
                    println!("Notebook unavailable. Open a workspace history with --entries DIR.")
                }
                Some(_) if split_once_word(rest).0 == "prepare" => {
                    match notebook.selection(split_once_word(rest).1) {
                        Ok((text, range)) => render_tool("Compare", |out| {
                            let origin = notebook
                                .prepared_origin()
                                .ok_or_else(|| io::Error::other("No saved revision"))?;
                            comparison.prepare_revision(origin, range, &text, out)
                        }),
                        Err(error) => {
                            comparison.disclosure_failed();
                            eprintln!("Notebook: {}", escape_terminal_controls(&error.to_string()))
                        }
                    }
                }
                Some(store) => {
                    if !render_tool_to(
                        "Notebook",
                        |out| {
                            let before = notebook.prepared_origin();
                            let result = notebook.handle(store, rest, out);
                            if let Some(origin) = before
                                && notebook.prepared_origin() != before
                                && split_once_word(rest).0 != "open"
                            {
                                comparison.invalidate_revision(origin);
                            }
                            result
                        },
                        &mut views.output(from_view && views::notebook_read(rest)),
                    ) {
                        notebook.discard_preview();
                    }
                }
            },
            "disposition" => match &entries {
                None => {
                    println!("Dispositions require a workspace history. Open with --entries DIR.")
                }
                Some(store) => {
                    let displayed = render_tool_to(
                        "Disposition",
                        |out| {
                            disposition.handle(
                                store,
                                review.as_mut().and_then(|r| r.as_mut().ok()),
                                rest,
                                out,
                            )
                        },
                        &mut io::stdout(),
                    );
                    if !displayed {
                        disposition.clear_pending();
                    }
                }
            },
            "compare" if history_failed && matches!(split_once_word(rest).0, "grant" | "run") => {
                println!(
                    "Comparison send disabled. Reopen the requested history before granting a route."
                );
            }
            "review" if split_once_word(rest).0 == "runs" => {
                let (_, id) = split_once_word(rest);
                render_tool("Review runs", |out| {
                    comparison.handle(&format!("history {id}"), out)
                });
            }
            "view" => {
                if let Err(error) = views.handle(rest, &mut store) {
                    eprintln!(
                        "View change failed: {}",
                        escape_terminal_controls(&error.to_string())
                    );
                }
            }
            "." => {
                let Some(args) = views.scoped_args(rest) else {
                    continue;
                };
                let mut output = views.output(true);
                match views.current() {
                    views::View::Source => {
                        render_tool_to(
                            "Understand",
                            |out| inspector.handle(&args, out),
                            &mut output,
                        );
                    }
                    views::View::Review => {
                        if let Some(Ok(reader)) = &mut review {
                            render_tool_to("Review", |out| reader.handle(&args, out), &mut output);
                        }
                    }
                    views::View::Execution => {
                        if !render_tool_to(
                            "Compare",
                            |out| comparison.handle(&args, out),
                            &mut output,
                        ) {
                            comparison.disclosure_failed();
                        }
                    }
                    views::View::Checklist => {
                        render_tool_to(
                            "Checklist",
                            |out| {
                                views::checklist(
                                    entries.as_ref(),
                                    navigation.last().copied(),
                                    &args,
                                    out,
                                )
                            },
                            &mut output,
                        );
                    }
                    views::View::Factory | views::View::Notebook => {}
                }
            }
            "profiles" => render_tool("Profiles", |out| profiles.handle(rest, out)),
            "coord" => render_tool("Coordination", |out| collaboration.handle(rest, out)),
            "retention" => render_tool("Retention", |out| {
                retention.handle(entries.as_ref(), rest, out)
            }),
            "terminal" => render_tool("Terminal", |out| terminal.handle(workspace, rest, out)),
            "shell" => match terminal::inline(&workspace) {
                Ok(status) => println!(
                    "PowerShell returned with {status}; the Factory draft is still available."
                ),
                Err(error) => eprintln!("Could not start pwsh -NoProfile: {error}"),
            },
            "files" => match safe_relative(rest.trim(), true) {
                Ok(path) => match validate_relative_path(workspace, &path)
                    .map_err(|message| io::Error::new(io::ErrorKind::InvalidInput, message))
                    .and_then(|path| list_files(&path))
                {
                    Ok((paths, truncated)) => {
                        if paths.is_empty() {
                            println!("No files found.");
                        }
                        for path in paths {
                            println!("{}", path.display());
                        }
                        println!(
                            "File scan bounds: depth {MAX_DEPTH}, {MAX_FILES} files, {MAX_ENTRIES} entries.{}",
                            if truncated {
                                " Listing truncated at a bound."
                            } else {
                                ""
                            }
                        );
                    }
                    Err(error) => eprintln!("Files failed: {error}"),
                },
                Err(error) => eprintln!("Files refused: {error}"),
            },
            "compare" if split_once_word(rest).0 == "warm" => {
                observe_job(&mut job, &mut job_results)?;
                if job.is_some() {
                    println!("A local job is running. Use status or stop first.");
                    continue;
                }
                let name = split_once_word(rest).1.trim();
                match local_models::warm(name).and_then(|mut command| {
                    Job::spawn_captured(&mut command)
                        .map_err(|_| io::Error::other("Cannot start the local model adapter."))
                }) {
                    Ok(process) => {
                        job = Some(ActiveJob {
                            process,
                            launch_command: format!("compare warm {name}"),
                        });
                        println!("Loading local model. No draft sent. Use status or stop.");
                    }
                    Err(error) => eprintln!(
                        "Load refused: {}",
                        escape_terminal_controls(&error.to_string())
                    ),
                }
            }
            "compare" if split_once_word(rest).0 == "local" => {
                let (_, args) = split_once_word(rest);
                render_tool("Local models", |out| {
                    local_models::handle(&mut comparison, args, out)
                });
            }
            "compare" => {
                if matches!(split_once_word(rest).0, "grant" | "run") {
                    comparison.revalidate_origins(|entry, rev| {
                        entries.as_ref().is_some_and(|s| {
                            notebook::Notebook::current(s, entry, rev)
                                && s.get(entry).is_some_and(|e| {
                                    e.assignment.as_ref().is_none_or(|link| {
                                        review.as_mut().and_then(|r| r.as_mut().ok()).is_some_and(
                                            |reader| {
                                                disposition::checked_basis(
                                                    s,
                                                    reader,
                                                    entry,
                                                    &link.baseline,
                                                )
                                                .is_ok()
                                            },
                                        )
                                    })
                                })
                        })
                    });
                }
                if !render_tool_to(
                    "Compare",
                    |out| comparison.handle(rest, out),
                    &mut io::stdout(),
                ) {
                    comparison.disclosure_failed();
                }
            }
            "review" if split_once_word(rest).0 == "evidence" => {
                let (_, args) = split_once_word(rest);
                match &mut review {
                    Some(Ok(reader)) => render_tool("Review", |out| reader.handle(args, out)),
                    Some(Err(error)) => eprintln!(
                        "Evidence unavailable: {}",
                        escape_terminal_controls(&error.to_string())
                    ),
                    None => println!("Enable evidence reading with --evidence DIR."),
                }
            }
            "understand"
                if matches!(
                    split_once_word(rest).0,
                    "inspect" | "edges" | "graph" | "source" | "refresh" | "help"
                ) =>
            {
                render_tool("Understand", |out| inspector.handle(rest, out));
            }
            "search" | "understand" => {
                let (query, path) = split_once_word(rest.trim());
                if query.is_empty() {
                    println!("Usage: {verb} <TEXT> [PATH]");
                    continue;
                }
                match safe_relative(path.trim(), true)
                    .and_then(|relative| validate_relative_path(workspace, &relative))
                {
                    Ok(root) => match search_source(&root, query) {
                        Ok((matches, truncated)) => {
                            for (path, line, text) in &matches {
                                println!("{}:{line}: {text}", path.display());
                            }
                            println!(
                                "{} match(es); scan bounds: depth {MAX_DEPTH}, {MAX_FILES} files, {MAX_ENTRIES} entries, {MAX_FILE_BYTES} bytes per file, {MAX_MATCHES} results.{}",
                                matches.len(),
                                if truncated {
                                    " Results may be truncated."
                                } else {
                                    ""
                                }
                            );
                        }
                        Err(error) => eprintln!("Understand failed: {error}"),
                    },
                    Err(error) => eprintln!("Understand refused: {error}"),
                }
            }
            "draft" => {
                match command_line::parse(rest) {
                    Ok(argv)
                        if aide_core::privacy::contains_sensitive(rest.as_bytes())
                            || aide_core::privacy::contains_sensitive_arguments(&argv) =>
                    {
                        draft = None;
                        println!("Draft refused: sensitive arguments. Previous draft cleared.");
                    }
                    Ok(_) => {
                        draft = Some(rest.to_owned());
                        println!(
                            "Draft saved in memory. It has not run. Enter `preview` to inspect it."
                        );
                    }
                    Err(error) => {
                        // An invalid replacement must never leave an older command runnable.
                        draft = None;
                        println!(
                            "Draft refused: {error}. Previous draft cleared. Usage: draft <PROGRAM [ARG ...]>"
                        );
                    }
                }
            }
            "preview" => match draft.as_deref() {
                Some(text) => match command_line::parse(text) {
                    Ok(argv) => println!(
                        "Factory draft (not executed):\n  {}\nargv: {argv:?}\nEnter `run` to start this local program.",
                        escape_terminal_controls(text)
                    ),
                    Err(error) => println!("Preview refused: {error}"),
                },
                None => println!("No Factory draft. Use `draft <PROGRAM [ARG ...]>` first."),
            },
            "run" => {
                observe_job(&mut job, &mut job_results)?;
                if job.is_some() {
                    println!("A job is already running. Use `status` or `stop`.");
                    continue;
                }
                let Some(text) = draft.as_deref() else {
                    println!("No draft to run. Use `draft` and `preview` first.");
                    continue;
                };
                let argv = match command_line::parse(text) {
                    Ok(argv) => argv,
                    Err(error) => {
                        println!("Run refused: {error}");
                        continue;
                    }
                };
                let mut command = Command::new(&argv[0]);
                command
                    .args(&argv[1..])
                    .current_dir(workspace)
                    .stdin(Stdio::null());
                match Job::spawn_protected(&mut command) {
                    Ok(started) => {
                        job = Some(ActiveJob {
                            process: started,
                            launch_command: text.to_owned(),
                        });
                        println!("Started local job. Use `status` to observe its actual exit.");
                    }
                    Err(error) => eprintln!("Job start failed: {error}"),
                }
            }
            "status" => match observe_job(&mut job, &mut job_results) {
                Ok(Some(result)) => println!(
                    "Job exited: {} — {status}",
                    result.launch_command,
                    status = result.status
                ),
                Ok(None) if job.is_some() => println!(
                    "Job is running: {}",
                    job.as_ref()
                        .map(|active| active.launch_command.as_str())
                        .unwrap_or("unknown command")
                ),
                Ok(None) => println!("No job is running."),
                Err(error) => eprintln!("Job status failed: {error}"),
            },
            "stop" => match job.as_mut() {
                Some(active) => match active.process.poll() {
                    Ok(Some(status)) => {
                        println!("Job had already exited: {status}");
                        job_results.push(JobResult {
                            launch_command: active.launch_command.clone(),
                            status,
                        });
                        job = None;
                    }
                    Ok(None) => match active.process.stop() {
                        Ok(status) => {
                            println!("Stop requested; direct child exit observed: {status}");
                            job_results.push(JobResult {
                                launch_command: active.launch_command.clone(),
                                status,
                            });
                            job = None;
                        }
                        Err(error) => eprintln!("Stop outcome uncertain: {error}"),
                    },
                    Err(error) => {
                        eprintln!("Stop outcome uncertain; could not poll the child first: {error}")
                    }
                },
                None => println!("No running job."),
            },
            "changes" => match watcher.as_mut() {
                Some(watcher) => match watcher.changes() {
                    Ok(paths) if paths.is_empty() => {
                        println!("No changes since the last snapshot.")
                    }
                    Ok(paths) => {
                        for path in paths {
                            println!("{}", path.display());
                        }
                    }
                    Err(error) => eprintln!("Change scan failed: {error}"),
                },
                None => println!("Watcher is unavailable for this workspace."),
            },
            "note" => {
                let text = redact_secrets(rest.trim());
                if text.is_empty() {
                    println!("Usage: note <TEXT>");
                    continue;
                }
                let id = format!("note-{}", unique_stamp());
                match store.append(&id, &text) {
                    Ok(()) => println!(
                        "Saved note {id}. Recognizable credential assignments were filtered; inspect the saved text."
                    ),
                    Err(error) => eprintln!("Note save failed: {error}"),
                }
            }
            "restore" => print_notes(store.records()),
            "work" | "investigate" | "back" | "promote" | "confirm" | "cancel" => {
                match entries.as_mut() {
                    Some(entries) => {
                        let previous = navigation.len();
                        entry_command(entries, &mut navigation, &mut promotion, verb, rest);
                        if navigation.len() != previous {
                            if let Some(&(EntryKind::Work, work)) = navigation.last() {
                                render_tool("Context", |out| {
                                    context.handle(
                                        entries,
                                        Some(work),
                                        review.as_mut().and_then(|r| r.as_mut().ok()),
                                        "show",
                                        out,
                                    )
                                });
                            }
                        }
                    }
                    None => println!(
                        "Entries disabled. Restart with --entries DIR to save work and investigations."
                    ),
                }
            }
            "review" => {
                match observe_job(&mut job, &mut job_results) {
                    Ok(Some(result)) => println!(
                        "Observed job exit: {} — {}",
                        result.launch_command, result.status
                    ),
                    Ok(None) => {}
                    Err(error) => eprintln!("Could not read current job result: {error}"),
                }
                if let Some(result) = job_results.last() {
                    println!(
                        "Latest observed job: {} — actual exit {}",
                        result.launch_command, result.status
                    );
                } else {
                    println!("No local job exit has been observed.");
                }
                if let Some(active) = job.as_ref() {
                    println!("Current local job is running: {}", active.launch_command);
                }
                println!("Saved work notes:");
                print_notes(store.records());
            }
            "quit" | "exit" => {
                observe_job(&mut job, &mut job_results)?;
                if job.is_some() {
                    println!(
                        "A job is still running. Enter `stop` and wait for its exit before leaving."
                    );
                } else {
                    break;
                }
            }
            _ => println!("Unknown command. Type `help`."),
        }
    }
    if !history_failed {
        comparison.sync_history()?;
    }
    Ok(())
}

// Resolve aliases before comparing, without creating a directory or opening a store.
// A missing suffix is normalized only after resolving its nearest existing ancestor,
// so a junction in that ancestor cannot be hidden by a lexical path comparison.
fn resolve_storage_root(workspace: &Path, path: &Path) -> io::Result<PathBuf> {
    let mut ancestor = workspace.join(path);
    let mut suffix = Vec::new();
    let mut resolved = loop {
        match ancestor.canonicalize() {
            Ok(resolved) => break resolved,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                match ancestor.components().next_back() {
                    Some(Component::Normal(part)) => suffix.push(part.to_os_string()),
                    Some(Component::ParentDir) => suffix.push(OsString::from("..")),
                    Some(Component::CurDir) => suffix.push(OsString::from(".")),
                    _ => return Err(error),
                }
                if !ancestor.pop() {
                    return Err(error);
                }
            }
            Err(error) => return Err(error),
        }
    };
    for part in suffix.into_iter().rev() {
        if part == ".." {
            resolved.pop();
        } else if part != "." {
            resolved.push(part);
        }
    }
    Ok(resolved)
}

fn storage_contains(parent: &Path, child: &Path) -> io::Result<bool> {
    let mut child = child.components();
    for part in parent.components() {
        let Some(next) = child.next() else {
            return Ok(false);
        };
        if !storage_component_eq(part.as_os_str(), next.as_os_str())? {
            return Ok(false);
        }
    }
    Ok(true)
}

#[cfg(not(windows))]
fn storage_component_eq(left: &std::ffi::OsStr, right: &std::ffi::OsStr) -> io::Result<bool> {
    Ok(left == right)
}

#[cfg(windows)]
fn storage_component_eq(left: &std::ffi::OsStr, right: &std::ffi::OsStr) -> io::Result<bool> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CompareStringOrdinal(
            left: *const u16,
            left_len: i32,
            right: *const u16,
            right_len: i32,
            ignore_case: i32,
        ) -> i32;
    }
    let left: Vec<u16> = left.encode_wide().collect();
    let right: Vec<u16> = right.encode_wide().collect();
    let length = |len: usize| {
        i32::try_from(len)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "STORAGE_PATH_LENGTH"))
    };
    // SAFETY: both UTF-16 buffers remain live for the call, with checked lengths.
    match unsafe {
        CompareStringOrdinal(
            left.as_ptr(),
            length(left.len())?,
            right.as_ptr(),
            length(right.len())?,
            1,
        )
    } {
        0 => Err(io::Error::last_os_error()),
        result => Ok(result == 2), // CSTR_EQUAL, stringapiset.h / winnls.h.
    }
}

struct PendingPromotion {
    source: u64,
    id: u64,
    goal: String,
    obligation: String,
}

fn positive_id(text: &str) -> Result<u64, &'static str> {
    if text.is_empty() || !text.bytes().all(|ch| ch.is_ascii_digit()) {
        return Err("ENTRY_ID: use a positive integer");
    }
    text.parse::<u64>()
        .ok()
        .filter(|id| *id > 0)
        .ok_or("ENTRY_ID: use a positive integer within u64 range")
}

fn work_fields(text: &str) -> Result<(String, String), &'static str> {
    let (goal, obligation) = text
        .split_once('|')
        .ok_or("ENTRY_FIELDS: use GOAL | OBLIGATION")?;
    if goal.trim().is_empty() || obligation.trim().is_empty() {
        return Err("ENTRY_FIELDS: goal and obligation must both contain text");
    }
    Ok((redact_secrets(goal), redact_secrets(obligation)))
}

fn show_entry(entry: &Entry) {
    let kind = match entry.kind {
        EntryKind::Work => "work",
        EntryKind::Investigation => "investigation",
    };
    println!(
        "Active {kind} {}: {}",
        entry.id,
        escape_terminal_controls(&entry.text)
    );
    if let Some(obligation) = &entry.obligation {
        println!("Obligation: {}", escape_terminal_controls(obligation));
    }
    if let Some(source) = entry.origin {
        println!("Origin: investigation {source}");
    }
}

fn activate(
    entries: &EntryStore,
    navigation: &mut Vec<(EntryKind, u64)>,
    kind: EntryKind,
    id: u64,
) {
    if navigation.last() != Some(&(kind, id)) {
        navigation.push((kind, id));
    }
    if let Some(entry) = entries.get(id) {
        show_entry(entry);
    }
}

fn entry_command(
    entries: &mut EntryStore,
    navigation: &mut Vec<(EntryKind, u64)>,
    pending: &mut Option<PendingPromotion>,
    verb: &str,
    rest: &str,
) {
    let result: Result<(), String> = (|| {
        match verb {
            "work" | "investigate" => {
                let kind = if verb == "work" {
                    EntryKind::Work
                } else {
                    EntryKind::Investigation
                };
                let (action, rest) = split_once_word(rest);
                match action {
                    "new" => {
                        let (id, text) = split_once_word(rest);
                        let id = positive_id(id)?;
                        let (text, obligation) = if kind == EntryKind::Work {
                            let (goal, obligation) = work_fields(text)?;
                            (goal, Some(obligation))
                        } else {
                            if text.trim().is_empty() {
                                return Err("ENTRY_FIELDS: investigation requires text".into());
                            }
                            (redact_secrets(text), None)
                        };
                        entries
                            .save(id, kind, &text, obligation.as_deref())
                            .map_err(|e| e.to_string())?;
                        println!(
                            "Saved {verb} {id}. Recognizable credential assignments were filtered; inspect the saved text."
                        );
                    }
                    "list" if rest.trim().is_empty() => {
                        let mut count = 0;
                        for entry in entries.all().iter().filter(|entry| entry.kind == kind) {
                            println!(
                                "{verb} {}: {}",
                                entry.id,
                                escape_terminal_controls(&entry.text)
                            );
                            count += 1;
                        }
                        if count == 0 {
                            println!("No saved {verb} entries.");
                        }
                    }
                    "open" => {
                        let id = positive_id(rest.trim())?;
                        match entries.get(id) {
                            Some(entry) if entry.kind == kind => {
                                activate(entries, navigation, kind, id)
                            }
                            _ => println!("Entry {id} not found in {verb}. Use `{verb} list`."),
                        }
                    }
                    _ => {
                        return Err(format!(
                            "Usage: {verb} new ID {} | {verb} list | {verb} open ID",
                            if kind == EntryKind::Work {
                                "GOAL | OBLIGATION"
                            } else {
                                "TEXT"
                            }
                        ));
                    }
                }
            }
            "back" if rest.trim().is_empty() => {
                navigation.pop();
                match navigation.last().and_then(|(_, id)| entries.get(*id)) {
                    Some(entry) => show_entry(entry),
                    None => println!("No active entry. Use `work list` or `investigate list`."),
                }
            }
            "promote" => {
                // Clear before validating a replacement: a rejected new proposal is never
                // permission to confirm an older one the user no longer sees.
                if pending.take().is_some() {
                    println!("Previous promotion preview discarded.");
                }
                let (source, rest) = split_once_word(rest);
                let (id, fields) = split_once_word(rest);
                let source = positive_id(source)?;
                let id = positive_id(id)?;
                let (goal, obligation) = work_fields(fields)?;
                if entries
                    .get(source)
                    .is_none_or(|entry| entry.kind != EntryKind::Investigation)
                {
                    return Err(
                        "ENTRY_SOURCE: select an existing investigation with `investigate list`"
                            .into(),
                    );
                }
                if id == source {
                    return Err("ENTRY_ID: proposed work must have a distinct identity".into());
                }
                println!(
                    "Promotion preview (not saved): investigation {source} -> proposed work {id}\nGoal: {}\nObligation: {}\nEnter `confirm` to save or `cancel` to discard.",
                    escape_terminal_controls(&goal),
                    escape_terminal_controls(&obligation)
                );
                *pending = Some(PendingPromotion {
                    source,
                    id,
                    goal,
                    obligation,
                });
            }
            "confirm" if rest.trim().is_empty() => match pending.as_ref() {
                Some(proposal) => {
                    entries
                        .promote(
                            proposal.source,
                            proposal.id,
                            &proposal.goal,
                            &proposal.obligation,
                        )
                        .map_err(|e| e.to_string())?;
                    let id = proposal.id;
                    println!("Proposed work {id} saved. Source investigation remains separate.");
                    *pending = None;
                    activate(entries, navigation, EntryKind::Work, id);
                }
                None => {
                    println!("No pending promotion. Use `promote SOURCE ID GOAL | OBLIGATION`.")
                }
            },
            "cancel" if rest.trim().is_empty() => {
                if pending.take().is_some() {
                    println!("Promotion cancelled. Nothing saved.");
                } else {
                    println!("No pending promotion.");
                }
            }
            _ => return Err(format!("Usage: {verb} (no arguments)")),
        }
        Ok(())
    })();
    if let Err(error) = result {
        println!(
            "Entry command refused: {}",
            escape_terminal_controls(&error)
        );
    }
}

fn start_monitor(root: &Path) -> Option<monitor::Monitor> {
    match monitor::Monitor::start(root) {
        Ok(monitor) => Some(monitor),
        Err(error) => {
            eprintln!(
                "Live updates unavailable: {}. Check changes manually or use watch restart.",
                escape_terminal_controls(&error.to_string())
            );
            None
        }
    }
}

fn render_tool(name: &str, run: impl FnOnce(&mut dyn Write) -> io::Result<()>) {
    render_tool_to(name, run, &mut io::stdout());
}

fn render_tool_to(
    name: &str,
    run: impl FnOnce(&mut dyn Write) -> io::Result<()>,
    terminal: &mut dyn Write,
) -> bool {
    let started = std::time::Instant::now();
    let mut bytes = Vec::new();
    let result = run(&mut bytes);
    let decoded = std::str::from_utf8(&bytes);
    let withheld = decoded.is_err() || aide_core::privacy::contains_sensitive(&bytes);
    let display = if withheld {
        aide_core::privacy::MARKER
    } else {
        decoded.expect("checked UTF-8")
    };
    let written = display
        .lines()
        .try_for_each(|line| writeln!(terminal, "{}", escape_terminal_controls(line)))
        .and_then(|()| terminal.flush());
    eprintln!(
        "event=tool name={name:?} elapsed_us={} bytes={} handler_returned_ok={}",
        started.elapsed().as_micros(),
        bytes.len(),
        result.is_ok()
    );
    if let Err(error) = &result {
        eprintln!(
            "{name} refused: {}",
            escape_terminal_controls(&error.to_string())
        );
    }
    if written.is_err() {
        eprintln!("{name} output unavailable.");
    }
    result.is_ok() && !withheld && written.is_ok()
}

fn split_once_word(text: &str) -> (&str, &str) {
    match text.find(char::is_whitespace) {
        Some(index) => (&text[..index], text[index..].trim_start()),
        None => (text, ""),
    }
}

fn safe_relative(text: &str, allow_empty: bool) -> Result<PathBuf, &'static str> {
    if text.is_empty() {
        return if allow_empty {
            Ok(PathBuf::new())
        } else {
            Err("path is empty")
        };
    }
    let path = Path::new(text);
    if path.is_absolute()
        || path
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err("use a workspace-relative path without `.` or `..` components");
    }
    Ok(path.to_path_buf())
}

fn validate_relative_path(workspace: &Path, relative: &Path) -> Result<PathBuf, &'static str> {
    aide_desktop::scan_scope::require_public_directory(workspace)
        .map_err(|_| "private state directory")?;
    let base = workspace
        .canonicalize()
        .map_err(|_| "workspace path cannot be resolved")?;
    let mut candidate = base.clone();
    for component in relative.components() {
        let Component::Normal(part) = component else {
            return Err("path is not workspace-relative");
        };
        candidate.push(part);
        let metadata = fs::symlink_metadata(&candidate)
            .map_err(|_| "path does not exist or cannot be inspected")?;
        if is_link_or_reparse(&metadata) {
            return Err("symlink or reparse-point paths are not followed");
        }
        if metadata.is_dir()
            && store::state_directory(&candidate).map_err(|_| "cannot check directory privacy")?
        {
            return Err("private state directory");
        }
    }
    let resolved = candidate
        .canonicalize()
        .map_err(|_| "path cannot be resolved")?;
    if !resolved.starts_with(&base) {
        return Err("path resolves outside the workspace");
    }
    Ok(resolved)
}

#[cfg(unix)]
fn is_link_or_reparse(metadata: &fs::Metadata) -> bool {
    metadata.file_type().is_symlink()
}

#[cfg(windows)]
fn is_link_or_reparse(metadata: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    metadata.file_type().is_symlink() || metadata.file_attributes() & 0x400 != 0
}

#[cfg(not(any(unix, windows)))]
fn is_link_or_reparse(metadata: &fs::Metadata) -> bool {
    metadata.file_type().is_symlink()
}

fn list_files(root: &Path) -> io::Result<(Vec<PathBuf>, bool)> {
    let mut found = Vec::new();
    let mut visited = 0;
    let mut truncated = false;
    walk_files(root, root, 0, &mut found, &mut visited, &mut truncated)?;
    found.sort();
    Ok((found, truncated))
}

fn walk_files(
    root: &Path,
    current: &Path,
    depth: usize,
    found: &mut Vec<PathBuf>,
    visited: &mut usize,
    truncated: &mut bool,
) -> io::Result<()> {
    if depth > MAX_DEPTH || found.len() >= MAX_FILES || *visited >= MAX_ENTRIES {
        *truncated = true;
        return Ok(());
    }
    if store::state_directory(current)? {
        return Ok(());
    }
    let remaining = MAX_ENTRIES.saturating_sub(*visited);
    let mut entries = fs::read_dir(current)?
        .take(remaining + 1)
        .collect::<Result<Vec<_>, _>>()?;
    if entries.len() > remaining {
        *truncated = true;
        entries.truncate(remaining);
    }
    entries.sort_by_key(|entry| entry.file_name());
    let dotnet_project = has_dotnet_project(&entries)?;
    for entry in entries {
        if found.len() >= MAX_FILES {
            break;
        }
        let name = entry.file_name();
        *visited += 1;
        if name.eq_ignore_ascii_case(".git") {
            continue;
        }
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path)?;
        if is_link_or_reparse(&metadata) {
            continue;
        }
        let file_type = metadata.file_type();
        if file_type.is_dir() {
            if !excluded_directory(&name, dotnet_project) {
                walk_files(root, &path, depth + 1, found, visited, truncated)?;
            }
        } else if file_type.is_file() {
            found.push(path.strip_prefix(root).unwrap_or(&path).to_path_buf());
        }
    }
    if found.len() >= MAX_FILES || *visited >= MAX_ENTRIES {
        *truncated = true;
    }
    Ok(())
}

fn search_source(root: &Path, query: &str) -> io::Result<(Vec<SourceMatch>, bool)> {
    let mut matches = Vec::new();
    let (files, mut truncated) = list_files(root)?;
    for relative in files {
        if matches.len() >= MAX_MATCHES {
            truncated = true;
            break;
        }
        let path = root.join(&relative);
        let metadata = fs::symlink_metadata(&path)?;
        if is_link_or_reparse(&metadata) || metadata.len() > MAX_FILE_BYTES {
            truncated = true;
            continue;
        }
        let mut file = File::open(&path)?;
        let mut bytes = Vec::with_capacity(metadata.len().min(MAX_FILE_BYTES) as usize);
        Read::by_ref(&mut file)
            .take(MAX_FILE_BYTES + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_FILE_BYTES {
            truncated = true;
            continue;
        }
        if bytes.contains(&0) || aide_core::privacy::contains_sensitive(&bytes) {
            continue;
        }
        let source = String::from_utf8_lossy(&bytes);
        for (index, line) in source.lines().enumerate() {
            if line.contains(query) {
                matches.push((
                    relative.clone(),
                    index + 1,
                    escape_terminal_controls(&line.chars().take(240).collect::<String>()),
                ));
                if matches.len() >= MAX_MATCHES {
                    truncated = true;
                    break;
                }
            }
        }
    }
    Ok((matches, truncated))
}

fn escape_terminal_controls(text: &str) -> String {
    aide_core::privacy::safe_text(text)
        .chars()
        .flat_map(|ch| {
            if ch.is_control() {
                ch.escape_default().collect::<Vec<_>>()
            } else {
                vec![ch]
            }
        })
        .collect()
}

fn observe_job(
    job: &mut Option<ActiveJob>,
    results: &mut Vec<JobResult>,
) -> io::Result<Option<JobResult>> {
    let Some(active) = job.as_mut() else {
        return Ok(None);
    };
    match active.process.poll()? {
        Some(status) => {
            let result = JobResult {
                launch_command: active.launch_command.clone(),
                status,
            };
            results.push(JobResult {
                launch_command: result.launch_command.clone(),
                status: result.status,
            });
            *job = None;
            Ok(Some(result))
        }
        None => Ok(None),
    }
}

fn print_notes(records: &[(String, String)]) {
    let notes: Vec<_> = records
        .iter()
        .filter(|(id, _)| id.starts_with("note-"))
        .collect();
    if notes.is_empty() {
        println!("No saved work notes.");
        return;
    }
    for (id, text) in notes {
        println!(
            "{}: {}",
            escape_terminal_controls(id),
            escape_terminal_controls(text)
        );
    }
}

fn unique_stamp() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0)
}

fn redact_secrets(text: &str) -> String {
    let fallback = aide_core::privacy::MARKER;
    if text.len() > 128 * 1024 {
        return fallback.into();
    }
    if text.contains(['"', '\'']) && aide_core::privacy::contains_sensitive(text.as_bytes()) {
        return fallback.into();
    }
    let mut output = Vec::new();
    let words: Vec<_> = text.split_whitespace().collect();
    let mut index = 0;
    while index < words.len() {
        let word = words[index];
        let lower = word.to_ascii_lowercase();
        if lower == "bearer" {
            output.push("[REDACTED]".to_owned());
            index += 1;
            if index < words.len() {
                output.push("[REDACTED]".to_owned());
                index += 1;
            }
            continue;
        }
        if let Some((key, value)) = lower.split_once('=')
            && is_secret_key(key)
        {
            output.push("[REDACTED]".to_owned());
            index += 1;
            if value.is_empty() && index < words.len() {
                index += 1;
            }
            continue;
        }
        if is_secret_key(&lower) && index + 1 < words.len() {
            let next = words[index + 1];
            if next == "=" {
                output.push("[REDACTED]".to_owned());
                index += 2;
                if index < words.len() {
                    index += 1;
                }
                continue;
            }
            if let Some(value) = next.strip_prefix('=') {
                output.push("[REDACTED]".to_owned());
                index += 2;
                if value.is_empty() && index < words.len() {
                    index += 1;
                }
                continue;
            }
        }
        output.push(word.to_owned());
        index += 1;
    }
    let Ok((display, _)) = aide_core::privacy::redact_v1(&output.join(" ")) else {
        return fallback.into();
    };
    if aide_core::privacy::contains_sensitive(display.as_bytes()) {
        fallback.into()
    } else {
        display
    }
}

fn is_secret_key(key: &str) -> bool {
    let key = key.trim_matches(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_' && ch != '-');
    matches!(
        key,
        "token" | "access_token" | "password" | "secret" | "client_secret" | "api_key" | "apikey"
    ) || [
        "_token",
        "-token",
        "_secret",
        "-secret",
        "_password",
        "-password",
        "_api_key",
        "-api_key",
        "_apikey",
        "-apikey",
    ]
    .iter()
    .any(|suffix| key.ends_with(suffix))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_and_workbench_arguments_are_accepted_and_unknown_arguments_fail() {
        let parsed =
            parse_options(["--help", "--workbench", "--data", "notes"].map(OsString::from))
                .unwrap();
        assert!(parsed.help);
        assert!(parsed.workbench);
        assert_eq!(parsed.data, Some(PathBuf::from("notes")));
        assert!(parse_options(["--magic"].map(OsString::from)).is_err());
        assert!(parse_options(["--data"].map(OsString::from)).is_err());
        assert!(parse_options(["--entries"].map(OsString::from)).is_err());
        assert!(parse_options(["--entries", ""].map(OsString::from)).is_err());
        assert_eq!(
            parse_options(["--entries", "work history λ"].map(OsString::from))
                .unwrap()
                .entries,
            Some(PathBuf::from("work history λ"))
        );
    }

    #[test]
    fn entry_ids_and_work_fields_enforce_the_pinned_boundary() {
        for id in ["", "0", "-1", "+1", "1 2", "18446744073709551616", "λ"] {
            assert!(positive_id(id).is_err(), "{id:?}");
        }
        assert_eq!(positive_id("18446744073709551615"), Ok(u64::MAX));
        assert_eq!(positive_id("1"), Ok(1));
        for fields in ["", "Goal", "Goal | ", " | Proof"] {
            assert!(work_fields(fields).is_err());
        }
        assert_eq!(
            work_fields("Goal token=sentinel_GOAL | Proof Bearer sentinel_OBLIGATION").unwrap(),
            (
                "Goal [REDACTED]".into(),
                "Proof [REDACTED] [REDACTED]".into()
            )
        );
    }

    #[test]
    fn source_paths_cannot_escape_the_workspace() {
        assert_eq!(
            safe_relative("src/main.rs", true).unwrap(),
            PathBuf::from("src/main.rs")
        );
        assert!(safe_relative("../private", true).is_err());
        assert!(safe_relative("C:\\private", true).is_err());
    }

    #[test]
    fn explicit_paths_reject_symlinks_and_missing_components() {
        let root = std::env::temp_dir().join(format!("aide-cli-link-test-{}", unique_stamp()));
        fs::create_dir_all(root.join("inside")).unwrap();
        fs::write(root.join("inside/file.rs"), "safe").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(root.join("inside"), root.join("link")).unwrap();
        #[cfg(windows)]
        {
            let status = Command::new("cmd.exe")
                .args(["/d", "/c", "mklink", "/J"])
                .arg(root.join("link"))
                .arg(root.join("inside"))
                .status()
                .unwrap();
            assert!(
                status.success(),
                "could not create directory junction for the path refusal test"
            );
        }
        assert!(validate_relative_path(&root, Path::new("inside/file.rs")).is_ok());
        assert!(validate_relative_path(&root, Path::new("link/file.rs")).is_err());
        assert!(validate_relative_path(&root, Path::new("absent/file.rs")).is_err());
        let (files, _) = list_files(&root).unwrap();
        assert!(!files.iter().any(|path| path.starts_with("link")));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn notes_redact_common_secret_assignments_and_bearer_values() {
        let redacted = redact_secrets(
            "keep token=abc password=hunter2 Bearer abc token = sentinel_ONE password= sentinel_TWO API_KEY =sentinel_THREE GITHUB_TOKEN=sentinel_FOUR SERVICE_API_KEY = sentinel_FIVE DB_PASSWORD=sentinel_SIX SSH-PASSWORD=sentinel_SEVEN",
        );
        assert_eq!(
            redacted,
            "keep [REDACTED] [REDACTED] [REDACTED] [REDACTED] [REDACTED] [REDACTED] [REDACTED] [REDACTED] [REDACTED] [REDACTED] [REDACTED]"
        );
        assert!(!redacted.contains("abc"));
        assert!(!redacted.contains("hunter2"));
        assert!(!redacted.contains("sentinel_"));
    }

    #[test]
    fn command_split_keeps_the_user_text_after_the_command() {
        assert_eq!(
            split_once_word("note remember this"),
            ("note", "remember this")
        );
        assert_eq!(split_once_word("quit"), ("quit", ""));
    }

    #[test]
    fn listing_and_search_are_sorted_and_bounded_to_text_files() {
        let root = std::env::temp_dir().join(format!("aide-cli-test-{}", unique_stamp()));
        fs::create_dir_all(root.join("src/bin")).unwrap();
        fs::create_dir_all(root.join("dotnet/bin/Debug")).unwrap();
        fs::write(root.join("z.rs"), "alpha\nneedle\n").unwrap();
        fs::write(root.join("src/bin/a.rs"), "needle too\n").unwrap();
        fs::write(root.join("dotnet/Example.csproj"), "<Project/>").unwrap();
        fs::write(
            root.join("dotnet/bin/Debug/generated.cs"),
            "needle generated\n",
        )
        .unwrap();
        fs::write(root.join("binary"), [0, 1, 2]).unwrap();
        let (paths, truncated) = list_files(&root).unwrap();
        assert!(!truncated);
        assert_eq!(
            paths,
            ["binary", "dotnet/Example.csproj", "src/bin/a.rs", "z.rs"].map(PathBuf::from)
        );
        let (hits, truncated) = search_source(&root, "needle").unwrap();
        assert!(!truncated);
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].0, PathBuf::from("src/bin/a.rs"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn search_has_one_global_result_cap_and_reports_truncation() {
        let root = std::env::temp_dir().join(format!("aide-cli-results-test-{}", unique_stamp()));
        fs::create_dir_all(&root).unwrap();
        for index in 0..MAX_MATCHES + 5 {
            fs::write(root.join(format!("{index:03}.rs")), "one match\n").unwrap();
        }
        let (hits, truncated) = search_source(&root, "match").unwrap();
        assert_eq!(hits.len(), MAX_MATCHES);
        assert!(truncated);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn source_output_escapes_terminal_controls() {
        assert_eq!(
            escape_terminal_controls("hello\u{1b}[31m"),
            "hello\\u{1b}[31m"
        );
        assert_eq!(escape_terminal_controls("line\nnext"), "line\\nnext");
    }
}

#[test]
fn no_client_authority_is_implied_by_a_tools_directory() {
    let root = std::env::temp_dir();
    let mut client = clients::Clients::for_test(&root, &root);
    for (service, command) in [("mcp", "whoami"), ("daemon", "status")] {
        let mut out = Vec::new();
        client.handle(service, command, &mut out).unwrap();
        assert_eq!(String::from_utf8(out).unwrap().trim(), "NOT_ATTACHED");
    }
}

#[cfg(all(test, windows))]
#[test]
fn failed_preview_write_never_grants_delivery() {
    struct Broken;
    impl std::io::Write for Broken {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::Error::other("offline"))
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let root = std::env::temp_dir().join(format!("aide-failed-write-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let mut c = comparison::Comparison::new(&root);
    for cmd in [
        "bind left a cmd.exe /d /c mkdir delivered",
        "bind right b cmd.exe /d /c mkdir other",
        "draft hello",
    ] {
        c.handle(cmd, &mut io::sink()).unwrap();
    }
    assert!(c.handle("preview", &mut Broken).is_err());
    let mut out = Vec::new();
    c.handle("grant 1 left", &mut out).unwrap();
    let result = String::from_utf8(out).unwrap();
    fs::remove_dir(&root).unwrap();
    assert!(!result.contains("Granted"), "{result}");
}
