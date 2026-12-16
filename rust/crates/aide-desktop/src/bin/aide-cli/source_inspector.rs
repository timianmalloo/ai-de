use crate::monitor::{Notice, excluded_scope_directory};
use aide_desktop::scan_scope::{excluded_directory, has_dotnet_project, hold_directory};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    fs,
    io::{self, Read, Write},
    path::{Component, Path, PathBuf},
    time::{Duration, Instant},
};
use tree_sitter::{Node, ParseOptions, Parser};
#[path = "source_inspector/retained.rs"]
mod retained;
#[path = "source_inspector/suggestions.rs"]
pub(crate) mod suggestions;

const MAX_DEPTH: usize = 20;
const MAX_ENTRIES: usize = 10_000;
const MAX_FILES: usize = 2_000;
const MAX_PATH: usize = 1_024;
const MAX_BYTES: usize = 2_000_000;
const MAX_TOTAL_BYTES: usize = 32_000_000;
const MAX_SNAPSHOTS: usize = 8;
const MAX_OUTPUT: usize = 1_000_000;
const MAX_SPAN: usize = 64_000;
const MAX_NAME: usize = 384;
const MAX_SYNTAX_DEPTH: usize = 128;
const MAX_FILE_NODES: usize = 150_000;
const MAX_NODES: usize = 750_000;
// The full src fixture emits about 36,250 facts. Keep a fixed ceiling
// above that census while retaining the separate node and time bounds.
const MAX_FACTS: usize = 40_000;
const HELP: &str = "understand: inspect [PATH] | refresh | edges SNAPSHOT [PATH] | graph SNAPSHOT [PATH] | source SNAPSHOT EDGE | help\nText search: understand TEXT [PATH]\n";

pub struct Inspector {
    root: PathBuf,
    snapshots: VecDeque<Snapshot>,
}

// One capture owns the bytes and omissions behind every relationship projection.
struct Snapshot {
    id: String,
    scope: PathBuf,
    stale: bool,
    inputs: Inputs,
    source_digest: String,
    definitions: Vec<Definition>,
    parsed: usize,
    unbound: usize,
    edges: Vec<Edge>,
}

struct Edge {
    relation: &'static str,
    language: Language,
    call: Span,
    target: Span,
    spelling: String,
    symbol: String,
}

#[derive(Clone, Copy)]
enum Language {
    CSharp,
    Rust,
    Python,
    TypeScript,
    Tsx,
    Xaml,
}

impl Language {
    fn from_path(path: &Path) -> Option<Self> {
        match path.extension()?.to_str()? {
            "cs" => Some(Self::CSharp),
            "rs" => Some(Self::Rust),
            "py" => Some(Self::Python),
            "ts" => Some(Self::TypeScript),
            "tsx" => Some(Self::Tsx),
            "xaml" => Some(Self::Xaml),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::CSharp => "csharp",
            Self::Rust => "rust",
            Self::Python => "python",
            Self::TypeScript | Self::Tsx => "typescript",
            Self::Xaml => "xaml",
        }
    }
}

#[derive(Clone, Copy)]
struct Span {
    file: usize,
    start: usize,
    end: usize,
    first_line: usize,
    last_line: usize,
}

impl Span {
    fn of(file: usize, node: Node<'_>) -> Self {
        let end = node.end_position();
        Self {
            file,
            start: node.start_byte(),
            end: node.end_byte(),
            first_line: node.start_position().row + 1,
            last_line: end.row + usize::from(end.column != 0),
        }
    }

    fn location(self, inputs: &Inputs) -> String {
        format!(
            "{}:{}-{}",
            display_path(&inputs.files[self.file].path),
            self.first_line,
            self.last_line
        )
    }
}

#[derive(Default)]
struct Inputs {
    files: Vec<CapturedFile>,
    omissions: Vec<Omission>,
    directories: BTreeSet<PathBuf>,
}

struct CapturedFile {
    path: PathBuf,
    bytes: Vec<u8>,
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Omission {
    path: PathBuf,
    reason: &'static str,
}

impl Inputs {
    fn omit(&mut self, path: &Path, reason: &'static str) {
        self.omissions.push(Omission {
            path: path.into(),
            reason,
        });
    }

    fn digest(&self, scope: &Path) -> String {
        fn frame(hash: &mut Sha256, tag: u8, bytes: &[u8]) {
            hash.update([tag]);
            hash.update((bytes.len() as u64).to_le_bytes());
            hash.update(bytes);
        }

        let mut hash = Sha256::new();
        hash.update(b"aide-source-snapshot-v2\0");
        frame(&mut hash, b'S', scope.as_os_str().as_encoded_bytes());
        for dir in &self.directories {
            frame(&mut hash, b'D', dir.as_os_str().as_encoded_bytes());
        }
        for file in &self.files {
            frame(&mut hash, b'F', file.path.as_os_str().as_encoded_bytes());
            frame(&mut hash, b'B', &file.bytes);
        }
        for omission in &self.omissions {
            frame(
                &mut hash,
                b'O',
                omission.path.as_os_str().as_encoded_bytes(),
            );
            frame(&mut hash, b'R', omission.reason.as_bytes());
        }
        format!("{:x}", hash.finalize())
    }
}

impl Inspector {
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_owned(),
            snapshots: VecDeque::new(),
        }
    }

    pub fn invalidate(&mut self, notice: &Notice) {
        for snapshot in &mut self.snapshots {
            snapshot.stale |= notice.affected(&snapshot.scope);
        }
    }

    /// Mark cached captures stale if monitoring restarts or misses changes.
    pub fn mark_stale(&mut self) {
        for snapshot in &mut self.snapshots {
            snapshot.stale = true;
        }
    }

    pub fn handle(&mut self, args: &str, out: &mut dyn Write) -> io::Result<()> {
        let (verb, rest) = split_word(args);
        match verb {
            "" | "help" | "-h" | "--help" => out.write_all(HELP.as_bytes()),
            "inspect" => self.inspect(rest, out),
            "refresh" if rest.is_empty() => self.refresh(out),
            "refresh" => writeln!(out, "Usage: understand refresh"),
            "edges" | "graph" => {
                let (id, path) = split_word(rest);
                let snapshot = match self.get(id) {
                    Ok(snapshot) => snapshot,
                    Err(message) => return writeln!(out, "{message}"),
                };
                let filter = match relative_path(path) {
                    Ok(path) => path,
                    Err(reason) => return writeln!(out, "Refused: {reason}"),
                };
                let filter = if filter.as_os_str().is_empty() {
                    &snapshot.scope
                } else {
                    &filter
                };
                if !snapshot.includes(filter) {
                    return writeln!(
                        out,
                        "Refused: path is outside captured coverage; run inspect PATH"
                    );
                }
                snapshot.render(filter, verb == "graph", out)
            }
            "source" => {
                let (id, edge) = split_word(rest);
                let snapshot = match self.get(id) {
                    Ok(snapshot) => snapshot,
                    Err(message) => return writeln!(out, "{message}"),
                };
                snapshot.source(edge, out)
            }
            _ => self.search(verb, rest, out),
        }
    }

    fn get(&self, id: &str) -> Result<&Snapshot, &'static str> {
        let latest = matches!(id, "" | "latest");
        let snapshot = if latest {
            self.snapshots.back()
        } else {
            self.snapshots.iter().find(|snapshot| snapshot.id == id)
        }
        .ok_or("Unavailable: unknown snapshot; run inspect")?;
        // A filtered edge can disclose a target outside the filter. The
        // snapshot header and omission census also describe the entire scope.
        Scanner::new(&self.root).authorize(&snapshot.scope, &snapshot.inputs)?;
        if latest && snapshot.stale {
            return Err(
                "Stale: run understand refresh, or use the explicit snapshot ID for history",
            );
        }
        Ok(snapshot)
    }

    fn load(&self, path: &str, out: &mut dyn Write) -> io::Result<Option<(PathBuf, Inputs)>> {
        let scope = match relative_path(path) {
            Ok(scope) => scope,
            Err(reason) => {
                writeln!(out, "Refused: {reason}")?;
                return Ok(None);
            }
        };
        match Scanner::new(&self.root).scan(&scope) {
            Ok(inputs) => Ok(Some((scope, inputs))),
            Err(reason) => {
                writeln!(out, "Refused: {reason}: {}", display_path(&scope))?;
                Ok(None)
            }
        }
    }

    fn inspect(&mut self, path: &str, out: &mut dyn Write) -> io::Result<()> {
        let Some((scope, inputs)) = self.load(path, out)? else {
            return Ok(());
        };
        self.retain(scope, inputs, out)
    }

    fn refresh(&mut self, out: &mut dyn Write) -> io::Result<()> {
        let Some(previous) = self.snapshots.back_mut() else {
            return writeln!(
                out,
                "Unavailable: no capture to refresh; run understand inspect"
            );
        };
        previous.stale = true;
        let scope = previous.scope.clone();
        match Scanner::new(&self.root).scan(&scope) {
            Ok(inputs) => self.retain(scope, inputs, out),
            Err(reason) => writeln!(out, "Refused: {reason}"),
        }
    }

    fn retain(&mut self, scope: PathBuf, inputs: Inputs, out: &mut dyn Write) -> io::Result<()> {
        let snapshot = Snapshot::capture(scope, inputs);
        match Scanner::new(&self.root).authorize(&snapshot.scope, &snapshot.inputs) {
            Ok(()) => {}
            Err(message) => return writeln!(out, "{message}"),
        }
        if let Some(position) = self.snapshots.iter().position(|old| old.id == snapshot.id) {
            self.snapshots.remove(position);
        }
        if self.snapshots.len() == MAX_SNAPSHOTS {
            self.snapshots.pop_front();
        }
        self.snapshots.push_back(snapshot);
        let snapshot = self.snapshots.back().expect("just retained this capture");
        snapshot.render(&snapshot.scope, false, out)
    }

    fn search(&self, query: &str, path: &str, out: &mut dyn Write) -> io::Result<()> {
        if query.len() > MAX_NAME {
            return writeln!(out, "Refused: text query exceeds {MAX_NAME} bytes");
        }
        let Some((scope, inputs)) = self.load(path, out)? else {
            return Ok(());
        };
        if let Err(message) = Scanner::new(&self.root).authorize(&scope, &inputs) {
            return writeln!(out, "{message}");
        }
        writeln!(out, "Text search: {}", escape(query))?;
        let mut rendered = LimitedOutput::new(out);
        let mut matches = 0;
        'files: for file in &inputs.files {
            let Ok(text) = std::str::from_utf8(&file.bytes) else {
                continue;
            };
            for (line, text) in text.lines().enumerate() {
                if text.contains(query) {
                    if matches == 100 {
                        rendered.truncated = true;
                        break 'files;
                    }
                    matches += 1;
                    rendered.line(&format!(
                        "{}:{}: {}",
                        display_path(&file.path),
                        line + 1,
                        escape(text)
                    ))?;
                }
            }
        }
        writeln!(
            rendered.out,
            "{matches} match(es); {} omission(s)",
            inputs.omissions.len()
        )?;
        render_omissions(&inputs.omissions, &mut rendered)?;
        rendered.finish()
    }
}

impl Snapshot {
    fn includes(&self, path: &Path) -> bool {
        path == self.scope
            || self.inputs.directories.contains(path)
            || self.inputs.files.iter().any(|file| file.path == path)
    }

    fn header(&self, out: &mut dyn Write) -> io::Result<()> {
        writeln!(
            out,
            "Snapshot: {} Scope: {}",
            self.id,
            display_path(&self.scope)
        )?;
        if self.stale {
            writeln!(out, "Stale snapshot; showing retained history.")?;
        }
        Ok(())
    }

    fn render(&self, filter: &Path, graph: bool, out: &mut dyn Write) -> io::Result<()> {
        self.header(out)?;
        let visible = || {
            self.edges.iter().enumerate().filter(|(_, edge)| {
                self.inputs.files[edge.call.file].path.starts_with(filter)
                    || self.inputs.files[edge.target.file].path.starts_with(filter)
            })
        };
        writeln!(
            out,
            "{}: {}; {} matching edges; Tree-sitter scoped call binding; {} parsed / {} captured files, {} bound / {} unbound calls, {} omission(s) in capture",
            if graph { "Graph" } else { "Edges" },
            display_path(filter),
            visible().count(),
            self.parsed,
            self.inputs.files.len(),
            self.edges.len(),
            self.unbound,
            self.inputs.omissions.len()
        )?;
        let mut rendered = LimitedOutput::new(out);
        let in_filter = |omission: &&Omission| {
            omission.path.starts_with(filter) || filter.starts_with(&omission.path)
        };
        let local = self.inputs.omissions.iter().filter(in_filter);
        let outside = self.inputs.omissions.len() - local.clone().count();
        if outside != 0 {
            writeln!(
                rendered.out,
                "{outside} omission(s) outside filter; see full snapshot"
            )?;
        }
        render_omissions(local, &mut rendered)?;
        for (index, edge) in visible() {
            rendered.line(&format!(
                "e{} {} {} {} [{}] -> {} [{}]",
                index + 1,
                edge.relation,
                edge.language.label(),
                edge.spelling,
                edge.call.location(&self.inputs),
                edge.symbol,
                edge.target.location(&self.inputs),
            ))?;
        }
        rendered.finish()
    }

    fn source(&self, edge_id: &str, out: &mut dyn Write) -> io::Result<()> {
        let edge = edge_id
            .strip_prefix('e')
            .filter(|id| !id.starts_with('0') && id.bytes().all(|byte| byte.is_ascii_digit()))
            .and_then(|id| id.parse::<usize>().ok())
            .and_then(|id| id.checked_sub(1))
            .and_then(|index| self.edges.get(index));
        let Some(edge) = edge else {
            return writeln!(out, "Unavailable: edge not in snapshot scope");
        };
        self.header(out)?;
        writeln!(
            out,
            "Edge: {edge_id} {} {}",
            edge.relation,
            edge.language.label()
        )?;
        for (label, span) in [("Call", edge.call), ("Target", edge.target)] {
            writeln!(out, "{label}: {}", span.location(&self.inputs))?;
            let source = &self.inputs.files[span.file].bytes[span.start..span.end];
            let source = std::str::from_utf8(source).expect("validated parser input and span");
            // Preserve source layout and escape terminal control codes visibly.
            let mut safe = String::with_capacity(source.len());
            let mut chars = source.chars().peekable();
            while let Some(ch) = chars.next() {
                let crlf = ch == '\r' && chars.peek() == Some(&'\n');
                if !ch.is_control() || matches!(ch, '\n' | '\t') || crlf {
                    safe.push(ch);
                } else {
                    safe.extend(ch.escape_default());
                }
            }
            writeln!(out, "{safe}")?;
        }
        Ok(())
    }
}

struct LimitedOutput<'a> {
    out: &'a mut dyn Write,
    remaining: usize,
    truncated: bool,
}

impl<'a> LimitedOutput<'a> {
    fn new(out: &'a mut dyn Write) -> Self {
        Self {
            out,
            remaining: MAX_OUTPUT,
            truncated: false,
        }
    }

    fn line(&mut self, line: &str) -> io::Result<()> {
        if line.len() >= self.remaining {
            self.truncated = true;
        } else {
            self.remaining -= line.len() + 1;
            writeln!(self.out, "{line}")?;
        }
        Ok(())
    }

    fn finish(self) -> io::Result<()> {
        if self.truncated {
            writeln!(self.out, "Output truncated; inspect a narrower scope")?;
        }
        Ok(())
    }
}

fn render_omissions<'a>(
    omissions: impl IntoIterator<Item = &'a Omission>,
    out: &mut LimitedOutput<'_>,
) -> io::Result<()> {
    for omission in omissions {
        out.line(&format!(
            "Omission: {}:{}",
            omission.reason,
            display_path(&omission.path)
        ))?;
    }
    Ok(())
}

struct Scanner<'a> {
    root: &'a Path,
    inputs: Inputs,
    entries_left: usize,
    files_left: usize,
    bytes_left: usize,
}

impl<'a> Scanner<'a> {
    fn new(root: &'a Path) -> Self {
        Self {
            root,
            inputs: Inputs::default(),
            entries_left: MAX_ENTRIES,
            files_left: MAX_FILES,
            bytes_left: MAX_TOTAL_BYTES,
        }
    }

    fn scan(mut self, scope: &Path) -> Result<Inputs, &'static str> {
        let meta = self.validate(scope)?;
        self.validate_selected_scope(scope, &meta)?;
        self.visit(scope, meta, 0);
        self.inputs.files.sort_by(|a, b| a.path.cmp(&b.path));
        self.inputs.omissions.sort();
        Ok(self.inputs)
    }

    fn authorize(&self, scope: &Path, inputs: &Inputs) -> Result<(), &'static str> {
        const REFUSED: &str = "Refused: captured scope is no longer available for disclosure";
        let meta = self.validate(scope).map_err(|_| REFUSED)?;
        self.validate_selected_scope(scope, &meta)
            .map_err(|_| REFUSED)?;
        let root = std::path::absolute(self.root).map_err(|_| REFUSED)?;
        let mut checked = BTreeSet::new();
        // On Windows keep validated directories open until authorization ends
        // so their names cannot be replaced by junctions between file opens.
        let mut guards = Vec::new();
        let mut authorize_directory = |path: &Path| {
            let pending: Vec<_> = path
                .ancestors()
                // The portable path has no directory pin, so recheck ancestors
                // before each open as in capture.
                .take_while(|dir| dir.has_root() && !(cfg!(windows) && checked.contains(*dir)))
                .collect();
            for dir in pending.into_iter().rev() {
                let guard = hold_directory(dir).map_err(|_| REFUSED)?;
                if state_store(dir).map_err(|_| REFUSED)? {
                    return Err(REFUSED);
                }
                if cfg!(windows) {
                    checked.insert(dir.to_owned());
                    guards.push(guard);
                }
            }
            Ok(())
        };
        for dir in &inputs.directories {
            authorize_directory(&root.join(dir))?;
            if self.excluded_scope_entry(dir).map_err(|_| REFUSED)? {
                return Err(REFUSED);
            }
        }
        // Reopen for permission only. Never substitute current bytes for a
        // captured span or invalidate an authorized snapshot on a dirty edit.
        for file in &inputs.files {
            let path = root.join(&file.path);
            authorize_directory(path.parent().ok_or(REFUSED)?)?;
            let meta = checked_metadata(&path).map_err(|_| REFUSED)?;
            open_source(&path, meta).map_err(|_| REFUSED)?;
        }
        Ok(())
    }

    fn validate_selected_scope(
        &self,
        scope: &Path,
        meta: &fs::Metadata,
    ) -> Result<(), &'static str> {
        if scope
            .file_name()
            .is_some_and(|name| name.eq_ignore_ascii_case(".git"))
        {
            return Err("excluded entry");
        }
        let ancestors = scope.ancestors().skip(usize::from(!meta.is_dir()));
        for dir in ancestors {
            if self.excluded_scope_entry(dir)? {
                return Err("excluded directory");
            }
        }
        Ok(())
    }

    fn excluded_scope_entry(&self, dir: &Path) -> Result<bool, &'static str> {
        match (dir.parent(), dir.file_name()) {
            (Some(parent), Some(name)) => excluded_scope_directory(&self.root.join(parent), name)
                .map_err(|_| "unreadable directory scope"),
            _ => Ok(false),
        }
    }

    fn validate(&self, path: &Path) -> Result<fs::Metadata, &'static str> {
        // Do not canonicalize away a junction above a selected workspace.
        let absolute = std::path::absolute(self.root)
            .map_err(|_| "unreadable")?
            .join(path);
        let parents: Vec<_> = absolute
            .ancestors()
            .skip(1)
            .filter(|p| p.has_root())
            .collect();
        for parent in parents.into_iter().rev() {
            if !checked_metadata(parent)?.is_dir() {
                return Err("not a directory");
            }
            if state_store(parent)? {
                return Err("state-store");
            }
        }
        let metadata = checked_metadata(&absolute)?;
        if metadata.is_dir() && state_store(&absolute)? {
            return Err("state-store");
        }
        Ok(metadata)
    }

    fn visit(&mut self, path: &Path, meta: fs::Metadata, depth: usize) {
        if meta.is_dir() {
            self.walk(path, depth);
        } else if meta.is_file() {
            self.read(path, meta);
        } else {
            self.inputs.omit(path, "unsupported-entry");
        }
    }

    fn walk(&mut self, path: &Path, depth: usize) {
        if depth >= MAX_DEPTH {
            return self.inputs.omit(path, "depth-limit");
        }
        match self.validate(path) {
            Ok(meta) if meta.is_dir() => {}
            Ok(_) => return self.inputs.omit(path, "unsupported-entry"),
            Err(reason) => return self.inputs.omit(path, reason),
        }
        let Ok(entries) = fs::read_dir(self.root.join(path)) else {
            return self.inputs.omit(path, "unreadable-directory");
        };
        // When a directory exceeds the remaining census budget, omit the whole
        // directory. Filesystem enumeration order cannot pick the retained subset.
        let mut children = Vec::new();
        for entry in entries {
            if self.entries_left == 0 {
                return self.inputs.omit(path, "entry-limit");
            }
            self.entries_left -= 1;
            match entry {
                Ok(entry) => children.push(entry),
                Err(_) => self.inputs.omit(path, "directory-entry-error"),
            }
        }
        match self.validate(path) {
            Ok(meta) if meta.is_dir() => self.inputs.directories.insert(path.to_owned()),
            Ok(_) => return self.inputs.omit(path, "unsupported-entry"),
            Err(reason) => return self.inputs.omit(path, reason),
        };
        let Ok(dotnet_project) = has_dotnet_project(&children) else {
            return self.inputs.omit(path, "directory-entry-error");
        };
        children.sort_by_cached_key(fs::DirEntry::file_name);
        for entry in children {
            let name = entry.file_name();
            let child = path.join(&name);
            if name.eq_ignore_ascii_case(".git") {
                self.inputs.omit(&child, "excluded-directory");
                continue;
            }
            if child.as_os_str().len() > MAX_PATH {
                self.inputs.omit(&child, "path-limit");
                continue;
            }
            let meta = match checked_metadata(&self.root.join(&child)) {
                Ok(meta) => meta,
                Err(reason) => {
                    self.inputs.omit(&child, reason);
                    continue;
                }
            };
            if meta.is_dir()
                && (name.eq_ignore_ascii_case("obj") || excluded_directory(&name, dotnet_project))
            {
                self.inputs.omit(&child, "excluded-directory");
            } else {
                self.visit(&child, meta, depth + 1);
            }
        }
    }

    fn read(&mut self, path: &Path, meta: fs::Metadata) {
        if self.files_left == 0 {
            return self.inputs.omit(path, "file-limit");
        }
        self.files_left -= 1;
        if meta.len() > MAX_BYTES as u64 {
            return self.inputs.omit(path, "oversize");
        }
        if meta.len() > self.bytes_left as u64 || self.bytes_left == 0 {
            return self.inputs.omit(path, "total-byte-limit");
        }
        let file = match self
            .validate(path)
            .and_then(|meta| open_source(&self.root.join(path), meta))
        {
            Ok(file) => file,
            Err(reason) => return self.inputs.omit(path, reason),
        };
        let budget = self.bytes_left.min(MAX_BYTES);
        let mut bytes = Vec::new();
        let result = file.take(budget as u64 + 1).read_to_end(&mut bytes);
        self.bytes_left = self.bytes_left.saturating_sub(bytes.len());
        if result.is_err() {
            self.inputs.omit(path, "unreadable");
        } else if bytes.len() > budget {
            self.inputs.omit(
                path,
                if budget == MAX_BYTES {
                    "oversize"
                } else {
                    "total-byte-limit"
                },
            );
        } else {
            self.inputs.files.push(CapturedFile {
                path: path.into(),
                bytes,
            });
        }
    }
}

fn open_source(path: &Path, meta: fs::Metadata) -> Result<fs::File, &'static str> {
    if !meta.is_file() {
        return Err("unsupported-entry");
    }
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_FLAG_OPEN_REPARSE_POINT opens the leaf itself if it was replaced.
        options.custom_flags(0x0020_0000);
    }
    let file = options.open(path).map_err(|_| "unreadable")?;
    if !file
        .metadata()
        .is_ok_and(|meta| meta.is_file() && !is_link(&meta))
    {
        return Err("unsupported-entry");
    }
    Ok(file)
}

fn checked_metadata(path: &Path) -> Result<fs::Metadata, &'static str> {
    let meta = fs::symlink_metadata(path).map_err(|_| "unreadable")?;
    if is_link(&meta) {
        Err("link")
    } else {
        Ok(meta)
    }
}

fn is_link(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // FILE_ATTRIBUTE_REPARSE_POINT includes Windows junctions.
        meta.file_attributes() & 0x400 != 0 || meta.file_type().is_symlink()
    }
    #[cfg(not(windows))]
    meta.file_type().is_symlink()
}

fn state_store(dir: &Path) -> Result<bool, &'static str> {
    match fs::symlink_metadata(dir.join("store.lock")) {
        Ok(_) => Ok(true),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(_) => Err("unreadable store marker"),
    }
}

fn relative_path(raw: &str) -> Result<PathBuf, &'static str> {
    let raw = raw
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or(raw);
    if raw.len() > MAX_PATH {
        return Err("path-limit");
    }
    let mut path = PathBuf::new();
    for component in Path::new(raw).components() {
        match component {
            Component::CurDir => {}
            Component::Normal(name) => {
                #[cfg(windows)]
                if name.to_string_lossy().ends_with([' ', '.'])
                    || name.to_string_lossy().contains(':')
                {
                    return Err("invalid path component");
                }
                path.push(name);
            }
            _ => return Err("scope escapes workspace"),
        }
    }
    if path.components().count() > MAX_DEPTH {
        return Err("depth-limit");
    }
    Ok(path)
}

fn split_word(text: &str) -> (&str, &str) {
    let text = text.trim();
    let (word, rest) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
    (word, rest.trim())
}

fn display_path(path: &Path) -> String {
    let path = path.to_string_lossy();
    if path.is_empty() {
        return ".".into();
    }
    #[cfg(windows)]
    let path = path.replace('\\', "/");
    escape(&path)
}

fn escape(text: &str) -> String {
    text.chars()
        .map(|ch| if ch.is_control() { '�' } else { ch })
        .collect()
}

#[derive(Default)]
struct Facts {
    retained: retained::Facts,
    cs_types: BTreeSet<String>,
    cs_methods: Vec<(CsKey, Definition)>,
    cs_shadows: BTreeSet<String>,
    cs_global_aliases: BTreeSet<String>,
    cs_calls: Vec<CsCall>,
    rust_modules: Vec<ModDecl>,
    rust_functions: Vec<(RustModule, String, Definition)>,
    rust_calls: Vec<RustCall>,
    rust_shadows: BTreeSet<String>,
    unknown_calls: usize,
}

#[derive(Clone)]
struct Definition {
    span: Span,
    symbol: String,
    arity: Option<usize>,
    is_static: bool,
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum CsKey {
    Method(String),
    Local(usize, usize, String),
}

#[derive(Default)]
struct CsContext {
    namespace: String,
    owner: String,
    blocks: Vec<usize>,
}

struct CsCall {
    span: Span,
    context: CsContext,
    spelling: String,
    global: bool,
    arity: usize,
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct RustModule {
    file: usize,
    inline: Vec<String>,
}

struct ModDecl {
    parent: RustModule,
    name: String,
    inline: bool,
    conventional: bool,
}

struct RustCall {
    module: RustModule,
    span: Span,
    spelling: String,
    arity: usize,
}

impl Snapshot {
    fn capture(scope: PathBuf, mut inputs: Inputs) -> Self {
        let source_digest = inputs.digest(&scope);
        let capture_deadline = Instant::now() + Duration::from_secs(5);
        let mut syntax_left = MAX_NODES;
        let mut facts_left = MAX_FACTS;
        let mut parsed = 0;
        let mut unbound = 0;
        let mut indexed = BTreeMap::new();
        for file in 0..inputs.files.len() {
            let input = &inputs.files[file];
            let result = match Language::from_path(&input.path) {
                Some(language) => index_file(
                    file,
                    &input.bytes,
                    language,
                    capture_deadline,
                    &mut syntax_left,
                    facts_left,
                ),
                None => Err("unsupported"),
            };
            match result {
                Ok((facts, fact_count)) => {
                    facts_left -= fact_count;
                    parsed += 1;
                    unbound += facts.unknown_calls;
                    indexed.insert(file, facts);
                }
                Err(reason) => inputs.omissions.push(Omission {
                    path: input.path.clone(),
                    reason,
                }),
            }
        }

        let mut edges = Vec::new();
        for (file, _) in &indexed {
            let reason = match Language::from_path(&inputs.files[*file].path) {
                Some(Language::Python) => "python-static-subset",
                Some(Language::TypeScript | Language::Tsx) => "typescript-static-subset",
                Some(Language::Xaml) => "xaml-event-connections-only",
                _ => continue,
            };
            inputs.omissions.push(Omission {
                path: inputs.files[*file].path.clone(),
                reason,
            });
        }
        retained::resolve(&inputs, &indexed, &mut edges, &mut unbound);
        {
            let cs = CsBindings::new(&indexed);
            let rust = RustBindings::new(&inputs, &indexed);
            for facts in indexed.values() {
                for call in &facts.cs_calls {
                    if let Some(target) = cs.target(call, &facts.cs_shadows) {
                        edges.push(edge(Language::CSharp, call.span, &call.spelling, target));
                    } else {
                        unbound += 1;
                    }
                }
                for call in &facts.rust_calls {
                    if let Some(target) = rust.target(call, &facts.rust_shadows) {
                        edges.push(edge(Language::Rust, call.span, &call.spelling, target));
                    } else {
                        unbound += 1;
                    }
                }
            }
        }
        edges.retain(|edge| {
            if span_fits(edge.call) && span_fits(edge.target) {
                true
            } else {
                inputs.omissions.push(Omission {
                    path: inputs.files[edge.call.file].path.clone(),
                    reason: "source-span-limit",
                });
                false
            }
        });
        edges.sort_by_key(|edge| (edge.call.file, edge.call.start, edge.call.end));
        inputs.omissions.sort();
        inputs.omissions.dedup();
        let definitions = indexed
            .into_values()
            .flat_map(|facts| {
                facts
                    .cs_methods
                    .into_iter()
                    .map(|(_, d)| d)
                    .chain(facts.rust_functions.into_iter().map(|(_, _, d)| d))
                    .chain(facts.retained.definitions)
            })
            .collect();
        let id = inputs.digest(&scope);
        Self {
            id,
            scope,
            stale: false,
            source_digest,
            definitions,
            inputs,
            parsed,
            unbound,
            edges,
        }
    }
}

fn span_fits(span: Span) -> bool {
    span.end - span.start <= MAX_SPAN
}

fn edge(language: Language, call: Span, spelling: &str, target: &Definition) -> Edge {
    Edge {
        relation: "calls",
        language,
        call,
        target: target.span,
        spelling: spelling.into(),
        symbol: target.symbol.clone(),
    }
}

fn index_file(
    file: usize,
    bytes: &[u8],
    language: Language,
    capture_deadline: Instant,
    syntax_left: &mut usize,
    fact_limit: usize,
) -> Result<(Facts, usize), &'static str> {
    if *syntax_left == 0 || fact_limit == 0 {
        return Err("index-limit");
    }
    let deadline = capture_deadline.min(Instant::now() + Duration::from_millis(300));
    if Instant::now() >= deadline {
        return Err("parse-time-limit");
    }
    std::str::from_utf8(bytes).map_err(|_| "invalid-utf8")?;
    if matches!(language, Language::Xaml) {
        return retained::xml(file, bytes, deadline, syntax_left, fact_limit);
    }
    let mut parser = Parser::new();
    let grammar = match language {
        Language::CSharp => tree_sitter_c_sharp::LANGUAGE.into(),
        Language::Rust => tree_sitter_rust::LANGUAGE.into(),
        Language::Python => tree_sitter_python::LANGUAGE.into(),
        Language::TypeScript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        Language::Tsx => tree_sitter_typescript::LANGUAGE_TSX.into(),
        Language::Xaml => unreachable!(),
    };
    parser.set_language(&grammar).map_err(|_| "grammar")?;
    let mut cancel = |_: &_| Instant::now() >= deadline;
    let tree = parser
        .parse_with_options(
            &mut |offset, _| &bytes[offset..],
            None,
            Some(ParseOptions::new().progress_callback(&mut cancel)),
        )
        .ok_or("parse-time-limit")?;
    let root = tree.root_node();
    if root.has_error() {
        return Err("syntax-error");
    }
    let mut facts = Facts::default();
    let mut count = 0;
    let mut file_nodes = 0;
    let file_namespace = if matches!(language, Language::CSharp) {
        let mut cursor = root.walk();
        root.named_children(&mut cursor)
            .find(|node| node.kind() == "file_scoped_namespace_declaration")
            .and_then(|node| node.child_by_field_name("name"))
            .map(|node| cs_name(node, bytes).ok_or("namespace-name-limit"))
            .transpose()?
            .unwrap_or_default()
    } else {
        String::new()
    };
    let mut cursor = root.walk();
    let mut depth = 0;
    loop {
        if Instant::now() >= deadline {
            return Err("parse-time-limit");
        }
        if depth > MAX_SYNTAX_DEPTH || file_nodes == MAX_FILE_NODES || *syntax_left == 0 {
            return Err("syntax-limit");
        }
        file_nodes += 1;
        *syntax_left -= 1;
        let node = cursor.node();
        count += usize::from(match language {
            Language::CSharp => cs_fact(&mut facts, file, node, bytes, &file_namespace),
            Language::Rust => rust_fact(&mut facts, file, node, bytes),
            _ => retained::fact(&mut facts.retained, file, node, bytes, language),
        });
        if count > fact_limit {
            return Err("index-limit");
        }
        if cursor.goto_first_child() {
            depth += 1;
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return Ok((facts, count));
            }
            depth -= 1;
        }
    }
}

fn name<'a>(node: Node<'_>, bytes: &'a [u8]) -> Option<&'a str> {
    if !matches!(
        node.kind(),
        "identifier" | "type_identifier" | "crate" | "self" | "super"
    ) {
        return None;
    }
    let text = node.utf8_text(bytes).ok()?;
    (text.len() <= MAX_NAME).then(|| text.trim_start_matches('@').trim_start_matches("r#"))
}

fn field_name<'a>(node: Node<'_>, field: &str, bytes: &'a [u8]) -> Option<&'a str> {
    name(node.child_by_field_name(field)?, bytes)
}

fn join_name(left: &str, separator: &str, right: &str) -> String {
    if left.is_empty() {
        right.to_owned()
    } else if right.is_empty() {
        left.to_owned()
    } else {
        format!("{left}{separator}{right}")
    }
}

fn cs_name(node: Node<'_>, bytes: &[u8]) -> Option<String> {
    // Cap the whole syntax span before recursing into a qualified name.
    if node.end_byte() - node.start_byte() > MAX_NAME {
        return None;
    }
    let result = match node.kind() {
        "qualified_name" => format!(
            "{}.{}",
            cs_name(node.child_by_field_name("qualifier")?, bytes)?,
            field_name(node, "name", bytes)?
        ),
        "member_access_expression" => format!(
            "{}.{}",
            cs_name(node.child_by_field_name("expression")?, bytes)?,
            field_name(node, "name", bytes)?
        ),
        "alias_qualified_name" if field_name(node, "alias", bytes) == Some("global") => {
            format!("global::{}", field_name(node, "name", bytes)?)
        }
        _ => name(node, bytes)?.to_owned(),
    };
    Some(result)
}

fn cs_type(node: Node<'_>) -> bool {
    matches!(
        node.kind(),
        "class_declaration"
            | "struct_declaration"
            | "record_declaration"
            | "record_struct_declaration"
            | "interface_declaration"
    )
}

fn ancestors(node: Node<'_>) -> impl Iterator<Item = Node<'_>> {
    std::iter::successors(node.parent(), Node::parent)
}

fn cs_context(node: Node<'_>, bytes: &[u8], file_namespace: &str) -> Option<CsContext> {
    let mut blocks = Vec::new();
    let mut namespaces = Vec::new();
    let mut owners = Vec::new();
    for parent in ancestors(node) {
        match parent.kind() {
            "block" => blocks.push(parent.start_byte()),
            "namespace_declaration" => {
                namespaces.push(cs_name(parent.child_by_field_name("name")?, bytes)?)
            }
            _ if cs_type(parent) => owners.push(field_name(parent, "name", bytes)?),
            _ => {}
        }
    }
    let namespace = std::iter::once(file_namespace)
        .chain(namespaces.iter().rev().map(String::as_str))
        .filter(|name| !name.is_empty())
        .collect::<Vec<_>>()
        .join(".");
    let owner = join_name(
        &namespace,
        ".",
        &owners.into_iter().rev().collect::<Vec<_>>().join("."),
    );
    if namespace.len() > MAX_NAME || owner.len() > MAX_NAME {
        return None;
    }
    Some(CsContext {
        namespace,
        owner,
        blocks,
    })
}

fn cs_fact(
    facts: &mut Facts,
    file: usize,
    node: Node<'_>,
    bytes: &[u8],
    file_namespace: &str,
) -> bool {
    match node.kind() {
        _ if cs_type(node) => {
            if let Some((context, name)) =
                cs_context(node, bytes, file_namespace).zip(field_name(node, "name", bytes))
            {
                let symbol = join_name(&context.owner, ".", name);
                facts.cs_types.insert(symbol.clone());
                facts.retained.definitions.push(Definition {
                    span: Span::of(file, node),
                    symbol,
                    arity: None,
                    is_static: false,
                });
            }
        }
        "method_declaration" | "local_function_statement" => {
            if let Some((context, name)) =
                cs_context(node, bytes, file_namespace).zip(field_name(node, "name", bytes))
            {
                let symbol = join_name(&context.owner, ".", name);
                let key = if node.kind() == "local_function_statement" {
                    let Some(block) = context.blocks.first() else {
                        return false;
                    };
                    CsKey::Local(file, *block, name.into())
                } else {
                    CsKey::Method(symbol.clone())
                };
                let mut cursor = node.walk();
                let is_static = node.named_children(&mut cursor).any(|child| {
                    child.kind() == "modifier" && child.utf8_text(bytes) == Ok("static")
                });
                let arity = if node.child_by_field_name("type_parameters").is_none()
                    && !ancestors(node).any(|ancestor| ancestor.kind().starts_with("preproc_"))
                {
                    fixed_arity(node)
                } else {
                    None
                };
                facts.cs_methods.push((
                    key,
                    Definition {
                        span: Span::of(file, node),
                        symbol,
                        arity,
                        is_static,
                    },
                ));
            }
        }
        "invocation_expression" => {
            let spelling = node
                .child_by_field_name("function")
                .and_then(|function| cs_name(function, bytes));
            if let Some((context, spelling)) = cs_context(node, bytes, file_namespace).zip(spelling)
            {
                let global = spelling.starts_with("global::");
                facts.cs_calls.push(CsCall {
                    span: Span::of(file, node),
                    context,
                    spelling,
                    global,
                    arity: argument_count(node),
                });
            } else {
                facts.unknown_calls += 1;
            }
        }
        "parameter"
        | "variable_declarator"
        | "property_declaration"
        | "event_declaration"
        | "foreach_statement"
        | "declaration_pattern"
        | "declaration_expression"
        | "catch_declaration"
        | "type_parameter"
        | "using_directive" => {
            let Some(binding) = field_name(node, "name", bytes) else {
                return false;
            };
            if node.kind() == "using_directive"
                && node.child(0).is_some_and(|child| child.kind() == "global")
            {
                facts.cs_global_aliases.insert(binding.into());
            } else {
                facts.cs_shadows.insert(binding.into());
            }
        }
        _ => return false,
    }
    true
}

fn fixed_arity(node: Node<'_>) -> Option<usize> {
    let params = node.child_by_field_name("parameters")?;
    let mut cursor = params.walk();
    let mut count = 0;
    for param in params.children(&mut cursor) {
        match param.kind() {
            "parameter" | "self_parameter" => {
                let mut cursor = param.walk();
                if param
                    .children(&mut cursor)
                    .any(|child| matches!(child.kind(), "=" | "params" | "..."))
                {
                    return None;
                }
                count += 1;
            }
            "(" | ")" | "," | "comment" => {}
            _ => return None,
        }
    }
    Some(count)
}

fn argument_count(node: Node<'_>) -> usize {
    let Some(args) = node.child_by_field_name("arguments") else {
        return 0;
    };
    let mut cursor = args.walk();
    args.named_children(&mut cursor)
        .filter(|child| !child.is_extra())
        .count()
}

struct CsBindings<'a> {
    types: BTreeSet<&'a str>,
    methods: BTreeMap<&'a CsKey, Option<&'a Definition>>,
    global_aliases: BTreeSet<&'a str>,
}

fn insert_unique<K: Ord, V>(map: &mut BTreeMap<K, Option<V>>, key: K, value: V) {
    map.entry(key)
        .and_modify(|old| *old = None)
        .or_insert(Some(value));
}

impl<'a> CsBindings<'a> {
    fn new(indexed: &'a BTreeMap<usize, Facts>) -> Self {
        let mut bindings = Self {
            types: BTreeSet::new(),
            methods: BTreeMap::new(),
            global_aliases: BTreeSet::new(),
        };
        for facts in indexed.values() {
            bindings
                .types
                .extend(facts.cs_types.iter().map(String::as_str));
            bindings
                .global_aliases
                .extend(facts.cs_global_aliases.iter().map(String::as_str));
            for (key, method) in &facts.cs_methods {
                insert_unique(&mut bindings.methods, key, method);
            }
        }
        bindings
    }

    fn target(&self, call: &CsCall, shadows: &BTreeSet<String>) -> Option<&'a Definition> {
        let context = &call.context;
        let spelling = call
            .spelling
            .strip_prefix("global::")
            .unwrap_or(&call.spelling);
        let first = spelling.split('.').next()?;
        let find_method = |owner, method| {
            let key = CsKey::Method(join_name(owner, ".", method));
            self.methods
                .get(&key)
                .copied()
                .flatten()
                .filter(|target| target.arity == Some(call.arity))
        };
        if !call.global && (shadows.contains(first) || self.global_aliases.contains(first)) {
            return None;
        }
        if let Some((qualifier, method)) = spelling.rsplit_once('.') {
            let mut resolved = None;
            let mut prefix = if call.global { "" } else { &context.owner };
            loop {
                let owner = join_name(prefix, ".", qualifier);
                if self.types.contains(owner.as_str()) && resolved.replace(owner).is_some() {
                    return None;
                }
                if prefix.is_empty() {
                    break;
                }
                prefix = prefix.rsplit_once('.').map_or("", |(parent, _)| parent);
            }
            find_method(&resolved?, method).filter(|target| target.is_static)
        } else {
            for block in &context.blocks {
                let key = CsKey::Local(call.span.file, *block, spelling.into());
                if let Some(target) = self.methods.get(&key) {
                    return target.filter(|target| target.arity == Some(call.arity));
                }
            }
            if context.owner == context.namespace {
                return None;
            }
            find_method(&context.owner, spelling).filter(|target| target.is_static)
        }
    }
}

fn rust_name(node: Node<'_>, bytes: &[u8]) -> Option<String> {
    if node.end_byte() - node.start_byte() > MAX_NAME {
        return None;
    }
    match node.kind() {
        "scoped_identifier" => Some(format!(
            "{}::{}",
            rust_name(node.child_by_field_name("path")?, bytes)?,
            field_name(node, "name", bytes)?,
        )),
        _ => name(node, bytes).map(str::to_owned),
    }
}

fn rust_module(file: usize, node: Node<'_>, bytes: &[u8]) -> Option<RustModule> {
    let mut names = Vec::new();
    for parent in ancestors(node) {
        if parent.kind() == "mod_item" {
            if parent.parent()?.kind() == "block" {
                return None;
            }
            names.push(field_name(parent, "name", bytes)?.to_owned());
        }
    }
    names.reverse();
    if names.iter().map(String::len).sum::<usize>() > MAX_NAME {
        return None;
    }
    Some(RustModule {
        file,
        inline: names,
    })
}

fn rust_fact(facts: &mut Facts, file: usize, node: Node<'_>, bytes: &[u8]) -> bool {
    match node.kind() {
        "mod_item" => {
            let Some((parent, name)) =
                rust_module(file, node, bytes).zip(field_name(node, "name", bytes))
            else {
                return false;
            };
            let Some(container) = node.parent() else {
                return false;
            };
            if container.kind() == "block" {
                facts.rust_shadows.insert(name.into());
            } else {
                let inline = node.child_by_field_name("body").is_some();
                let conventional = !rust_attributed(node);
                facts.rust_modules.push(ModDecl {
                    parent,
                    name: name.into(),
                    inline,
                    conventional,
                });
            }
        }
        "function_item" => {
            let Some((module, name)) =
                rust_module(file, node, bytes).zip(field_name(node, "name", bytes))
            else {
                return false;
            };
            let Some(container) = node.parent() else {
                return false;
            };
            let owner = container.parent();
            let symbol = match container.kind() {
                "source_file" => name.to_owned(),
                "declaration_list" => match owner {
                    Some(parent) if parent.kind() == "mod_item" => name.to_owned(),
                    Some(parent)
                        if parent.kind() == "impl_item"
                            && parent.child_by_field_name("trait").is_none() =>
                    {
                        let Some(implementor) = field_name(parent, "type", bytes) else {
                            return false;
                        };
                        format!("{implementor}::{name}")
                    }
                    _ => return false,
                },
                _ => return false,
            };
            let arity = if !rust_attributed(node)
                && node.child_by_field_name("type_parameters").is_none()
            {
                fixed_arity(node)
            } else {
                None
            };
            let definition = Definition {
                span: Span::of(file, node),
                symbol: symbol.clone(),
                arity,
                is_static: true,
            };
            facts.rust_functions.push((module, symbol, definition));
        }
        "call_expression" => {
            let spelling = node
                .child_by_field_name("function")
                .filter(|function| function.kind() == "scoped_identifier")
                .and_then(|function| rust_name(function, bytes));
            if let Some((module, spelling)) = rust_module(file, node, bytes).zip(spelling) {
                facts.rust_calls.push(RustCall {
                    module,
                    span: Span::of(file, node),
                    spelling,
                    arity: argument_count(node),
                });
            } else {
                facts.unknown_calls += 1;
            }
        }
        "use_as_clause" | "type_parameter" | "type_item" => {
            let field = if node.kind() == "use_as_clause" {
                "alias"
            } else {
                "name"
            };
            let Some(name) = field_name(node, field, bytes) else {
                return false;
            };
            facts.rust_shadows.insert(name.into());
        }
        "use_declaration" => {
            let Some(argument) = node.child_by_field_name("argument") else {
                return false;
            };
            if let Some(path) = rust_name(argument, bytes) {
                facts
                    .rust_shadows
                    .insert(path.rsplit("::").next().unwrap().into());
            }
        }
        _ => return false,
    }
    true
}

fn rust_attributed(node: Node<'_>) -> bool {
    // Attributes such as #[path] and #[cfg] require build context. Without it,
    // retain their declarations as blockers and infer no target through them.
    std::iter::successors(node.prev_named_sibling(), Node::prev_named_sibling)
        .take_while(|sibling| sibling.is_extra() || sibling.kind() == "attribute_item")
        .take(32)
        .any(|sibling| sibling.kind() == "attribute_item")
}

struct RustBindings<'a> {
    children: BTreeMap<(RustModule, String), Option<RustModule>>,
    parents: BTreeMap<RustModule, Option<RustModule>>,
    functions: BTreeMap<(&'a RustModule, &'a str), Option<&'a Definition>>,
    inputs: &'a Inputs,
}

impl<'a> RustBindings<'a> {
    fn new(inputs: &'a Inputs, indexed: &'a BTreeMap<usize, Facts>) -> Self {
        let files: BTreeMap<_, _> = indexed
            .keys()
            .map(|index| (inputs.files[*index].path.as_path(), *index))
            .collect();
        let known_paths: BTreeSet<_> = inputs
            .files
            .iter()
            .map(|file| file.path.as_path())
            .chain(
                inputs
                    .omissions
                    .iter()
                    .map(|omission| omission.path.as_path()),
            )
            .collect();
        let mut result = Self {
            children: BTreeMap::new(),
            parents: BTreeMap::new(),
            functions: BTreeMap::new(),
            inputs,
        };
        for facts in indexed.values() {
            for module in &facts.rust_modules {
                let child = if !module.conventional {
                    None
                } else if module.inline {
                    let mut child = module.parent.clone();
                    child.inline.push(module.name.clone());
                    Some(child)
                } else {
                    result.external_module(module, &files, &known_paths)
                };
                let key = (module.parent.clone(), module.name.clone());
                if let Some(child) = child {
                    insert_unique(&mut result.parents, child.clone(), module.parent.clone());
                    insert_unique(&mut result.children, key, child);
                } else {
                    result.children.insert(key, None);
                }
            }
            for (module, symbol, function) in &facts.rust_functions {
                insert_unique(&mut result.functions, (module, symbol.as_str()), function);
            }
        }
        result
    }

    fn external_module(
        &self,
        module: &ModDecl,
        files: &BTreeMap<&Path, usize>,
        known_paths: &BTreeSet<&Path>,
    ) -> Option<RustModule> {
        let source = &self.inputs.files[module.parent.file].path;
        let mut base = source.parent()?.to_owned();
        if !matches!(
            source.file_name()?.to_str()?,
            "main.rs" | "lib.rs" | "mod.rs"
        ) {
            base.push(source.file_stem()?);
        }
        base.extend(&module.parent.inline);
        let flat = base.join(format!("{}.rs", module.name));
        let nested = base.join(&module.name).join("mod.rs");
        let candidate = match (
            known_paths.contains(flat.as_path()),
            known_paths.contains(nested.as_path()),
        ) {
            (true, false) => flat,
            (false, true) => nested,
            _ => return None,
        };
        Some(RustModule {
            file: *files.get(candidate.as_path())?,
            inline: Vec::new(),
        })
    }

    fn crate_root<'b>(&'b self, mut module: &'b RustModule) -> Option<&'b RustModule> {
        for _ in 0..MAX_SYNTAX_DEPTH {
            match self.parents.get(module) {
                Some(Some(parent)) => module = parent,
                Some(None) => return None,
                None => {
                    let file = &self.inputs.files[module.file].path;
                    return (module.inline.is_empty()
                        && matches!(file.file_name()?.to_str()?, "lib.rs" | "main.rs"))
                    .then_some(module);
                }
            }
        }
        None
    }

    fn target(&self, call: &RustCall, shadows: &BTreeSet<String>) -> Option<&'a Definition> {
        let mut module = &call.module;
        let mut parts = call.spelling.split("::").peekable();
        match parts.peek().copied()? {
            "crate" => {
                module = self.crate_root(module)?;
                parts.next();
            }
            "self" => {
                parts.next();
            }
            "super" => {
                while parts.peek() == Some(&"super") {
                    module = self.parents.get(module)?.as_ref()?;
                    parts.next();
                }
            }
            name if shadows.contains(name) => return None,
            _ => {}
        }
        while let Some(name) = parts.next() {
            if parts.peek().is_none() {
                return self.function(module, name, call.arity);
            }
            match self.children.get(&(module.clone(), name.into())) {
                Some(Some(child)) => module = child,
                Some(None) => return None,
                None => {
                    let function = parts.next()?;
                    if parts.peek().is_some() || shadows.contains(name) {
                        return None;
                    }
                    return self.function(module, &format!("{name}::{function}"), call.arity);
                }
            }
        }
        None
    }

    fn function(&self, module: &RustModule, symbol: &str, arity: usize) -> Option<&'a Definition> {
        self.functions
            .get(&(module, symbol))
            .copied()
            .flatten()
            .filter(|target| target.arity == Some(arity))
    }
}
