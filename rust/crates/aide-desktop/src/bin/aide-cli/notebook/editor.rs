//! Session-local editing against one UTF-8 buffer. Saved revisions live in history.
use super::{MAX_BODY_BYTES, body_limit, input_error, validate_body};
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::io::{self, Write};
use std::ops::Range;

struct Draft {
    body: Option<String>,
    caret: usize,
}

struct Preview {
    id: u64,
    body: String,
    caret: usize,
}

pub(super) struct Editor {
    draft: Draft,
    saved: bool,
    undo: Option<Draft>,
    preview: Option<Preview>,
    pub(super) folds: BTreeSet<usize>,
}

impl Editor {
    pub(super) fn new(body: Option<String>, saved: bool) -> Self {
        Self {
            draft: Draft { body, caret: 0 },
            saved,
            undo: None,
            preview: None,
            folds: BTreeSet::new(),
        }
    }

    pub(super) fn body(&self) -> Option<&str> {
        self.draft.body.as_deref()
    }

    pub(super) fn text(&self) -> &str {
        self.body().unwrap_or_default()
    }

    pub(super) fn saved(&self) -> bool {
        self.saved
    }

    pub(super) fn mark_saved(&mut self) {
        self.saved = true;
        self.undo = None;
        self.preview = None;
    }

    pub(super) fn line(&mut self, text: &str) -> io::Result<()> {
        let end = self.text().len();
        if self.body().is_some() {
            if text.len() >= MAX_BODY_BYTES {
                return Err(body_limit());
            }
            self.edit(end..end, &format!("\n{text}"))
        } else {
            self.edit(end..end, text)
        }
    }

    pub(super) fn goto(&mut self, address: &str) -> io::Result<usize> {
        self.draft.caret = offset(self.text(), address)?;
        Ok(position(&self.text()[..self.draft.caret]).line)
    }

    pub(super) fn reveal(&mut self, line: usize) {
        if !self.folds.is_empty() {
            let body = self.draft.body.as_deref().unwrap_or_default();
            super::Document::read(body).reveal(line, &mut self.folds);
        }
    }

    pub(super) fn insert(&mut self, text: &str) -> io::Result<()> {
        self.edit(self.draft.caret..self.draft.caret, text)?;
        self.preview = None;
        Ok(())
    }

    pub(super) fn write_caret(&self, out: &mut dyn Write) -> io::Result<()> {
        let caret = self.draft.caret;
        writeln!(
            out,
            "Caret {} (byte {caret}).",
            position(&self.text()[..caret])
        )
    }

    pub(super) fn replace(&mut self, end: &str, text: &str) -> io::Result<()> {
        let start = self.draft.caret;
        let end = offset(self.text(), end)?;
        if start > end {
            return Err(input_error("NOTEBOOK_POSITION: end precedes caret"));
        }
        self.edit(start..end, text)
    }

    fn edit(&mut self, range: Range<usize>, text: &str) -> io::Result<()> {
        validate_body(text)?;
        let body = self.text();
        let len = replacement_len(body.len() - range.len(), 1, text.len())?;
        let mut candidate = String::with_capacity(len);
        candidate.push_str(&body[..range.start]);
        candidate.push_str(text);
        candidate.push_str(&body[range.end..]);
        validate_body(&candidate)?;
        self.change(candidate, range.start + text.len());
        Ok(())
    }

    fn change(&mut self, body: String, caret: usize) {
        if self.body() == Some(body.as_str()) {
            self.draft.caret = caret;
            return;
        }
        let draft = Draft {
            body: Some(body),
            caret,
        };
        self.undo = Some(std::mem::replace(&mut self.draft, draft));
        self.saved = false;
        self.invalidate_document_view();
    }

    pub(super) fn discard_preview(&mut self) {
        self.preview = None;
    }

    fn invalidate_document_view(&mut self) {
        self.preview = None;
        self.folds.clear();
    }

    pub(super) fn undo(&mut self, out: &mut dyn Write) -> io::Result<()> {
        self.draft = self
            .undo
            .take()
            .ok_or_else(|| input_error("NOTEBOOK_NO_UNDO: no edit to undo in this draft"))?;
        self.saved = false;
        self.invalidate_document_view();
        writeln!(
            out,
            "Undo scope: current notebook draft only. Restored its source and caret."
        )?;
        self.write_caret(out)
    }

    pub(super) fn preview_paste(
        &mut self,
        id: u64,
        text: &str,
        out: &mut dyn Write,
    ) -> io::Result<()> {
        let caret = self.draft.caret;
        let len = replacement_len(self.text().len(), 1, text.len())?;
        writeln!(
            out,
            "Preview {id}: plain Unicode text only. Formatting and other formats excluded. Original clipboard unchanged."
        )?;
        self.render_edit(id, std::iter::once((caret, caret)), text, len, out)
    }

    pub(super) fn ranges(&mut self, id: u64, args: &str, out: &mut dyn Write) -> io::Result<()> {
        self.preview = None;
        let usage =
            || input_error("NOTEBOOK_RANGES: use up to 64 disjoint FROM..TO ranges and | JSON");
        let (addresses, text) = args.split_once('|').ok_or_else(usage)?;
        let replacement = decode_one(text.trim())?;
        validate_body(&replacement)?;
        let mut ranges = Vec::new();
        for address in addresses.split_whitespace() {
            let (a, b) = address.split_once("..").ok_or_else(usage)?;
            let start = offset(self.text(), a)?;
            let end = offset(self.text(), b)?;
            if start >= end || ranges.len() >= 64 {
                return Err(usage());
            }
            ranges.push((start, end));
        }
        if ranges.is_empty() {
            return Err(usage());
        }
        ranges.sort_unstable();
        if ranges.windows(2).any(|pair| pair[0].1 > pair[1].0) {
            return Err(input_error(
                "NOTEBOOK_OVERLAP: choose nonoverlapping selections",
            ));
        }
        let removed = ranges.iter().map(|(a, b)| b - a).sum::<usize>();
        let len = replacement_len(self.text().len() - removed, ranges.len(), replacement.len())?;
        writeln!(
            out,
            "Preview {id}: {} selected ranges. UTF-8 bytes, end exclusive.",
            ranges.len()
        )?;
        self.render_edit(id, ranges.into_iter(), &replacement, len, out)
    }

    pub(super) fn preview(
        &mut self,
        id: u64,
        find: &str,
        replacement: &str,
        out: &mut dyn Write,
    ) -> io::Result<()> {
        self.preview = None;
        validate_query(find)?;
        validate_body(replacement)?;
        let count = self.text().match_indices(find).count();
        if count == 0 {
            return writeln!(out, "0 match(es). No edit to apply.");
        }
        let len = replacement_len(
            self.text().len() - count * find.len(),
            count,
            replacement.len(),
        )?;
        writeln!(
            out,
            "Preview {id}: {count} match(es). UTF-8 byte ranges, end exclusive."
        )?;
        let positions = self
            .text()
            .match_indices(find)
            .map(|(start, matched)| (start, start + matched.len()))
            .collect::<Vec<_>>();
        self.render_edit(id, positions.into_iter(), replacement, len, out)
    }

    fn render_edit(
        &mut self,
        id: u64,
        ranges: impl Iterator<Item = (usize, usize)>,
        replacement: &str,
        len: usize,
        out: &mut dyn Write,
    ) -> io::Result<()> {
        let body = self.text();
        let mut candidate = String::with_capacity(len);
        let mut previous = 0;
        let mut caret = 0;
        let after = json(replacement)?;
        let mut report = String::new();
        for (start, end) in ranges {
            candidate.push_str(&body[previous..start]);
            let result_start = candidate.len();
            candidate.push_str(replacement);
            caret = candidate.len();
            let before = json(&body[start..end])?;
            writeln!(&mut report,"  before bytes {start}..{end} {before} -> after bytes {result_start}..{caret} {after}").map_err(io::Error::other)?;
            if report.len() > 512 * 1024 {
                return Err(input_error(
                    "NOTEBOOK_PREVIEW_LIMIT: narrow the edit or select explicit ranges",
                ));
            }
            previous = end;
        }
        candidate.push_str(&body[previous..]);
        validate_body(&candidate)?;
        out.write_all(report.as_bytes())?;
        writeln!(out, "Apply with notebook apply {id}.")?;
        self.preview = Some(Preview {
            id,
            body: candidate,
            caret,
        });
        Ok(())
    }

    pub(super) fn apply(&mut self, id: u64, out: &mut dyn Write) -> io::Result<()> {
        let preview = self
            .preview
            .take_if(|preview| preview.id == id)
            .ok_or_else(|| {
                input_error("NOTEBOOK_STALE_PREVIEW: preview the current draft first")
            })?;
        self.change(preview.body, preview.caret);
        writeln!(out, "Applied preview {id} to the current draft.")?;
        self.write_caret(out)
    }

    pub(super) fn search(&mut self, query: &str, out: &mut dyn Write) -> io::Result<Option<usize>> {
        validate_query(query)?;
        let body = self.text();
        let count = body.match_indices(query).count();
        writeln!(out, "{count} match(es).")?;
        let mut previous = 0;
        let mut location = Position::default();
        for (start, matched) in body.match_indices(query) {
            location.advance(&body[previous..start]);
            let end = start + matched.len();
            writeln!(out, "  {location} bytes {start}..{end}")?;
            previous = start;
        }
        let Some(first) = body.find(query) else {
            return Ok(None);
        };
        let line = position(&body[..first]).line;
        self.draft.caret = first;
        self.write_caret(out)?;
        Ok(Some(line))
    }
}

pub(super) fn decode_one(text: &str) -> io::Result<String> {
    check_input_size(text, 1)?;
    serde_json::from_str(text).map_err(|_| json_error())
}

pub(super) fn decode_pair(text: &str) -> io::Result<(String, String)> {
    check_input_size(text, 2)?;
    let mut parts = serde_json::Deserializer::from_str(text).into_iter::<String>();
    let first = parts
        .next()
        .ok_or_else(json_error)?
        .map_err(|_| json_error())?;
    let second = parts
        .next()
        .ok_or_else(json_error)?
        .map_err(|_| json_error())?;
    if parts.next().is_some() {
        return Err(json_error());
    }
    Ok((first, second))
}

fn check_input_size(text: &str, arguments: usize) -> io::Result<()> {
    // A single UTF-8 source byte can expand to six bytes in a JSON escape.
    if text.trim().len() > arguments * (MAX_BODY_BYTES * 6 + 2) + 1 {
        return Err(body_limit());
    }
    Ok(())
}

fn json_error() -> io::Error {
    input_error("NOTEBOOK_TEXT: use JSON-quoted text; see notebook help")
}

pub(super) fn json(text: &str) -> io::Result<String> {
    let encoded = serde_json::to_string(text).map_err(io::Error::other)?;
    if !encoded.chars().any(char::is_control) {
        return Ok(encoded);
    }
    // Keep control escapes valid JSON after the outer terminal renderer.
    let mut escaped = String::with_capacity(encoded.len());
    for ch in encoded.chars() {
        if ch.is_control() {
            write!(escaped, "\\u{:04x}", u32::from(ch)).map_err(io::Error::other)?;
        } else {
            escaped.push(ch);
        }
    }
    Ok(escaped)
}

fn validate_query(text: &str) -> io::Result<()> {
    if text.is_empty() {
        return Err(input_error(
            "NOTEBOOK_QUERY_EMPTY: enter a nonempty literal",
        ));
    }
    validate_body(text)
}

fn replacement_len(base: usize, count: usize, inserted: usize) -> io::Result<usize> {
    let result = base.saturating_add(count.saturating_mul(inserted));
    if result > MAX_BODY_BYTES {
        return Err(body_limit());
    }
    Ok(result)
}

#[derive(Clone, Copy)]
struct Position {
    line: usize,
    column: usize,
}

impl Default for Position {
    fn default() -> Self {
        Self { line: 1, column: 1 }
    }
}

impl Position {
    fn advance(&mut self, text: &str) {
        for ch in text.chars() {
            if ch == '\n' {
                self.line += 1;
                self.column = 1;
            } else {
                self.column += 1;
            }
        }
    }
}

impl std::fmt::Display for Position {
    fn fmt(&self, format: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(format, "{}:{}", self.line, self.column)
    }
}

fn position(prefix: &str) -> Position {
    let mut position = Position::default();
    position.advance(prefix);
    position
}

pub(super) fn offset(body: &str, address: &str) -> io::Result<usize> {
    let invalid = || input_error("NOTEBOOK_POSITION: use an existing line[:column], starting at 1");
    let (line, column) = address.split_once(':').unwrap_or((address, "1"));
    let line = line
        .parse::<usize>()
        .ok()
        .and_then(|n| n.checked_sub(1))
        .ok_or_else(invalid)?;
    let column = column
        .parse::<usize>()
        .ok()
        .and_then(|n| n.checked_sub(1))
        .ok_or_else(invalid)?;
    let mut start = 0;
    for (index, text) in body.split('\n').enumerate() {
        if index == line {
            let mut chars = text
                .char_indices()
                .map(|(offset, _)| offset)
                .chain(std::iter::once(text.len()));
            return chars
                .nth(column)
                .map(|local| start + local)
                .ok_or_else(invalid);
        }
        start += text.len() + 1;
    }
    Err(invalid())
}
