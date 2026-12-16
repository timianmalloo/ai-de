//! Comparison of two explicitly bound Windows processes.
//!
//! With an attached workspace writer, reopen metadata using compare history
//! [ID]. The CLI's review runs [ID] delegates to the same history command.
//! IDs are the global sequence of the prepared fact. Left/right refer to
//! preview order. Context-backed history requires a live preview so attachment
//! visibility can be checked. Pending intent is unknown after restart; history
//! never re-opens a binding, restores a grant, or resumes an attempt.

#[cfg(windows)]
#[path = "comparison/journal.rs"]
mod journal;

#[cfg(windows)]
mod local {
    use super::journal::{self, Evidence, Fact, Journal, Link, Observation, Outcome, Slot};
    use crate::command_line;
    use aide_desktop::history::History;
    use serde::{Deserialize, Serialize};
    use sha2::{Digest, Sha256};
    use std::collections::BTreeMap;
    use std::fs::File;
    use std::io::{self, Read, Write};
    use std::path::{Component, Path, PathBuf};
    use std::rc::Rc;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    const DRAFT_LIMIT: usize = 128 * 1024;
    const CONTEXT_LIMIT: usize = 128 * 1024;
    const CONTEXT_COUNT: usize = 16;
    const INPUT_LIMIT: usize = 1024 * 1024;
    const HISTORY_LIMIT: usize = 16;
    const BINDING_LIMIT: usize = 16;
    const GRANT_SECONDS: u64 = 60;
    const MAX_GRANT_SECONDS: u64 = 300;
    const RUN_LIMIT: Duration = Duration::from_secs(30);
    const STREAM_LIMIT: usize = 64 * 1024;
    const ACTIVE_LIMIT: usize = 2;
    const EXE_LIMIT: u64 = 128 * 1024 * 1024;

    const HELP: &str = "\
compare bind NAME MODEL PROGRAM [ARGS]  Bind a trusted local .exe and literal arguments.
compare draft [TEXT] / append [TEXT]    Replace the draft or append a line (blank allowed).
compare context PATH / context --clear  Select workspace-relative files or clear selection.
compare preview [LEFT RIGHT]            Freeze input for two distinct bindings; send nothing.
compare retry ID ROUTE                  Preview the same live input again after inspecting its outcome.
compare queue ID ROUTE                  Prepare a later draft. Grant only after the original ends.
compare steer ID ROUTE                  Unsupported. Local routes cannot amend running requests.
compare grant ID ROUTE [SECONDS]        Approve one send (default 60s, maximum 300s).
compare run ID ROUTE                    Start only the approved route; never auto-retry.
compare revoke ID ROUTE                 Withdraw unsent approval.
compare stop ID ROUTE                   Stop only this owned attempt.
compare follow ID                       Wait up to one second for a finished stream. Repeat to refresh.
compare status [ID]                     List bindings and previews or inspect a live-session receipt.
compare history [ID]                    Inspect journaled route states and redacted evidence.
review runs [ID]                        Open the same journaled run view from Review.

Each receiver gets the same UTF-8 JSON line on stdin: draft and context [{path, bytes_hex}].
A receiver may report a model and verified input digest on stdout using one line:
AIDE_COMPARE_RECEIPT {\"model\":\"name\",\"input_sha256\":\"64 lowercase hex digits\"}
Reports are receiver claims. Missing evidence leaves the outcome unknown.
Processes have a 30s deadline and a 64 KiB limit per output stream.
History uses stable preview IDs and left/right slots when a workspace writer is attached.
After restart an intent without an observation is unknown. History cannot authorize a send.
History with attached context requires the original live preview to check visibility.";

    struct Refusal(&'static str, String);
    type Result<T> = std::result::Result<T, Refusal>;

    fn refuse(code: &'static str, message: impl Into<String>) -> Refusal {
        Refusal(code, message.into())
    }

    fn usage(message: &'static str) -> Refusal {
        refuse("COMPARISON_USAGE", message)
    }

    #[derive(Clone, PartialEq, Eq)]
    struct Binding {
        name: String,
        model: String,
        program: PathBuf,
        args: Vec<String>,
        executable: Executable,
    }

    impl Binding {
        fn model_digest(&self) -> Option<&str> {
            let [verb, _, digest] = self.args.as_slice() else {
                return None;
            };
            (self
                .program
                .file_name()?
                .eq_ignore_ascii_case("aide-ollama.exe")
                && verb == "run"
                && digest.len() == 64
                && digest.bytes().all(|b| b.is_ascii_hexdigit()))
            .then_some(digest.as_str())
        }
    }

    #[derive(Clone, PartialEq, Eq)]
    struct Executable {
        identity: windows::FileId,
        digest: [u8; 32],
    }

    struct Attachment {
        path: PathBuf,
        identity: windows::FileId,
        bytes: Vec<u8>,
    }

    // The payload deliberately contains no per-route material.
    #[derive(Serialize)]
    struct Input<'a> {
        draft: &'a str,
        context: Vec<ContextBytes<'a>>,
    }

    #[derive(Serialize)]
    struct ContextBytes<'a> {
        path: &'a Path,
        bytes_hex: String,
    }

    struct Preview {
        link: Option<Link>,
        origin: Option<(u64, u64)>,
        range: Option<[usize; 2]>,
        id: u64,
        workspace: windows::FileId,
        stale: Option<&'static str>,
        attachments: Vec<Attachment>,
        bytes: Arc<[u8]>,
        digest: String,
        routes: [Route; 2],
    }

    struct Route {
        binding: Binding,
        authority: Authority,
        attempt: Attempt,
    }

    // A grant belongs to this single route of this single preview in the active
    // local command session. Its only effect is one stdin transfer to the binding.
    enum Authority {
        Pending,
        Granted(Instant),
        Revoked,
        Used,
    }

    enum Attempt {
        None,
        Running(windows::Live),
        Finished(windows::Receipt),
    }

    impl Route {
        fn new(binding: Binding) -> Self {
            Self {
                binding,
                authority: Authority::Pending,
                attempt: Attempt::None,
            }
        }

        fn unused(&self) -> Result<()> {
            if matches!(self.attempt, Attempt::None) {
                Ok(())
            } else {
                Err(refuse(
                    "COMPARISON_ALREADY_ATTEMPTED",
                    "This route already has an attempt.",
                ))
            }
        }

        fn state(&self, stale: bool) -> &'static str {
            match &self.attempt {
                Attempt::Finished(receipt) => receipt.state(&self.binding),
                Attempt::Running(live) if live.stopping() => "stop requested",
                Attempt::Running(_) => "running",
                Attempt::None if stale => "stale",
                Attempt::None => match self.authority {
                    Authority::Pending => "blocked (grant required)",
                    Authority::Granted(until) if Instant::now() >= until => "blocked (expired)",
                    Authority::Granted(_) => "granted",
                    Authority::Revoked => "blocked (revoked)",
                    Authority::Used => "blocked (grant used)",
                },
            }
        }
    }

    impl Preview {
        fn current(&self) -> Result<()> {
            match self.stale {
                Some(reason) => Err(refuse(
                    "COMPARISON_STALE",
                    format!("{reason} Preview again."),
                )),
                None => Ok(()),
            }
        }

        fn index_of(&self, route: &str) -> Result<usize> {
            self.routes
                .iter()
                .position(|r| r.binding.name == route)
                .filter(|i| {
                    self.link
                        .is_none_or(|link| link.slot.name() == Slot::BOTH[*i].name())
                })
                .ok_or_else(|| refuse("COMPARISON_ROUTE", "Route does not belong to this preview."))
        }

        fn summary(&self) -> &'static str {
            if let Some(link) = self.link {
                return self.routes[match link.slot {
                    Slot::Left => 0,
                    Slot::Right => 1,
                }]
                .state(self.stale.is_some());
            }
            let [left, right] = self
                .routes
                .each_ref()
                .map(|route| route.state(self.stale.is_some()));
            if left == "completed" && right == "completed" {
                "completed"
            } else if [left, right].contains(&"contradicted") {
                "contradicted"
            } else if self
                .routes
                .iter()
                .any(|route| matches!(route.attempt, Attempt::Finished(_)))
            {
                "partial"
            } else if self
                .routes
                .iter()
                .any(|route| matches!(route.attempt, Attempt::Running(_)))
            {
                "running"
            } else if self.stale.is_some() {
                "stale"
            } else {
                "prepared"
            }
        }
    }

    pub struct Comparison {
        root: io::Result<PathBuf>,
        draft: Option<String>,
        origin: Option<(u64, u64)>,
        range: Option<[usize; 2]>,
        selected: Vec<PathBuf>,
        bindings: BTreeMap<String, Binding>,
        previews: Vec<Preview>,
        journal: Option<Journal>,
    }

    impl Comparison {
        pub fn new(root: &Path) -> Self {
            Self {
                root: std::path::absolute(root),
                draft: None,
                origin: None,
                range: None,
                selected: Vec::new(),
                bindings: BTreeMap::new(),
                previews: Vec::new(),
                journal: None,
            }
        }

        /// Attach once, before preparing a preview. A failed read leaves
        /// journaled dispatch disabled for the rest of the session.
        pub fn attach_history(&mut self, log: Rc<dyn History>) -> io::Result<()> {
            if self.journal.is_some() {
                return Err(io::Error::other("attempt history is already attached"));
            }
            let mut journal = Journal::new(log);
            let result = if self.previews.is_empty() {
                journal.read().map(|_| ())
            } else {
                journal.disable();
                Err(io::Error::other(
                    "attach attempt history before preparing a preview",
                ))
            };
            self.journal = Some(journal);
            result
        }

        /// Poll actual receipts and commit new observations on the command
        /// thread. A lost or uncommitted result remains unknown on reopen.
        pub fn sync_history(&mut self) -> io::Result<()> {
            for preview in &mut self.previews {
                for (route, slot) in preview.routes.iter_mut().zip(Slot::BOTH) {
                    if let Attempt::Running(live) = &mut route.attempt
                        && let Some(receipt) = live.poll()
                    {
                        if receipt.context_was_refused() {
                            preview
                                .stale
                                .get_or_insert("Context became private before transfer.");
                        }
                        // Keep the observed receipt in memory even if durable
                        // recording has failed, including a surviving sibling.
                        let _ = record_observation(
                            &mut self.journal,
                            preview.id,
                            slot,
                            route,
                            &receipt,
                        );
                        route.attempt = Attempt::Finished(receipt);
                    }
                }
            }
            if self.journal.as_ref().is_some_and(Journal::failed) {
                return Err(journal::unavailable());
            }
            Ok(())
        }

        pub fn handle(&mut self, args: &str, out: &mut dyn Write) -> io::Result<()> {
            if self.sync_history().is_err() {
                writeln!(
                    out,
                    "COMPARISON_HISTORY: Journal unavailable for writes. New sends are disabled."
                )?;
            }
            match self.command(args.trim_start(), out) {
                Ok(result) => result,
                Err(Refusal(code, message)) => writeln!(out, "{code}: {message}"),
            }
        }

        fn command(&mut self, line: &str, out: &mut dyn Write) -> Result<io::Result<()>> {
            let (verb, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
            match verb {
                "" | "help" if rest.trim().is_empty() => return Ok(writeln!(out, "{HELP}")),
                "draft" | "append" => return Ok(writeln!(out, "{}", self.edit(verb, rest)?)),
                _ => {}
            }
            if rest.len() > 16 * 1024 {
                return Err(refuse(
                    "COMPARISON_LIMIT",
                    "Command arguments exceed 16 KiB.",
                ));
            }
            let argv = if rest.trim().is_empty() {
                Vec::new()
            } else {
                command_line::parse(rest).map_err(|error| refuse("COMPARISON_ARGUMENTS", error))?
            };
            let args: Vec<&str> = argv.iter().map(String::as_str).collect();
            match (verb, args.as_slice()) {
                ("bind", [name, model, program, args @ ..]) => {
                    self.bind(name, model, program, args)?;
                    Ok(writeln!(out, "Bound {name} to model={model:?}."))
                }
                ("context", [path]) => {
                    self.context(path)?;
                    Ok(writeln!(
                        out,
                        "Selected {} context file(s).",
                        self.selected.len()
                    ))
                }
                ("preview", []) if self.bindings.len() == 2 => {
                    let mut names = self.bindings.keys().cloned();
                    let left = names.next().unwrap();
                    let right = names.next().unwrap();
                    self.preview(&left, &right, None, out)
                }
                ("preview", [left, right]) => self.preview(left, right, None, out),
                ("steer", [_, _]) => Err(refuse(
                    "COMPARISON_UNSUPPORTED",
                    "No steering on local routes. Use queue for a separate follow-up.",
                )),
                ("retry" | "queue", [id, name]) => {
                    let p = &self.previews[self.preview_index(id)?];
                    let i = p.index_of(name)?;
                    let retry = verb == "retry";
                    if !matches!(
                        (&p.routes[i].attempt, retry),
                        (Attempt::Finished(_), true) | (Attempt::Running(_), false)
                    ) {
                        return Err(refuse(
                            "COMPARISON_PARENT",
                            "Retry needs a finished local attempt. Queue needs a live one.",
                        ));
                    }
                    if retry {
                        p.current()?;
                    }
                    let _pins = pin_disclosure(self.root()?, p)
                        .map_err(|_| refuse("COMPARISON_SCOPE", "Original attempt unavailable."))?;
                    let names = p.routes.each_ref().map(|route| route.binding.name.clone());
                    let link = Link {
                        parent: p.id,
                        slot: Slot::BOTH[i],
                        retry,
                    };
                    self.preview(&names[0], &names[1], Some(link), out)
                }
                ("grant", [id, name]) => self.grant(id, name, GRANT_SECONDS, out),
                ("grant", [id, name, seconds]) => {
                    let seconds = seconds
                        .parse()
                        .ok()
                        .filter(|seconds| (1..=MAX_GRANT_SECONDS).contains(seconds))
                        .ok_or_else(|| usage("Use grant ID ROUTE [1–300 seconds]."))?;
                    self.grant(id, name, seconds, out)
                }
                ("run", [id, name]) => {
                    let pid = self.run(id, name)?;
                    Ok(writeln!(
                        out,
                        "Started preview {id} route {name} (pid {pid})."
                    ))
                }
                ("revoke", [id, name]) => self.revoke(id, name, out),
                ("stop", [id, name]) => self.stop(id, name, out),
                ("history", []) => Ok(self.show_history(None, out)),
                ("history", [id]) => {
                    let id = id.parse::<u64>().map_err(|_| usage("Use history [ID]."))?;
                    Ok(self.show_history(Some(id), out))
                }
                ("follow", [id]) => {
                    // Never print from a worker or move the user's selection.
                    // Disclose output only after the complete stream passes privacy checks.
                    let index = self.preview_index(id)?;
                    let pending = |p: &Preview| {
                        p.routes
                            .iter()
                            .filter(|r| matches!(r.attempt, Attempt::Running(_)))
                            .count()
                    };
                    let before = pending(&self.previews[index]);
                    let start = Instant::now();
                    while before != 0
                        && before == pending(&self.previews[index])
                        && start.elapsed() < Duration::from_secs(1)
                    {
                        std::thread::sleep(Duration::from_millis(25));
                        self.sync_history().map_err(history_refusal)?;
                    }
                    Ok(show_status(self.root()?, &self.previews[index], out, true))
                }
                ("status", []) => Ok(self.list(self.root()?, out)),
                ("status", [id]) => {
                    let root = self.root()?.to_owned();
                    Ok(show_status(&root, self.get_mut(id)?, out, true))
                }
                _ => Err(usage("See compare help for command syntax.")),
            }
        }

        fn root(&self) -> Result<&Path> {
            self.root.as_deref().map_err(|error| {
                refuse(
                    "COMPARISON_SCOPE",
                    format!("Workspace unavailable: {error}"),
                )
            })
        }

        fn preview_index(&self, id: &str) -> Result<usize> {
            id.parse::<u64>()
                .ok()
                .and_then(|id| self.previews.iter().position(|preview| preview.id == id))
                .ok_or_else(|| refuse("COMPARISON_PREVIEW", "Unknown active preview ID."))
        }

        fn get_mut(&mut self, id: &str) -> Result<&mut Preview> {
            let index = self.preview_index(id)?;
            Ok(&mut self.previews[index])
        }

        fn revoke(&mut self, id: &str, name: &str, out: &mut dyn Write) -> Result<io::Result<()>> {
            let preview = self.preview_index(id)?;
            let preview = &mut self.previews[preview];
            let index = preview.index_of(name)?;
            let route = &mut preview.routes[index];
            route.unused()?;
            if !matches!(route.authority, Authority::Revoked) {
                // Local withdrawal remains effective even if the write fails.
                route.authority = Authority::Revoked;
                if let Some(journal) = &mut self.journal {
                    journal
                        .record(Fact::Revoked {
                            preview: preview.id,
                            route: Slot::BOTH[index],
                        })
                        .map_err(history_refusal)?;
                }
            }
            Ok(writeln!(out, "Revoked preview {id} route {name}."))
        }

        fn stop(&mut self, id: &str, name: &str, out: &mut dyn Write) -> Result<io::Result<()>> {
            let preview = self.preview_index(id)?;
            let preview = &self.previews[preview];
            let index = preview.index_of(name)?;
            let Attempt::Running(live) = &preview.routes[index].attempt else {
                return Err(refuse(
                    "COMPARISON_NOT_RUNNING",
                    "No running attempt for this route.",
                ));
            };
            if !live.stopping() {
                let recorded = self
                    .journal
                    .as_mut()
                    .map(|journal| {
                        journal.record(Fact::StopRequested {
                            preview: preview.id,
                            route: Slot::BOTH[index],
                        })
                    })
                    .transpose();
                // Journal failure cannot disable cancellation of an owned process.
                live.stop();
                if recorded.is_err() {
                    return Ok(writeln!(
                        out,
                        "COMPARISON_HISTORY: Stop requested locally; durable acknowledgment unavailable."
                    ));
                }
            }
            Ok(writeln!(
                out,
                "Stop requested for preview {id} route {name}."
            ))
        }

        pub fn prepare_revision(
            &mut self,
            origin: (u64, u64),
            range: Option<[usize; 2]>,
            text: &str,
            out: &mut dyn Write,
        ) -> io::Result<()> {
            match self.edit("draft", text) {
                Ok(message) => {
                    self.origin = Some(origin);
                    self.range = range;
                    writeln!(
                        out,
                        "{message} Origin entry {} revision {}.",
                        origin.0, origin.1
                    )
                }
                Err(Refusal(code, message)) => writeln!(out, "{code}: {message}"),
            }
        }

        pub fn revalidate_origins(&mut self, mut current: impl FnMut(u64, u64) -> bool) {
            for preview in &mut self.previews {
                if let Some((entry, revision)) = preview.origin
                    && preview.stale.is_none()
                    && !current(entry, revision)
                {
                    preview.stale = Some("Saved revision was superseded or is unavailable.");
                }
            }
        }

        pub fn disclosure_failed(&mut self) {
            self.invalidate("Comparison disclosure failed.");
        }

        pub fn invalidate_revision(&mut self, origin: (u64, u64)) {
            if self.origin == Some(origin) {
                self.draft = None;
                self.origin = None;
            }
            for preview in &mut self.previews {
                if preview.origin == Some(origin) {
                    preview
                        .stale
                        .get_or_insert("Notebook changed. Save and prepare again.");
                }
            }
        }

        fn edit(&mut self, verb: &str, text: &str) -> Result<&'static str> {
            self.range = None;
            if self.origin.take().is_some() {
                self.invalidate("Draft origin changed.");
            }
            let append_to = if verb == "append" {
                Some(
                    self.draft
                        .as_ref()
                        .ok_or_else(|| usage("Use compare draft before append."))?,
                )
            } else {
                None
            };
            let prior_len = append_to.map_or(0, |draft| draft.len() + 1);
            if prior_len.saturating_add(text.len()) > DRAFT_LIMIT {
                self.draft = None;
                self.invalidate("Draft refused.");
                return Err(refuse("COMPARISON_LIMIT", "Draft exceeds 128 KiB."));
            }
            let next =
                append_to.map_or_else(|| text.to_owned(), |draft| format!("{draft}\n{text}"));
            if aide_core::privacy::contains_sensitive(next.as_bytes()) {
                self.draft = None;
                self.invalidate("Draft refused.");
                return Err(refuse(
                    "COMPARISON_SENSITIVE",
                    "Remove sensitive text and prepare again.",
                ));
            }
            if self.draft.as_ref() != Some(&next) {
                self.draft = Some(next);
                self.invalidate("Draft changed.");
            }
            Ok("Draft updated.")
        }

        pub fn invalidate_context(&mut self, affected: impl Fn(&Path) -> bool) {
            for preview in &mut self.previews {
                if preview.attachments.iter().any(|file| affected(&file.path)) {
                    preview
                        .stale
                        .get_or_insert("Workspace update affected the prepared context.");
                }
            }
        }

        fn invalidate(&mut self, reason: &'static str) {
            for preview in &mut self.previews {
                preview.stale.get_or_insert(reason);
            }
        }

        fn context(&mut self, path: &str) -> Result<()> {
            if aide_core::privacy::contains_sensitive(path.as_bytes())
                || Path::new(path).components().any(|part| {
                    let name = part.as_os_str().to_string_lossy().to_ascii_lowercase();
                    matches!(
                        name.as_str(),
                        ".env"
                            | ".ssh"
                            | ".aws"
                            | ".npmrc"
                            | ".git-credentials"
                            | "credentials.json"
                            | "auth.json"
                    ) || name.starts_with(".env.")
                        || name.ends_with(".pfx")
                        || name.ends_with(".pem")
                })
            {
                self.invalidate("Sensitive context refused.");
                return Err(refuse(
                    "COMPARISON_SENSITIVE",
                    "Choose a public context file.",
                ));
            }
            if path == "--clear" {
                if !self.selected.is_empty() {
                    self.selected.clear();
                    self.invalidate("Context selection changed.");
                }
                return Ok(());
            }
            let relative = Path::new(path);
            if !windows::safe_relative(relative) {
                return Err(refuse(
                    "COMPARISON_SCOPE",
                    "Select a plain workspace-relative file.",
                ));
            }
            let mut holds = Vec::new();
            windows::pin_context(&self.root()?.join(relative), &mut holds).map_err(|error| {
                refuse("COMPARISON_SCOPE", format!("Context unavailable: {error}"))
            })?;
            if self.selected.iter().any(|selected| selected == relative) {
                return Ok(());
            }
            if self.selected.len() >= CONTEXT_COUNT {
                return Err(refuse(
                    "COMPARISON_LIMIT",
                    "Select at most 16 context files.",
                ));
            }
            self.selected.push(relative.to_owned());
            self.invalidate("Context selection changed.");
            Ok(())
        }

        pub fn invalidate_sensitive_binding(&mut self, name: &str) {
            self.bindings.remove(name);
            self.invalidate("Sensitive binding refused.");
        }

        fn bind(&mut self, name: &str, model: &str, program: &str, args: &[&str]) -> Result<()> {
            if aide_core::privacy::contains_sensitive_arguments(&[name, model, program])
                || aide_core::privacy::contains_sensitive_arguments(args)
            {
                self.invalidate_sensitive_binding(name);
                return Err(refuse(
                    "COMPARISON_SENSITIVE",
                    "Credentials cannot be route arguments.",
                ));
            }
            if name.is_empty()
                || name.len() > 48
                || !name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
                || model.trim().is_empty()
                || model.len() > 128
                || model.chars().any(char::is_control)
            {
                return Err(usage(
                    "Provide an alphanumeric route name and a nonempty model.",
                ));
            }
            if self.bindings.len() >= BINDING_LIMIT && !self.bindings.contains_key(name) {
                return Err(refuse(
                    "COMPARISON_LIMIT",
                    "At most 16 bindings per session.",
                ));
            }
            let program = windows::program_path(self.root()?, program).map_err(|error| {
                refuse(
                    "COMPARISON_UNAVAILABLE",
                    format!("Program unavailable: {error}"),
                )
            })?;
            if program
                .to_str()
                .is_none_or(|path| aide_core::privacy::contains_sensitive(path.as_bytes()))
            {
                self.invalidate_sensitive_binding(name);
                return Err(refuse(
                    "COMPARISON_SENSITIVE",
                    "Resolved route destination cannot be disclosed.",
                ));
            }
            let executable = executable(&program, &mut Vec::new()).map_err(|error| {
                refuse(
                    "COMPARISON_UNAVAILABLE",
                    format!("Program unavailable: {error}"),
                )
            })?;
            let next = Binding {
                name: name.to_owned(),
                model: model.to_owned(),
                program,
                args: args.iter().map(|arg| (*arg).to_owned()).collect(),
                executable,
            };
            if self.bindings.get(name) != Some(&next) {
                self.bindings.insert(name.to_owned(), next);
                for preview in &mut self.previews {
                    if preview
                        .routes
                        .iter()
                        .any(|route| route.binding.name == name)
                    {
                        preview.stale.get_or_insert("A route binding changed.");
                    }
                }
            }
            Ok(())
        }

        fn preview(
            &mut self,
            left: &str,
            right: &str,
            link: Option<Link>,
            out: &mut dyn Write,
        ) -> Result<io::Result<()>> {
            if self.previews.len() >= HISTORY_LIMIT {
                return Err(refuse(
                    "COMPARISON_LIMIT",
                    "Session holds at most 16 previews.",
                ));
            }
            let draft = self
                .draft
                .as_deref()
                .filter(|draft| !draft.trim().is_empty())
                .ok_or_else(|| usage("Enter a nonempty draft before preview."))?;
            let bindings = [self.binding(left)?, self.binding(right)?];
            let [a, b] = bindings;
            if left == right
                || a.model.eq_ignore_ascii_case(&b.model)
                || a.model_digest()
                    .zip(b.model_digest())
                    .is_some_and(|(a, b)| a.eq_ignore_ascii_case(b))
                || (a.executable.identity == b.executable.identity && a.args == b.args)
            {
                return Err(refuse(
                    "COMPARISON_DUPLICATE",
                    "Select distinct destinations and requested models.",
                ));
            }
            let mut holds = Vec::new();
            let root = self.root()?.to_owned();
            let workspace = windows::pin_workspace(&root, &mut holds).map_err(|error| {
                refuse(
                    "COMPARISON_SCOPE",
                    format!("Workspace unavailable: {error}"),
                )
            })?;
            for binding in bindings {
                check_exe(binding, &mut holds).map_err(|error| {
                    refuse(
                        "COMPARISON_UNAVAILABLE",
                        format!("Binding {:?}: {error}", binding.name),
                    )
                })?;
            }

            let mut attachments = Vec::new();
            let mut remaining = CONTEXT_LIMIT;
            for path in &self.selected {
                let (identity, bytes) =
                    context_bytes(&root, path, remaining, &mut holds).map_err(|error| {
                        let code = if error.kind() == io::ErrorKind::PermissionDenied {
                            "COMPARISON_SCOPE"
                        } else {
                            "COMPARISON_CONTEXT"
                        };
                        refuse(code, format!("Context unavailable: {error}"))
                    })?;
                if attachments
                    .iter()
                    .any(|item: &Attachment| item.identity == identity)
                {
                    return Err(refuse(
                        "COMPARISON_DUPLICATE",
                        "Context resolves to duplicate file identities.",
                    ));
                }
                remaining -= bytes.len();
                attachments.push(Attachment {
                    path: path.clone(),
                    identity,
                    bytes,
                });
            }
            let input = Input {
                draft,
                context: attachments
                    .iter()
                    .map(|file| ContextBytes {
                        path: &file.path,
                        bytes_hex: hex(&file.bytes),
                    })
                    .collect(),
            };
            let mut bytes = serde_json::to_vec(&input).map_err(|error| {
                refuse(
                    "COMPARISON_CONTEXT",
                    format!("Cannot encode input: {error}"),
                )
            })?;
            bytes.push(b'\n');
            if bytes.len() > INPUT_LIMIT {
                return Err(refuse("COMPARISON_LIMIT", "Encoded input exceeds 1 MiB."));
            }
            let mut preview = Preview {
                link,
                origin: self.origin,
                range: self.range,
                id: self.previews.len() as u64 + 1,
                workspace,
                stale: None,
                attachments,
                digest: format!("{:x}", Sha256::digest(&bytes)),
                bytes: Arc::from(bytes),
                routes: [Route::new(a.clone()), Route::new(b.clone())],
            };
            if let Some(link) = link {
                let parent = &self.previews[self.preview_index(&link.parent.to_string())?];
                if parent
                    .routes
                    .iter()
                    .zip(&preview.routes)
                    .any(|(a, b)| a.binding != b.binding)
                    || parent.attachments.len() != preview.attachments.len()
                    || parent
                        .attachments
                        .iter()
                        .zip(&preview.attachments)
                        .any(|(a, b)| {
                            a.identity != b.identity || a.path != b.path || a.bytes != b.bytes
                        })
                    || (link.retry
                        && (preview.origin != parent.origin
                            || preview.range != parent.range
                            || preview.bytes != parent.bytes))
                {
                    return Err(refuse(
                        "COMPARISON_STALE",
                        "Parent input, scope or route changed. Prepare a separate request.",
                    ));
                }
            }
            // A marker may have appeared while another attachment was read.
            let _disclosure = pin_disclosure(&root, &preview)
                .map_err(|_| refuse("COMPARISON_SCOPE", "Preview disclosure unavailable."))?;
            let _after_commit;
            if let Some(journal) = &mut self.journal {
                preview.id = journal
                    .record(match preview.origin {
                        origin if link.is_some() => Fact::Related {
                            origin,
                            link: link.unwrap(),
                            range: preview.range,
                            has_context: !preview.attachments.is_empty(),
                        },
                        Some((entry, revision)) => Fact::PreparedRevision {
                            entry,
                            revision,
                            range: preview.range,
                            has_context: !preview.attachments.is_empty(),
                        },
                        None => Fact::Prepared {
                            has_context: !preview.attachments.is_empty(),
                        },
                    })
                    .map_err(history_refusal)?;
                // Recheck after journal I/O, which may outlast a policy change.
                _after_commit = pin_disclosure(&root, &preview)
                    .map_err(|_| refuse("COMPARISON_SCOPE", "Preview disclosure unavailable."))?;
            }
            let mut rendered = Vec::new();
            let result = show_preview(&preview, &mut rendered).and_then(|()| {
                if aide_core::privacy::contains_sensitive(&rendered) {
                    return Err(io::Error::other("COMPARISON_SENSITIVE: Preview withheld."));
                }
                out.write_all(&rendered)?;
                out.flush()
            });
            if result.is_err() {
                preview.stale = Some("Preview disclosure failed.");
            }
            self.previews.push(preview);
            Ok(result)
        }

        fn binding(&self, name: &str) -> Result<&Binding> {
            self.bindings
                .get(name)
                .ok_or_else(|| refuse("COMPARISON_UNBOUND", "Bind both routes first."))
        }

        fn grant(
            &mut self,
            id: &str,
            name: &str,
            seconds: u64,
            out: &mut dyn Write,
        ) -> Result<io::Result<()>> {
            if let Some(link) = self.previews[self.preview_index(id)?].link {
                let p = &self.previews[self.preview_index(&link.parent.to_string())?];
                if p.routes.iter().zip(Slot::BOTH).any(|(route, slot)| {
                    slot.name() == link.slot.name()
                        && !matches!(route.attempt, Attempt::Finished(_))
                }) {
                    return Err(refuse(
                        "COMPARISON_WAIT",
                        "Parent has not ended. Inspect status before granting this separate request.",
                    ));
                }
            }
            let preview = self.get_mut(id)?;
            let index = preview.index_of(name)?;
            preview.routes[index].unused()?;
            preview.current()?;
            let route = &mut preview.routes[index];
            match route.authority {
                Authority::Pending => {
                    route.authority =
                        Authority::Granted(Instant::now() + Duration::from_secs(seconds))
                }
                Authority::Revoked => {
                    return Err(refuse(
                        "COMPARISON_REVOKED",
                        "Approval was withdrawn. Preview again.",
                    ));
                }
                Authority::Granted(_) | Authority::Used => {
                    return Err(refuse(
                        "COMPARISON_GRANT_EXISTS",
                        "This route was already granted. Preview again for fresh approval.",
                    ));
                }
            }
            Ok(writeln!(
                out,
                "Granted preview {id} route {name} for {seconds}s, one send."
            ))
        }

        fn run(&mut self, id: &str, name: &str) -> Result<u32> {
            if self.journal.as_ref().is_some_and(Journal::failed) {
                return Err(history_refusal(journal::unavailable()));
            }
            let active = self
                .previews
                .iter()
                .flat_map(|preview| &preview.routes)
                .filter(|route| matches!(route.attempt, Attempt::Running(_)))
                .count();
            let root = self.root()?.to_owned();
            let preview = self.preview_index(id)?;
            let preview = &mut self.previews[preview];
            let index = preview.index_of(name)?;
            let route = &preview.routes[index];
            route.unused()?;
            preview.current()?;
            let expires = match route.authority {
                Authority::Granted(until) if Instant::now() < until => until,
                Authority::Granted(_) => {
                    return Err(refuse(
                        "COMPARISON_EXPIRED",
                        "Approval expired. Preview again.",
                    ));
                }
                Authority::Revoked => {
                    return Err(refuse("COMPARISON_REVOKED", "Approval was withdrawn."));
                }
                Authority::Pending | Authority::Used => {
                    return Err(refuse(
                        "COMPARISON_GRANT_REQUIRED",
                        "Approve this route explicitly.",
                    ));
                }
            };
            if active >= ACTIVE_LIMIT {
                return Err(refuse(
                    "COMPARISON_LIMIT",
                    "Two comparison routes are already running.",
                ));
            }

            // On Windows these open handles prevent writes, replacement and reparse
            // redirects through the actual stdin transfer, including a queued writer.
            let holds = match validate(&root, preview) {
                Ok(holds) => holds,
                Err(error) => {
                    preview.stale = Some("Prepared files are no longer current.");
                    return Err(refuse(
                        "COMPARISON_STALE",
                        format!(
                            "Prepared files changed or are unavailable: {error}. Preview again."
                        ),
                    ));
                }
            };
            if Instant::now() >= expires {
                return Err(refuse(
                    "COMPARISON_EXPIRED",
                    "Approval expired during validation. Preview again.",
                ));
            }
            let route = &mut preview.routes[index];
            route.authority = Authority::Used;
            let slot = Slot::BOTH[index];
            if let Some(journal) = &mut self.journal {
                // A committed intent is a prerequisite for even starting the
                // guarded receiver. The same pinned bytes flow to the pipe.
                journal
                    .record(Fact::Intent {
                        preview: preview.id,
                        route: slot,
                    })
                    .map_err(history_refusal)?;
            }
            match windows::Live::start(
                &root,
                &route.binding,
                windows::Dispatch {
                    bytes: preview.bytes.clone(),
                    expires,
                    context_parents: preview
                        .attachments
                        .iter()
                        .map(|item| {
                            root.join(item.path.parent().expect("relative file has a parent path"))
                        })
                        .chain(std::iter::once(root.clone()))
                        .collect(),
                    holds,
                },
            ) {
                Ok(live) => {
                    let pid = live.pid;
                    route.attempt = Attempt::Running(live);
                    Ok(pid)
                }
                Err(error) => {
                    let receipt = windows::Receipt::launch_error(&error);
                    let recorded =
                        record_observation(&mut self.journal, preview.id, slot, route, &receipt);
                    route.attempt = Attempt::Finished(receipt);
                    recorded.map_err(history_refusal)?;
                    Err(refuse(
                        "COMPARISON_LAUNCH",
                        format!("{error}. No retry was made."),
                    ))
                }
            }
        }

        fn show_history(&mut self, id: Option<u64>, out: &mut dyn Write) -> io::Result<()> {
            let Some(journal) = &mut self.journal else {
                return writeln!(
                    out,
                    "COMPARISON_HISTORY: A workspace history writer is required."
                );
            };
            let Ok(runs) = journal.read() else {
                return writeln!(
                    out,
                    "COMPARISON_HISTORY: Attempt history unavailable or invalid."
                );
            };
            let mut workspace_pins = Vec::new();
            let Ok(root) = self.root.as_deref() else {
                return writeln!(out, "COMPARISON_SCOPE: Workspace unavailable.");
            };
            if windows::pin_workspace(root, &mut workspace_pins).is_err() {
                return writeln!(out, "COMPARISON_SCOPE: Workspace disclosure unavailable.");
            }
            if id.is_some_and(|id| !runs.contains_key(&id)) {
                return writeln!(out, "COMPARISON_PREVIEW: Unknown journaled comparison ID.");
            }
            if runs.is_empty() {
                return writeln!(out, "No journaled comparisons.");
            }
            let mut withheld = false;
            for (key, run) in runs {
                if id.is_some_and(|id| id != key) {
                    continue;
                }
                let mut active = [false; 2];
                let _disclosure;
                if let Some(preview) = self.previews.iter().find(|preview| preview.id == key) {
                    let Ok(pins) = pin_disclosure(root, preview) else {
                        withheld = true;
                        continue;
                    };
                    _disclosure = pins;
                    active = preview
                        .routes
                        .each_ref()
                        .map(|route| matches!(route.attempt, Attempt::Running(_)));
                } else if run.requires_live_context {
                    // The journal deliberately has no attachment references
                    // that could re-establish disclosure after restart.
                    withheld = true;
                    continue;
                }
                run.show(key, active, out)?;
            }
            if withheld {
                writeln!(
                    out,
                    "COMPARISON_SCOPE: Some comparison history is unavailable for disclosure."
                )?;
            }
            Ok(())
        }

        fn list(&self, root: &Path, out: &mut dyn Write) -> io::Result<()> {
            let mut holds = Vec::new();
            if windows::pin_workspace(root, &mut holds).is_err() {
                return writeln!(out, "COMPARISON_SCOPE: Workspace unavailable.");
            }
            // Bindings are shared across previews. Withhold that section if
            // any preview is private, but still show other authorized outcomes.
            if self
                .previews
                .iter()
                .all(|p| pin_disclosure(root, p).is_ok())
            {
                for binding in self.bindings.values() {
                    show_binding(binding, out)?;
                }
            }
            for preview in &self.previews {
                show_status(root, preview, out, false)?;
            }
            if self.bindings.is_empty() && self.previews.is_empty() {
                writeln!(out, "No bindings or previews. See compare help.")?;
            }
            Ok(())
        }
    }

    fn history_refusal(_: io::Error) -> Refusal {
        refuse(
            "COMPARISON_HISTORY",
            "Attempt history unavailable for writes. New sends are disabled.",
        )
    }

    fn record_observation(
        journal: &mut Option<Journal>,
        preview: u64,
        slot: Slot,
        route: &Route,
        receipt: &windows::Receipt,
    ) -> io::Result<()> {
        if let Some(journal) = journal {
            journal.record(Fact::Observed {
                preview,
                route: slot,
                receipt: receipt.observation(&route.binding),
            })?;
        }
        Ok(())
    }

    fn show_binding(binding: &Binding, out: &mut dyn Write) -> io::Result<()> {
        writeln!(
            out,
            "{} requested model={:?}; executable={:?}; argv={:?}",
            binding.name, binding.model, binding.program, binding.args
        )
    }

    fn show_preview(preview: &Preview, out: &mut dyn Write) -> io::Result<()> {
        writeln!(
            out,
            "Preview {}. Not sent. stdin: {} bytes, sha256={}",
            preview.id,
            preview.bytes.len(),
            preview.digest
        )?;
        if let Some(link) = preview.link {
            link.show(out)?;
        }
        if let Some([start, end]) = preview.range {
            writeln!(out, "Selected UTF-8 bytes {start}..{end} (end exclusive).")?;
        }
        if let Some((entry, revision)) = preview.origin {
            writeln!(out, "Origin entry {entry} revision {revision}.")?;
        }
        writeln!(
            out,
            "Local limits: {ACTIVE_LIMIT} active routes, {} s each, {INPUT_LIMIT} input bytes and {STREAM_LIMIT} retained bytes per stream. Model budget not recorded.",
            RUN_LIMIT.as_secs()
        )?;
        writeln!(
            out,
            "Included files: {}. Document links are literal. Include files explicitly with compare context PATH.",
            preview.attachments.len()
        )?;
        // Debug escapes protect the console and preserve every byte of the JSON line.
        writeln!(
            out,
            "Exact UTF-8 stdin: {:?}",
            String::from_utf8_lossy(&preview.bytes)
        )?;
        if let Some(link) = preview.link {
            let target = match link.slot {
                Slot::Left => &preview.routes[0],
                Slot::Right => &preview.routes[1],
            };
            show_binding(&target.binding, out)?;
            return writeln!(
                out,
                "Only {} is eligible for this separate request.",
                target.binding.name
            );
        }
        for route in &preview.routes {
            show_binding(&route.binding, out)?;
        }
        writeln!(out, "Grant each route separately before running.")
    }

    fn show_status(
        root: &Path,
        preview: &Preview,
        out: &mut dyn Write,
        detail: bool,
    ) -> io::Result<()> {
        // Guard the entire receipt, including receiver-controlled output. Keep
        // the pins until the last write, without changing any attempt state.
        let Ok(_disclosure) = pin_disclosure(root, preview) else {
            return writeln!(out, "COMPARISON_SCOPE: Preview disclosure unavailable.");
        };
        writeln!(
            out,
            "Preview {} {}. Input sha256={}",
            preview.id,
            preview.summary(),
            preview.digest
        )?;
        if let Some(link) = preview.link {
            link.show(out)?;
        }
        if let Some([start, end]) = preview.range {
            writeln!(out, "Selected UTF-8 bytes {start}..{end} (end exclusive).")?;
        }
        if let Some((entry, revision)) = preview.origin {
            writeln!(out, "Origin entry {entry} revision {revision}.")?;
        }
        if let Some(reason) = preview.stale {
            writeln!(out, "{reason} Preview again to send.")?;
        }
        if detail {
            let answers = preview.routes.each_ref().map(|route| {
                if let Attempt::Finished(receipt) = &route.attempt
                    && receipt.state(&route.binding) == "completed"
                {
                    return receipt.reported_answer();
                }
                None
            });
            for (route, answer) in preview.routes.iter().zip(&answers) {
                if let Some(text) = answer {
                    writeln!(
                        out,
                        "{} reported: {}",
                        route.binding.name,
                        text.trim().escape_debug()
                    )?;
                }
            }
            if let [Some(left), Some(right)] = &answers {
                let integer = |text: &str| {
                    let value = text.trim();
                    value
                        .strip_suffix('.')
                        .unwrap_or(value)
                        .parse::<i128>()
                        .ok()
                };
                let assessment = match (integer(left), integer(right)) {
                    (Some(a), Some(b)) if a != b => "Conflicting integer answers",
                    _ if left.trim() == right.trim() => "Identical response text",
                    _ => "Different response text",
                };
                writeln!(
                    out,
                    "{assessment}. Neither answer has been independently verified."
                )?;
            }
            writeln!(
                out,
                "Exact UTF-8 stdin: {:?}",
                String::from_utf8_lossy(&preview.bytes)
            )?;
        }
        for (route, slot) in preview.routes.iter().zip(Slot::BOTH) {
            if preview
                .link
                .is_some_and(|link| link.slot.name() != slot.name())
            {
                continue;
            }
            writeln!(
                out,
                "  {} {}; requested model={:?}",
                route.binding.name,
                route.state(preview.stale.is_some()),
                route.binding.model
            )?;
            if !detail {
                continue;
            }
            match &route.attempt {
                Attempt::Finished(receipt) => receipt.show(&preview.digest, out)?,
                Attempt::Running(live) => writeln!(
                    out,
                    "    pid={} observed executable={:?} elapsed_ms={} reported model=unknown",
                    live.pid,
                    live.image,
                    live.started.elapsed().as_millis()
                )?,
                Attempt::None => {
                    if let Authority::Granted(until) = route.authority {
                        writeln!(
                            out,
                            "    grant remaining_ms={}",
                            until.saturating_duration_since(Instant::now()).as_millis()
                        )?;
                    }
                }
            }
        }
        Ok(())
    }

    fn context_bytes(
        root: &Path,
        path: &Path,
        remaining: usize,
        holds: &mut Vec<File>,
    ) -> io::Result<(windows::FileId, Vec<u8>)> {
        let (id, file) = windows::pin_context(&root.join(path), holds)?;
        let mut bytes = Vec::new();
        file.take(remaining as u64 + 1).read_to_end(&mut bytes)?;
        if bytes.len() > remaining {
            return Err(io::Error::other("context exceeds 128 KiB total"));
        }
        if aide_core::privacy::contains_sensitive(&bytes) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "sensitive context refused",
            ));
        }
        Ok((id, bytes))
    }

    fn executable(path: &Path, holds: &mut Vec<File>) -> io::Result<Executable> {
        let (identity, file) = windows::pin_file(path, holds)?;
        let mut hasher = Sha256::new();
        if io::copy(&mut file.take(EXE_LIMIT + 1), &mut hasher)? > EXE_LIMIT {
            return Err(io::Error::other("executable exceeds 128 MiB"));
        }
        Ok(Executable {
            identity,
            digest: hasher.finalize().into(),
        })
    }

    fn check_exe(binding: &Binding, holds: &mut Vec<File>) -> io::Result<()> {
        if executable(&binding.program, holds)? != binding.executable {
            return Err(io::Error::other("bound executable changed; bind again"));
        }
        Ok(())
    }

    // Disclosure needs the same workspace and live public, readable paths.
    // Byte and file identity freshness govern sends only, not historical reads.
    fn pin_disclosure(root: &Path, preview: &Preview) -> io::Result<Vec<File>> {
        let mut holds = Vec::new();
        if windows::pin_workspace(root, &mut holds)? != preview.workspace {
            return Err(io::Error::other("workspace directory identity changed"));
        }
        let mut remaining = CONTEXT_LIMIT;
        for attachment in &preview.attachments {
            let (_, bytes) = context_bytes(root, &attachment.path, remaining, &mut holds)?;
            remaining -= bytes.len();
        }
        Ok(holds)
    }

    fn validate(root: &Path, preview: &Preview) -> io::Result<Vec<File>> {
        let mut holds = Vec::new();
        if windows::pin_workspace(root, &mut holds)? != preview.workspace {
            return Err(io::Error::other("workspace directory identity changed"));
        }
        for route in &preview.routes {
            check_exe(&route.binding, &mut holds)?;
        }
        for attachment in &preview.attachments {
            let (id, bytes) =
                context_bytes(root, &attachment.path, attachment.bytes.len(), &mut holds)?;
            if id != attachment.identity || bytes != attachment.bytes {
                return Err(io::Error::other(format!(
                    "{:?} identity or bytes changed",
                    attachment.path
                )));
            }
        }
        Ok(holds)
    }

    fn hex(bytes: &[u8]) -> String {
        use std::fmt::Write as _;
        let mut text = String::with_capacity(bytes.len() * 2);
        for byte in bytes {
            write!(text, "{byte:02x}").unwrap();
        }
        text
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Report {
        model: String,
        model_sha256: Option<String>,
        input_sha256: String,
    }

    mod windows {
        use super::*;
        use std::ffi::c_void;
        use std::mem::{size_of, zeroed};
        use std::os::windows::ffi::OsStrExt;
        use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
        use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle};
        use std::os::windows::process::CommandExt;
        use std::process::{Child, Command, ExitStatus, Stdio};
        use std::ptr::null_mut;
        use std::sync::atomic::{AtomicU8, Ordering};
        use std::thread::{self, JoinHandle};

        const POLL: Duration = Duration::from_millis(10);
        const DRAIN: Duration = Duration::from_secs(2);
        const PENDING: u8 = 0;
        const WRITING: u8 = 1;
        const CANCELLED: u8 = 2;
        const JOB_KILL_ON_CLOSE: u32 = 0x2000;
        const JOB_EXTENDED_LIMITS: i32 = 9;
        const JOB_TERMINATION_EXIT: u32 = 0xA1DE_0001;
        const CREATE_SUSPENDED: u32 = 4;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        const SNAP_THREADS: u32 = 4;
        const THREAD_SUSPEND_RESUME: u32 = 2;
        const FILE_ID_INFO: i32 = 18;
        const FILE_SHARE_READ: u32 = 1;
        const FILE_SHARE_WRITE: u32 = 2;
        const FILE_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
        const FILE_BACKUP_SEMANTICS: u32 = 0x0200_0000;
        const FILE_REPARSE_POINT: u32 = 0x400;
        const FILE_TRAVERSE_AND_READ_ATTRIBUTES: u32 = 0xA0;
        const DRIVE_FIXED: u32 = 3;

        #[repr(C)]
        #[derive(Clone, Copy, PartialEq, Eq)]
        pub(super) struct FileId {
            volume: u64,
            id: [u8; 16],
        }

        #[repr(C)]
        struct BasicJobLimits {
            process_time_limit: i64,
            job_time_limit: i64,
            flags: u32,
            min_working_set: usize,
            max_working_set: usize,
            active_process_limit: u32,
            affinity: usize,
            priority_class: u32,
            scheduling_class: u32,
        }

        #[repr(C)]
        struct JobLimits {
            basic: BasicJobLimits,
            io_counters: [u64; 6],
            process_memory_limit: usize,
            job_memory_limit: usize,
            peak_process_memory: usize,
            peak_job_memory: usize,
        }

        #[repr(C)]
        struct ThreadEntry {
            size: u32,
            usage: u32,
            id: u32,
            owner: u32,
            base_priority: i32,
            delta_priority: i32,
            flags: u32,
        }

        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetDriveTypeW(root: *const u16) -> u32;
            fn GetFileInformationByHandleEx(
                file: RawHandle,
                class: i32,
                info: *mut c_void,
                size: u32,
            ) -> i32;
            fn CreateJobObjectW(attributes: *mut c_void, name: *const u16) -> RawHandle;
            fn SetInformationJobObject(
                job: RawHandle,
                class: i32,
                info: *const c_void,
                size: u32,
            ) -> i32;
            fn AssignProcessToJobObject(job: RawHandle, process: RawHandle) -> i32;
            fn QueryFullProcessImageNameW(
                process: RawHandle,
                flags: u32,
                path: *mut u16,
                size: *mut u32,
            ) -> i32;
            fn TerminateJobObject(job: RawHandle, exit_code: u32) -> i32;
            fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> RawHandle;
            fn Thread32First(snapshot: RawHandle, entry: *mut ThreadEntry) -> i32;
            fn Thread32Next(snapshot: RawHandle, entry: *mut ThreadEntry) -> i32;
            fn OpenThread(access: u32, inherit: i32, id: u32) -> RawHandle;
            fn ResumeThread(thread: RawHandle) -> u32;
        }

        fn owned(handle: RawHandle) -> io::Result<OwnedHandle> {
            if handle.is_null() || handle as isize == -1 {
                return Err(io::Error::last_os_error());
            }
            // SAFETY: each caller passes a newly created handle and transfers ownership.
            Ok(unsafe { OwnedHandle::from_raw_handle(handle) })
        }

        fn checked(success: i32) -> io::Result<()> {
            if success == 0 {
                Err(io::Error::last_os_error())
            } else {
                Ok(())
            }
        }

        fn safe_part(part: &std::ffi::OsStr) -> bool {
            let Some(part) = part.to_str() else {
                return false;
            };
            let stem = part
                .split('.')
                .next()
                .unwrap()
                .trim_end()
                .to_ascii_uppercase();
            let reserved = matches!(
                stem.as_str(),
                "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
            ) || ["COM", "LPT"].iter().any(|prefix| {
                stem.strip_prefix(prefix).is_some_and(|digit| {
                    matches!(
                        digit,
                        "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                    )
                })
            });
            !reserved
                && !part.is_empty()
                && !part.ends_with(['.', ' '])
                && !part.chars().any(|ch| {
                    ch.is_control() || matches!(ch, ':' | '<' | '>' | '"' | '|' | '?' | '*')
                })
        }

        pub(super) fn safe_relative(path: &Path) -> bool {
            !path.as_os_str().is_empty() && path.components().all(|component| {
                matches!(component, Component::Normal(part) if safe_part(part) && !part.eq_ignore_ascii_case(".git"))
            })
        }

        fn local_drive(path: &Path) -> io::Result<()> {
            use std::os::windows::ffi::OsStringExt;
            use std::path::Prefix;
            let mut components = path.components();
            let Some(Component::Prefix(prefix)) = components.next() else {
                return Err(io::Error::other("an absolute local drive path is required"));
            };
            let drive = match prefix.kind() {
                Prefix::Disk(drive) | Prefix::VerbatimDisk(drive) => drive,
                _ => return Err(io::Error::other("network and device paths are refused")),
            };
            if !matches!(components.next(), Some(Component::RootDir))
                || !components.all(
                    |component| matches!(component, Component::Normal(part) if safe_part(part)),
                )
            {
                return Err(io::Error::other("invalid component in absolute local path"));
            }
            let volume = std::ffi::OsString::from_wide(&[u16::from(drive), 58, 92]);
            let volume: Vec<u16> = volume.encode_wide().chain([0]).collect();
            // SAFETY: the drive root is a NUL-terminated UTF-16 string.
            if unsafe { GetDriveTypeW(volume.as_ptr()) } != DRIVE_FIXED {
                return Err(io::Error::other("a fixed local drive is required"));
            }
            Ok(())
        }

        pub(super) fn program_path(root: &Path, program: &str) -> io::Result<PathBuf> {
            let path = Path::new(program);
            let resolved = if path.is_absolute() {
                path.to_owned()
            } else if path.components().count() == 1 && safe_relative(path) {
                let exe = if path.extension().is_none() {
                    path.with_extension("exe")
                } else {
                    path.to_owned()
                };
                std::env::var_os("PATH")
                    .into_iter()
                    .flat_map(|value| std::env::split_paths(&value).collect::<Vec<_>>())
                    .map(|parent| parent.join(&exe))
                    .find(|candidate| pin_file(candidate, &mut Vec::new()).is_ok())
                    .ok_or_else(|| {
                        io::Error::other(
                            "executable not found on a fixed local PATH; provide its full path",
                        )
                    })?
            } else {
                let relative = path.strip_prefix(".").unwrap_or(path);
                if !safe_relative(relative) {
                    return Err(io::Error::other(
                        "provide an absolute or plain workspace-relative executable",
                    ));
                }
                root.join(relative)
            };
            if !resolved
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("exe"))
            {
                return Err(io::Error::other("bind a native .exe"));
            }
            Ok(resolved)
        }

        fn directory_options() -> std::fs::OpenOptions {
            let mut options = std::fs::OpenOptions::new();
            options
                .access_mode(FILE_TRAVERSE_AND_READ_ATTRIBUTES)
                .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
                .custom_flags(FILE_OPEN_REPARSE_POINT | FILE_BACKUP_SEMANTICS);
            options
        }

        fn pin_directory(path: &Path, holds: &mut Vec<File>) -> io::Result<()> {
            local_drive(path)?;
            let ancestors: Vec<_> = path.ancestors().filter(|path| path.has_root()).collect();
            for ancestor in ancestors.into_iter().rev() {
                let directory = directory_options().open(ancestor)?;
                let metadata = directory.metadata()?;
                if !metadata.is_dir() || metadata.file_attributes() & FILE_REPARSE_POINT != 0 {
                    return Err(io::Error::other("directory is a link or reparse point"));
                }
                holds.push(directory);
            }
            Ok(())
        }

        fn require_public(parent: &Path) -> io::Result<()> {
            for directory in parent.ancestors().filter(|path| path.has_root()) {
                match std::fs::symlink_metadata(directory.join("store.lock")) {
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                    // Only probe the marker itself. Presence, including a link,
                    // or inability to establish absence closes the context boundary.
                    _ => {
                        return Err(io::Error::new(
                            io::ErrorKind::PermissionDenied,
                            "private state marker present or inaccessible in a context ancestor",
                        ));
                    }
                }
            }
            Ok(())
        }

        pub(super) fn pin_workspace(path: &Path, holds: &mut Vec<File>) -> io::Result<FileId> {
            pin_directory(path, holds)?;
            require_public(path)?;
            file_id(
                holds
                    .last()
                    .ok_or_else(|| io::Error::other("workspace directory is not pinned"))?,
            )
        }

        fn pin_parent<'a>(path: &'a Path, holds: &mut Vec<File>) -> io::Result<&'a Path> {
            local_drive(path)?;
            let parent = path
                .parent()
                .ok_or_else(|| io::Error::other("file has no parent"))?;
            pin_directory(parent, holds)?;
            Ok(parent)
        }

        pub(super) fn pin_context(
            path: &Path,
            holds: &mut Vec<File>,
        ) -> io::Result<(FileId, File)> {
            let parent = pin_parent(path, holds)?;
            require_public(parent)?;
            open_file(path, holds)
        }

        pub(super) fn pin_file(path: &Path, holds: &mut Vec<File>) -> io::Result<(FileId, File)> {
            pin_parent(path, holds)?;
            open_file(path, holds)
        }

        fn open_file(path: &Path, holds: &mut Vec<File>) -> io::Result<(FileId, File)> {
            let file = std::fs::OpenOptions::new()
                .read(true)
                .share_mode(FILE_SHARE_READ)
                .custom_flags(FILE_OPEN_REPARSE_POINT)
                .open(path)?;
            let metadata = file.metadata()?;
            if !metadata.is_file() || metadata.file_attributes() & FILE_REPARSE_POINT != 0 {
                return Err(io::Error::other(
                    "file is a link, reparse point or non-file",
                ));
            }
            let id = file_id(&file)?;
            holds.push(file.try_clone()?);
            Ok((id, file))
        }

        fn file_id(file: &File) -> io::Result<FileId> {
            let mut id = FileId {
                volume: 0,
                id: [0; 16],
            };
            // SAFETY: the file is open and id matches the SDK FILE_ID_INFO layout.
            checked(unsafe {
                GetFileInformationByHandleEx(
                    file.as_raw_handle(),
                    FILE_ID_INFO,
                    (&mut id as *mut FileId).cast(),
                    size_of::<FileId>() as u32,
                )
            })?;
            Ok(id)
        }

        pub(super) struct Dispatch {
            pub(super) bytes: Arc<[u8]>,
            pub(super) expires: Instant,
            pub(super) context_parents: Vec<PathBuf>,
            pub(super) holds: Vec<File>,
        }

        struct Process {
            child: Child,
            job: Option<OwnedHandle>,
            main_thread: OwnedHandle,
            image: PathBuf,
        }

        impl Process {
            fn start(root: &Path, binding: &Binding) -> io::Result<Self> {
                // SAFETY: default security and no name; the job handle is private.
                let job = owned(unsafe { CreateJobObjectW(null_mut(), std::ptr::null()) })?;
                // SAFETY: all members are integer fields. Windows accepts zero for
                // each limit that is not enabled in the flags.
                let mut limits: JobLimits = unsafe { zeroed() };
                limits.basic.flags = JOB_KILL_ON_CLOSE;
                // SAFETY: job is open and the buffer matches JOBOBJECT_EXTENDED_LIMIT_INFORMATION.
                checked(unsafe {
                    SetInformationJobObject(
                        job.as_raw_handle(),
                        JOB_EXTENDED_LIMITS,
                        (&limits as *const JobLimits).cast(),
                        size_of::<JobLimits>() as u32,
                    )
                })?;

                let mut command = Command::new(&binding.program);
                command
                    .args(&binding.args)
                    .current_dir(root)
                    .env_clear()
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .creation_flags(CREATE_SUSPENDED | CREATE_NO_WINDOW);
                if let Some(system_root) = std::env::var_os("SystemRoot") {
                    command.env("SystemRoot", system_root);
                }
                let mut child = command.spawn()?;
                // SAFETY: both handles are open. The new child is still suspended,
                // so it cannot create a descendant before joining the private job.
                let attached = checked(unsafe {
                    AssignProcessToJobObject(job.as_raw_handle(), child.as_raw_handle())
                });
                let inspect = || -> io::Result<_> {
                    attached?;
                    let image = process_image(&child)?;
                    if pin_file(&image, &mut Vec::new())?.0 != binding.executable.identity {
                        return Err(io::Error::other(
                            "new process image does not match the bound executable",
                        ));
                    }
                    Ok((image, primary_thread(child.id())?))
                };
                let (image, main_thread) = match inspect() {
                    Ok(evidence) => evidence,
                    Err(error) => {
                        let _ = child.kill();
                        let _ = child.wait();
                        return Err(error);
                    }
                };
                Ok(Self {
                    child,
                    job: Some(job),
                    main_thread,
                    image,
                })
            }

            fn resume(&self) -> io::Result<()> {
                // SAFETY: this is the initial thread of our still-suspended child.
                match unsafe { ResumeThread(self.main_thread.as_raw_handle()) } {
                    1 => Ok(()),
                    u32::MAX => Err(io::Error::last_os_error()),
                    _ => Err(io::Error::other(
                        "unexpected initial thread suspension count",
                    )),
                }
            }

            fn terminate(&mut self) -> io::Result<()> {
                if let Some(job) = self.job.take() {
                    // SAFETY: this private job contains only this attempt's process tree.
                    // Drop also requests termination through KILL_ON_JOB_CLOSE.
                    return checked(unsafe {
                        TerminateJobObject(job.as_raw_handle(), JOB_TERMINATION_EXIT)
                    });
                }
                Ok(())
            }
        }

        impl Drop for Process {
            fn drop(&mut self) {
                let _ = self.terminate();
            }
        }

        fn process_image(child: &Child) -> io::Result<PathBuf> {
            use std::os::windows::ffi::OsStringExt;

            let mut path = vec![0_u16; 32_768];
            let mut size = path.len() as u32;
            // SAFETY: the child handle is open and size describes the writable UTF-16 buffer.
            checked(unsafe {
                QueryFullProcessImageNameW(child.as_raw_handle(), 0, path.as_mut_ptr(), &mut size)
            })?;
            Ok(PathBuf::from(std::ffi::OsString::from_wide(
                &path[..size as usize],
            )))
        }

        fn primary_thread(pid: u32) -> io::Result<OwnedHandle> {
            // SAFETY: the snapshot enumerates local threads. Entry sizes below
            // tell the OS exactly how much storage is available.
            let snapshot = owned(unsafe { CreateToolhelp32Snapshot(SNAP_THREADS, 0) })?;
            let mut entry: ThreadEntry = unsafe { zeroed() };
            entry.size = size_of::<ThreadEntry>() as u32;
            let mut more = unsafe { Thread32First(snapshot.as_raw_handle(), &mut entry) };
            let mut found = None;
            while more != 0 {
                if entry.size >= 4 * size_of::<u32>() as u32
                    && entry.owner == pid
                    && found.replace(entry.id).is_some()
                {
                    return Err(io::Error::other(
                        "suspended child has multiple initial threads",
                    ));
                }
                entry.size = size_of::<ThreadEntry>() as u32;
                more = unsafe { Thread32Next(snapshot.as_raw_handle(), &mut entry) };
            }
            if io::Error::last_os_error().raw_os_error() != Some(18) {
                // ERROR_NO_MORE_FILES
                return Err(io::Error::last_os_error());
            }
            let id = found
                .ok_or_else(|| io::Error::other("suspended child's initial thread is missing"))?;
            // SAFETY: the suspended child stays open and the ID came from its thread snapshot.
            owned(unsafe { OpenThread(THREAD_SUSPEND_RESUME, 0, id) })
        }

        pub(super) struct Live {
            pub(super) pid: u32,
            pub(super) started: Instant,
            pub(super) image: PathBuf,
            gate: Arc<AtomicU8>,
            supervisor: Option<JoinHandle<Receipt>>,
        }

        impl Live {
            pub(super) fn start(
                root: &Path,
                binding: &Binding,
                dispatch: Dispatch,
            ) -> io::Result<Self> {
                let started = Instant::now();
                let process = Process::start(root, binding)?;
                let pid = process.child.id();
                let image = process.image.clone();
                let gate = Arc::new(AtomicU8::new(PENDING));
                let worker_gate = gate.clone();
                let supervisor = worker("supervisor", move || {
                    supervise(process, dispatch, worker_gate, started)
                })?;
                Ok(Self {
                    pid,
                    started,
                    image,
                    gate,
                    supervisor: Some(supervisor),
                })
            }

            pub(super) fn stop(&self) {
                self.gate.store(CANCELLED, Ordering::SeqCst);
            }

            pub(super) fn stopping(&self) -> bool {
                self.gate.load(Ordering::SeqCst) == CANCELLED
            }

            pub(super) fn poll(&mut self) -> Option<Receipt> {
                if !self.supervisor.as_ref()?.is_finished() {
                    return None;
                }
                Some(self.supervisor.take().unwrap().join().unwrap_or_else(|_| {
                    Receipt::launch_error(&io::Error::other(
                        "process supervisor failed; outcome unknown",
                    ))
                }))
            }
        }

        impl Drop for Live {
            fn drop(&mut self) {
                self.stop();
            }
        }

        fn worker<T: Send + 'static>(
            name: &str,
            task: impl FnOnce() -> T + Send + 'static,
        ) -> io::Result<JoinHandle<T>> {
            thread::Builder::new()
                .name(format!("compare-{name}"))
                .spawn(task)
        }

        #[derive(Default)]
        struct Transfer {
            written: usize,
            problem: Option<&'static str>,
        }

        fn send(mut pipe: impl Write, dispatch: Dispatch, gate: &AtomicU8) -> Transfer {
            const PRIVATE: &str = "COMPARISON_CONTEXT_PRIVATE";
            let Dispatch {
                bytes,
                expires,
                context_parents,
                holds: _holds,
            } = dispatch;
            if context_parents
                .iter()
                .any(|parent| require_public(parent).is_err())
            {
                return Transfer {
                    written: 0,
                    problem: Some(PRIVATE),
                };
            }
            if gate
                .compare_exchange(PENDING, WRITING, Ordering::SeqCst, Ordering::SeqCst)
                .is_err()
            {
                return Transfer {
                    written: 0,
                    problem: Some("COMPARISON_SEND_CANCELLED"),
                };
            }
            if Instant::now() >= expires {
                return Transfer {
                    written: 0,
                    problem: Some("COMPARISON_EXPIRED"),
                };
            }
            let mut transfer = Transfer::default();
            while transfer.written < bytes.len() {
                if gate.load(Ordering::SeqCst) == CANCELLED {
                    transfer.problem = Some("COMPARISON_SEND_CANCELLED");
                    break;
                }
                match pipe.write(&bytes[transfer.written..]) {
                    Ok(0) => {
                        transfer.problem = Some("COMPARISON_STDIN");
                        break;
                    }
                    Ok(count) => transfer.written += count,
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                    Err(_) => {
                        transfer.problem = Some("COMPARISON_STDIN");
                        break;
                    }
                }
            }
            transfer
        }

        #[derive(Default)]
        struct Capture {
            bytes: Vec<u8>,
            problem: Option<&'static str>,
        }

        fn read_stream(stream: impl Read) -> Capture {
            let mut bytes = Vec::new();
            let result = stream.take(STREAM_LIMIT as u64 + 1).read_to_end(&mut bytes);
            let problem = if bytes.len() > STREAM_LIMIT {
                Some("COMPARISON_OUTPUT_LIMIT")
            } else {
                result.err().map(|_| "COMPARISON_OUTPUT_IO")
            };
            // Never retain a prefix of a truncated credential or lossy text
            // that can expose a reversible encoding of a protected field.
            if problem.is_some()
                || std::str::from_utf8(&bytes).is_err()
                || aide_core::privacy::contains_sensitive(&bytes)
            {
                return Capture {
                    bytes: aide_core::privacy::MARKER.as_bytes().to_vec(),
                    problem: problem.or(Some("COMPARISON_OUTPUT_PROTECTED")),
                };
            }
            Capture { bytes, problem }
        }

        #[derive(Default)]
        struct IoEvidence {
            transfer: Option<Transfer>,
            stdout: Option<Capture>,
            stderr: Option<Capture>,
        }

        impl IoEvidence {
            fn problem(&self) -> Option<&'static str> {
                self.stdout
                    .as_ref()
                    .and_then(|stream| stream.problem)
                    .or_else(|| self.stderr.as_ref().and_then(|stream| stream.problem))
                    .or_else(|| self.transfer.as_ref().and_then(|transfer| transfer.problem))
            }
        }

        struct Pipes {
            input: Option<JoinHandle<Transfer>>,
            stdout: Option<JoinHandle<Capture>>,
            stderr: Option<JoinHandle<Capture>>,
        }

        impl Pipes {
            fn start(
                process: &mut Process,
                dispatch: Dispatch,
                gate: Arc<AtomicU8>,
            ) -> io::Result<Self> {
                let stdout = process
                    .child
                    .stdout
                    .take()
                    .ok_or_else(|| io::Error::other("stdout missing"))?;
                let stderr = process
                    .child
                    .stderr
                    .take()
                    .ok_or_else(|| io::Error::other("stderr missing"))?;
                let input = process
                    .child
                    .stdin
                    .take()
                    .ok_or_else(|| io::Error::other("stdin missing"))?;
                let stdout = worker("stdout", move || read_stream(stdout))?;
                let stderr = worker("stderr", move || read_stream(stderr))?;
                let input = worker("stdin", move || send(input, dispatch, &gate))?;
                Ok(Self {
                    input: Some(input),
                    stdout: Some(stdout),
                    stderr: Some(stderr),
                })
            }

            fn collect(&mut self, evidence: &mut IoEvidence) -> io::Result<bool> {
                collect(&mut self.input, &mut evidence.transfer)?;
                collect(&mut self.stdout, &mut evidence.stdout)?;
                collect(&mut self.stderr, &mut evidence.stderr)?;
                Ok(self.input.is_none() && self.stdout.is_none() && self.stderr.is_none())
            }
        }

        fn collect<T>(
            pending: &mut Option<JoinHandle<T>>,
            result: &mut Option<T>,
        ) -> io::Result<()> {
            if pending.as_ref().is_some_and(JoinHandle::is_finished) {
                *result = Some(
                    pending
                        .take()
                        .unwrap()
                        .join()
                        .map_err(|_| io::Error::other("pipe worker failed"))?,
                );
            }
            Ok(())
        }

        pub(super) struct Receipt {
            pid: Option<u32>,
            image: Option<PathBuf>,
            elapsed: Option<Duration>,
            exit: Option<ExitStatus>,
            stop_acknowledged: bool,
            report: Option<Report>,
            input_matches: bool,
            evidence: IoEvidence,
            problem: Option<String>,
        }

        impl Receipt {
            pub(super) fn reported_answer(&self) -> Option<String> {
                let mut records = self
                    .evidence
                    .stderr
                    .as_ref()?
                    .bytes
                    .split(|b| *b == b'\n')
                    .filter_map(|line| line.strip_prefix(b"AIDE_OLLAMA_OUTPUT "));
                #[derive(serde::Deserialize)]
                #[serde(deny_unknown_fields)]
                struct Response {
                    response: String,
                }
                let answer = serde_json::from_slice::<Response>(records.next()?).ok()?;
                records.next().is_none().then_some(answer.response)
            }

            pub(super) fn context_was_refused(&self) -> bool {
                self.evidence
                    .transfer
                    .as_ref()
                    .and_then(|transfer| transfer.problem)
                    == Some("COMPARISON_CONTEXT_PRIVATE")
            }

            pub(super) fn launch_error(error: &io::Error) -> Self {
                Self {
                    pid: None,
                    image: None,
                    elapsed: None,
                    exit: None,
                    stop_acknowledged: false,
                    report: None,
                    input_matches: false,
                    evidence: IoEvidence::default(),
                    problem: Some(format!("COMPARISON_LAUNCH: {error}")),
                }
            }

            pub(super) fn outcome(&self, binding: &Binding) -> Outcome {
                if self.stop_acknowledged {
                    Outcome::Stopped
                } else if let Some(report) = &self.report {
                    if report.model != binding.model || !self.input_matches {
                        Outcome::Contradicted
                    } else if binding.model_digest().is_some() && report.model_sha256.is_none() {
                        Outcome::Unknown
                    } else if binding
                        .model_digest()
                        .zip(report.model_sha256.as_deref())
                        .is_some_and(|(expected, observed)| {
                            !expected.eq_ignore_ascii_case(observed)
                        })
                    {
                        Outcome::Contradicted
                    } else if self.problem.is_none()
                        && self.exit.is_some_and(|status| status.success())
                    {
                        Outcome::Completed
                    } else {
                        Outcome::Unknown
                    }
                } else {
                    Outcome::Unknown
                }
            }

            pub(super) fn state(&self, binding: &Binding) -> &'static str {
                self.outcome(binding).label()
            }

            pub(super) fn observation(&self, binding: &Binding) -> Observation {
                let report = self.report.as_ref();
                Observation {
                    outcome: self.outcome(binding),
                    elapsed_ms: self
                        .elapsed
                        .and_then(|elapsed| elapsed.as_millis().try_into().ok()),
                    stdin_bytes: self
                        .evidence
                        .transfer
                        .as_ref()
                        .and_then(|transfer| transfer.written.try_into().ok()),
                    output_bytes: self
                        .evidence
                        .stdout
                        .as_ref()
                        .zip(self.evidence.stderr.as_ref())
                        .and_then(|(stdout, stderr)| {
                            (stdout.bytes.len() + stderr.bytes.len()).try_into().ok()
                        }),
                    model: Evidence::compare(report.map(|report| report.model == binding.model)),
                    input_digest: Evidence::compare(report.map(|_| self.input_matches)),
                    model_digest: Evidence::compare(
                        binding
                            .model_digest()
                            .zip(report.and_then(|report| report.model_sha256.as_deref()))
                            .map(|(expected, actual)| expected.eq_ignore_ascii_case(actual)),
                    ),
                }
            }

            pub(super) fn show(&self, digest: &str, out: &mut dyn Write) -> io::Result<()> {
                let pid = self
                    .pid
                    .map_or_else(|| "not recorded".into(), |pid| pid.to_string());
                let elapsed = self
                    .elapsed
                    .map_or_else(|| "not recorded".into(), |d| d.as_millis().to_string());
                let exit = self
                    .exit
                    .map_or_else(|| "not observed".into(), |exit| exit.to_string());
                writeln!(out, "    pid={pid} elapsed_ms={elapsed} exit={exit}")?;
                match &self.image {
                    Some(image) => writeln!(out, "    observed executable={image:?}")?,
                    None => writeln!(out, "    observed executable=not recorded")?,
                }
                if let Some(report) = &self.report {
                    writeln!(
                        out,
                        "    reported model={:?} input_sha256={} expected_sha256={digest}",
                        report.model, report.input_sha256
                    )?;
                    if let Some(weights) = &report.model_sha256 {
                        writeln!(out, "    reported model_sha256={weights}")?;
                    }
                } else {
                    writeln!(out, "    reported model=unknown")?;
                }
                writeln!(out, "    Provider qualification: unestablished.")?;
                if self.stop_acknowledged {
                    writeln!(
                        out,
                        "    Stop acknowledged by owned process exit. Downstream outcome unknown."
                    )?;
                }
                if let Some(problem) = &self.problem {
                    writeln!(out, "    {problem:?}")?;
                }
                let written = self.evidence.transfer.as_ref().map_or_else(
                    || "not recorded".into(),
                    |transfer| transfer.written.to_string(),
                );
                writeln!(out, "    stdin bytes written={written}")?;
                writeln!(
                    out,
                    "    Tool events, permission requests and reasoning summary: not recorded by the local protocol. Evaluation, usage and cost not recorded. Inspect retained output separately."
                )?;
                show_capture(out, "stdout", self.evidence.stdout.as_ref())?;
                show_capture(out, "stderr", self.evidence.stderr.as_ref())
            }
        }

        fn show_capture(
            out: &mut dyn Write,
            stream: &str,
            capture: Option<&Capture>,
        ) -> io::Result<()> {
            match capture {
                Some(capture) => {
                    let bytes = &capture.bytes;
                    if let Ok(text) = std::str::from_utf8(bytes) {
                        writeln!(
                            out,
                            "    {stream} bytes retained={} text={text:?}",
                            bytes.len()
                        )
                    } else {
                        writeln!(
                            out,
                            "    {stream} bytes retained={} hex={}",
                            bytes.len(),
                            hex(bytes)
                        )
                    }
                }
                None => writeln!(out, "    {stream}=not recorded"),
            }
        }

        fn report(bytes: &[u8]) -> Option<Report> {
            const PREFIX: &[u8] = b"AIDE_COMPARE_RECEIPT ";
            let mut candidates = bytes
                .split_inclusive(|byte| *byte == b'\n')
                .filter_map(|line| line.strip_prefix(PREFIX));
            let line = candidates.next()?.strip_suffix(b"\n")?;
            let report: Report = serde_json::from_slice(line).ok()?;
            if candidates.next().is_some()
                || report.model_sha256.as_ref().is_some_and(|digest| {
                    digest.len() != 64 || !digest.bytes().all(|b| b.is_ascii_hexdigit())
                })
                || report.model.trim().is_empty()
                || report.model.len() > 128
                || report.model.chars().any(char::is_control)
                || report.input_sha256.len() != 64
                || !report
                    .input_sha256
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            {
                return None;
            }
            Some(report)
        }

        fn supervise(
            mut process: Process,
            dispatch: Dispatch,
            gate: Arc<AtomicU8>,
            started: Instant,
        ) -> Receipt {
            let bytes = dispatch.bytes.clone();
            let mut receipt = Receipt {
                pid: Some(process.child.id()),
                image: Some(process.image.clone()),
                elapsed: None,
                exit: None,
                stop_acknowledged: false,
                report: None,
                input_matches: false,
                evidence: IoEvidence::default(),
                problem: None,
            };
            let mut pipes = None;
            let mut stopping = false;
            if gate.load(Ordering::SeqCst) == CANCELLED {
                stopping = true;
            } else if Instant::now() >= dispatch.expires {
                receipt.problem = Some("COMPARISON_EXPIRED".into());
            } else {
                // Start pipe owners before resuming the receiver so it cannot
                // block the command loop or outrun the output readers.
                match Pipes::start(&mut process, dispatch, gate.clone()) {
                    Ok(open) => {
                        pipes = Some(open);
                        if let Err(error) = process.resume() {
                            receipt.problem = Some(format!("COMPARISON_LAUNCH: {error}"));
                        }
                    }
                    Err(error) => receipt.problem = Some(format!("COMPARISON_PIPE_START: {error}")),
                }
            }
            while !stopping && receipt.problem.is_none() {
                if let Some(pipes) = &mut pipes
                    && let Err(error) = pipes.collect(&mut receipt.evidence)
                {
                    receipt.problem = Some(format!("COMPARISON_PIPE: {error}"));
                    break;
                }
                if let Some(problem) = receipt.evidence.problem() {
                    stopping = problem == "COMPARISON_SEND_CANCELLED";
                    receipt.problem = Some(problem.into());
                    break;
                }
                match process.child.try_wait() {
                    Ok(Some(exit)) => {
                        receipt.exit = Some(exit);
                        break;
                    }
                    Ok(None) => {}
                    Err(error) => {
                        receipt.problem = Some(format!("COMPARISON_WAIT: {error}"));
                        break;
                    }
                }
                stopping = gate.load(Ordering::SeqCst) == CANCELLED;
                if !stopping && started.elapsed() >= RUN_LIMIT {
                    receipt.problem = Some("COMPARISON_TIMEOUT".into());
                }
                if !stopping && receipt.problem.is_none() {
                    thread::sleep(POLL);
                }
            }

            // This also stops descendants holding any pipe ends after the direct
            // receiver has exited. No unrelated process shares this job.
            let terminated = process.terminate();
            let drain_by = Instant::now() + DRAIN;
            loop {
                if receipt.exit.is_none() {
                    match process.child.try_wait() {
                        Ok(exit) => receipt.exit = exit,
                        Err(error) => {
                            receipt
                                .problem
                                .get_or_insert(format!("COMPARISON_WAIT: {error}"));
                        }
                    }
                }
                let drained = pipes
                    .as_mut()
                    .map_or(Ok(true), |pipes| pipes.collect(&mut receipt.evidence));
                match drained {
                    Ok(true) if receipt.exit.is_some() => break,
                    Err(error) => {
                        receipt
                            .problem
                            .get_or_insert(format!("COMPARISON_PIPE: {error}"));
                    }
                    _ => {}
                }
                if Instant::now() >= drain_by {
                    receipt
                        .problem
                        .get_or_insert("COMPARISON_DRAIN_TIMEOUT".into());
                    break;
                }
                thread::sleep(POLL);
            }
            if let Err(error) = &terminated {
                receipt
                    .problem
                    .get_or_insert(format!("COMPARISON_STOP: {error}"));
            }
            receipt.stop_acknowledged = stopping
                && terminated.is_ok()
                && receipt.exit.and_then(|status| status.code())
                    == Some(JOB_TERMINATION_EXIT as i32);
            let evidence = &receipt.evidence;
            if let Some(problem) = evidence.problem() {
                receipt.problem.get_or_insert(problem.into());
            }
            if !evidence
                .transfer
                .as_ref()
                .is_some_and(|transfer| transfer.written == bytes.len())
            {
                receipt
                    .problem
                    .get_or_insert("COMPARISON_INCOMPLETE_INPUT".into());
            }
            if let Some(stdout) = evidence
                .stdout
                .as_ref()
                .filter(|stdout| stdout.problem.is_none())
            {
                receipt.report = report(&stdout.bytes);
                receipt.input_matches = receipt.report.as_ref().is_some_and(|report| {
                    report.input_sha256 == format!("{:x}", Sha256::digest(&bytes))
                });
            }
            receipt.elapsed = Some(started.elapsed());
            receipt
        }
    }
}

#[cfg(windows)]
pub use local::Comparison;

#[cfg(not(windows))]
pub struct Comparison;

#[cfg(not(windows))]
impl Comparison {
    pub fn new(_: &std::path::Path) -> Self {
        Self
    }

    pub fn attach_history(
        &mut self,
        _: std::rc::Rc<dyn aide_desktop::history::History>,
    ) -> std::io::Result<()> {
        Ok(())
    }

    pub fn sync_history(&mut self) -> std::io::Result<()> {
        Ok(())
    }

    pub fn prepare_revision(
        &mut self,
        _: (u64, u64),
        _: Option<[usize; 2]>,
        _: &str,
        out: &mut dyn std::io::Write,
    ) -> std::io::Result<()> {
        self.handle("", out)
    }
    pub fn revalidate_origins(&mut self, _: impl FnMut(u64, u64) -> bool) {}
    pub fn disclosure_failed(&mut self) {}
    pub fn invalidate_revision(&mut self, _: (u64, u64)) {}
    pub fn invalidate_context(&mut self, _: impl Fn(&std::path::Path) -> bool) {}

    pub fn invalidate_sensitive_binding(&mut self, _: &str) {}

    pub fn handle(&mut self, _: &str, out: &mut dyn std::io::Write) -> std::io::Result<()> {
        writeln!(
            out,
            "COMPARISON_UNAVAILABLE: Local comparisons require Windows."
        )
    }
}
