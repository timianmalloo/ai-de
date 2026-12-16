use aide_desktop::scan_scope::{hold_directory, is_link, require_public_directory};
use serde_json::Value;
use std::cell::{Cell, OnceCell};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub(super) const DOCUMENT_LIMIT: usize = 2 * 1024 * 1024;
const LOG_LIMIT: usize = 8 * 1024 * 1024;
const ROW_LIMIT: usize = 256 * 1024;
const MAX_ROWS: usize = 32_768;
const READ_BUDGET: usize = 32 * 1024 * 1024;
const GIT_BUDGET: Duration = Duration::from_secs(6);

#[derive(Clone, Copy, Debug)]
pub(super) enum Problem {
    Scope,
    Read,
    Limit,
    Record,
    Binding,
    Git,
}

impl Problem {
    pub(super) fn code(self) -> &'static str {
        match self {
            Self::Scope => "COORD-SCOPE",
            Self::Read => "COORD-READ",
            Self::Limit => "COORD-LIMIT",
            Self::Record => "COORD-BAD-RECORD",
            Self::Binding => "COORD-BINDING",
            Self::Git => "COORD-GIT-NOT-CHECKED",
        }
    }
}

pub(super) type ReadResult<T> = Result<Option<T>, Problem>;

pub(super) struct Row {
    pub(super) line: usize,
    pub(super) value: Value,
}

pub(super) fn id(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 160
        && !text.starts_with('.')
        && !text.ends_with('.')
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        && !device_name(text)
}

fn device_name(text: &str) -> bool {
    let base = text.split('.').next().unwrap_or("").to_ascii_uppercase();
    ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"].contains(&base.as_str())
        || ["COM", "LPT"].iter().any(|prefix| {
            base.strip_prefix(prefix).is_some_and(|suffix| {
                matches!(
                    suffix,
                    "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                )
            })
        })
}

pub(super) fn relative(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 1024
        && text.split('/').all(|part| {
            !part.is_empty()
                && part != "."
                && part != ".."
                && !part.ends_with(['.', ' '])
                && !device_name(part)
                && !part
                    .chars()
                    .any(|c| c.is_control() || "\\:<>|\"?*".contains(c))
        })
}

fn io_problem(error: io::Error) -> Problem {
    match error.kind() {
        io::ErrorKind::InvalidInput | io::ErrorKind::PermissionDenied => Problem::Scope,
        _ => Problem::Read,
    }
}

pub(super) struct Reader<'a> {
    pub(super) workspace: &'a Path,
    pub(super) files: Cell<usize>,
    pub(super) bytes: Cell<usize>,
    pub(super) git_reads: Cell<usize>,
    common: OnceCell<Result<PathBuf, Problem>>,
    started: Instant,
}

impl<'a> Reader<'a> {
    pub(super) fn new(workspace: &'a Path) -> Self {
        Self {
            workspace,
            files: Cell::new(0),
            bytes: Cell::new(0),
            git_reads: Cell::new(0),
            common: OnceCell::new(),
            started: Instant::now(),
        }
    }

    pub(super) fn read(&self, root: &Path, path: &str, limit: usize) -> ReadResult<Vec<u8>> {
        if !relative(path) {
            return Err(Problem::Scope);
        }
        let full = root.join(path);
        let parent = full.parent().ok_or(Problem::Scope)?;
        require_public_directory(parent).map_err(io_problem)?;
        // Keep each ancestor pinned on Windows while opening and reading the leaf.
        let mut guards = Vec::new();
        for directory in parent.ancestors().collect::<Vec<_>>().into_iter().rev() {
            match hold_directory(directory) {
                Ok(guard) => guards.push(guard),
                Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
                Err(error) => return Err(io_problem(error)),
            }
        }
        require_public_directory(parent).map_err(io_problem)?;
        let before = match fs::symlink_metadata(&full) {
            Ok(info) if info.is_file() && !is_link(&info) => info,
            Ok(_) => return Err(Problem::Scope),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(io_problem(error)),
        };
        let limit = limit.min(READ_BUDGET.saturating_sub(self.bytes.get()));
        if before.len() > limit as u64 {
            return Err(Problem::Limit);
        }
        #[cfg(windows)]
        let file = aide_desktop::scan_scope::windows_open()
            .read(true)
            .open(&full);
        #[cfg(not(windows))]
        let file = fs::File::open(&full);
        let file = file.map_err(io_problem)?;
        let opened = file.metadata().map_err(io_problem)?;
        if !opened.is_file() || is_link(&opened) || !same_file(&before, &opened) {
            return Err(Problem::Scope);
        }
        let mut data = Vec::new();
        (&file)
            .take(limit as u64 + 1)
            .read_to_end(&mut data)
            .map_err(io_problem)?;
        if data.len() > limit {
            return Err(Problem::Limit);
        }
        let after = file.metadata().map_err(io_problem)?;
        if data.len() as u64 != after.len() || opened.modified().ok() != after.modified().ok() {
            return Err(Problem::Read);
        }
        self.files.set(self.files.get() + 1);
        self.bytes.set(self.bytes.get() + data.len());
        Ok(Some(data))
    }

    pub(super) fn doc(&self, root: &Path, path: &str) -> ReadResult<Value> {
        self.read(root, path, DOCUMENT_LIMIT)?
            .map(|bytes| object(&bytes))
            .transpose()
    }

    pub(super) fn log(&self, root: &Path, path: &str) -> ReadResult<Vec<Row>> {
        let Some(bytes) = self.read(root, path, LOG_LIMIT)? else {
            return Ok(None);
        };
        let mut rows = Vec::new();
        for (line, data) in bytes.split(|&b| b == b'\n').enumerate() {
            if data.iter().all(u8::is_ascii_whitespace) {
                continue;
            }
            if data.len() > ROW_LIMIT || rows.len() == MAX_ROWS {
                return Err(Problem::Limit);
            }
            rows.push(Row {
                line: line + 1,
                value: object(data)?,
            });
        }
        Ok(Some(rows))
    }

    pub(super) fn common(&self) -> Result<PathBuf, Problem> {
        self.common
            .get_or_init(|| self.git_common_directory())
            .clone()
    }

    fn git_common_directory(&self) -> Result<PathBuf, Problem> {
        let workspace = std::path::absolute(self.workspace).map_err(io_problem)?;
        require_public_directory(&workspace).map_err(io_problem)?;
        let marker = workspace.join(".git");
        let info = fs::symlink_metadata(&marker).map_err(io_problem)?;
        if is_link(&info) {
            return Err(Problem::Scope);
        }
        let common = if info.is_dir() {
            marker
        } else if info.is_file() {
            // Accept the standard linked-worktree layout only after checking its
            // backlink, before giving Git a directory or reading the primary ledger.
            let pointer = self.git_pointer(&workspace, ".git")?;
            let admin = local_absolute(pointer.strip_prefix("gitdir: ").ok_or(Problem::Scope)?)?;
            let worktrees = admin
                .parent()
                .filter(|path| named(path, "worktrees"))
                .ok_or(Problem::Scope)?;
            let common = worktrees
                .parent()
                .filter(|path| named(path, ".git"))
                .ok_or(Problem::Scope)?;
            if self.git_pointer(&admin, "commondir")? != "../.." {
                return Err(Problem::Scope);
            }
            let backlink = local_absolute(&self.git_pointer(&admin, "gitdir")?)?;
            if fs::canonicalize(backlink).map_err(io_problem)?
                != fs::canonicalize(marker).map_err(io_problem)?
            {
                return Err(Problem::Scope);
            }
            common.to_path_buf()
        } else {
            return Err(Problem::Scope);
        };
        require_public_directory(&common).map_err(io_problem)?;
        hold_directory(&common).map_err(io_problem)?;
        match fs::symlink_metadata(common.join("commondir")) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(common),
            _ => Err(Problem::Scope),
        }
    }

    fn git_pointer(&self, root: &Path, path: &str) -> Result<String, Problem> {
        let bytes = self.read(root, path, 4096)?.ok_or(Problem::Scope)?;
        let value = std::str::from_utf8(&bytes)
            .map_err(|_| Problem::Scope)?
            .trim_end_matches(['\r', '\n']);
        if value.chars().any(char::is_control) {
            return Err(Problem::Scope);
        }
        Ok(value.to_owned())
    }

    pub(super) fn git(
        &self,
        args: &[&str],
        input: Option<Vec<u8>>,
        limit: usize,
    ) -> Result<GitReply, Problem> {
        let budget = GIT_BUDGET
            .saturating_sub(self.started.elapsed())
            .min(Duration::from_secs(3));
        if budget.is_zero() {
            return Err(Problem::Limit);
        }
        let workspace = std::path::absolute(self.workspace).map_err(io_problem)?;
        let common = self.common()?;
        let _guard = hold_directory(&common).map_err(io_problem)?;
        let git = git_program(&workspace).ok_or(Problem::Git)?;
        let mut command = Command::new(&git);
        command
            .current_dir(git.parent().ok_or(Problem::Git)?)
            .arg("--git-dir")
            .arg(&common)
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .stdin(if input.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            });
        for (key, _) in std::env::vars_os() {
            if key
                .to_string_lossy()
                .to_ascii_uppercase()
                .starts_with("GIT_")
            {
                command.env_remove(key);
            }
        }
        command
            .env("GIT_NO_LAZY_FETCH", "1")
            .env("GIT_NO_REPLACE_OBJECTS", "1")
            .env("GIT_ALLOW_PROTOCOL", "")
            .env("GIT_OPTIONAL_LOCKS", "0")
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env(
                "GIT_CONFIG_GLOBAL",
                if cfg!(windows) { "NUL" } else { "/dev/null" },
            );
        self.git_reads.set(self.git_reads.get() + 1);
        let mut child = command.spawn().map_err(|_| Problem::Git)?;
        let stdout = child.stdout.take().expect("stdout was piped");
        let output = std::thread::spawn(move || {
            let mut data = Vec::new();
            stdout
                .take(limit as u64 + 1)
                .read_to_end(&mut data)
                .map(|_| data)
        });
        let writer = input.map(|bytes| {
            let mut stdin = child.stdin.take().expect("input was piped");
            std::thread::spawn(move || stdin.write_all(&bytes))
        });
        let start = Instant::now();
        let code = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status.code(),
                Ok(None) if start.elapsed() < budget => {
                    std::thread::sleep(Duration::from_millis(10));
                }
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(Problem::Git);
                }
            }
        };
        if let Some(writer) = writer {
            writer
                .join()
                .map_err(|_| Problem::Git)?
                .map_err(|_| Problem::Git)?;
        }
        let data = output
            .join()
            .map_err(|_| Problem::Git)?
            .map_err(|_| Problem::Git)?;
        if data.len() > limit {
            return Err(Problem::Limit);
        }
        Ok(GitReply { code, data })
    }
}

fn local_absolute(value: &str) -> Result<PathBuf, Problem> {
    let path = PathBuf::from(value);
    if !path.is_absolute()
        || path
            .components()
            .any(|part| matches!(part, Component::ParentDir))
    {
        return Err(Problem::Scope);
    }
    require_public_directory(path.parent().ok_or(Problem::Scope)?).map_err(io_problem)?;
    Ok(path)
}

fn named(path: &Path, name: &str) -> bool {
    path.file_name()
        .is_some_and(|part| part.eq_ignore_ascii_case(name))
}

fn same_file(_before: &fs::Metadata, _opened: &fs::Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        _before.dev() == _opened.dev() && _before.ino() == _opened.ino()
    }
    #[cfg(not(unix))]
    {
        true
    }
}

fn git_program(workspace: &Path) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    let executable = if cfg!(windows) { "git.exe" } else { "git" };
    let canonical_workspace = fs::canonicalize(workspace).ok()?;
    std::env::split_paths(&path)
        .filter(|directory| directory.is_absolute())
        .filter_map(|directory| fs::canonicalize(directory.join(executable)).ok())
        .find(|program| program.is_file() && !program.starts_with(&canonical_workspace))
}

pub(super) struct GitReply {
    pub(super) code: Option<i32>,
    pub(super) data: Vec<u8>,
}

impl GitReply {
    pub(super) fn success_text(self) -> Result<String, Problem> {
        if self.code != Some(0) {
            return Err(Problem::Git);
        }
        let text = String::from_utf8(self.data).map_err(|_| Problem::Git)?;
        Ok(text.trim_end_matches(['\r', '\n']).to_owned())
    }
}

pub(super) fn object(data: &[u8]) -> Result<Value, Problem> {
    let value: Value = serde_json::from_slice(data).map_err(|_| Problem::Record)?;
    if value.is_object() {
        Ok(value)
    } else {
        Err(Problem::Record)
    }
}
