//! Terminal projections. All structure and labels are derived from source.
use super::{editor::json, input_error};
use crate::escape_terminal_controls;
use std::collections::BTreeSet;
use std::io::{self, Write};

enum Kind<'a> {
    Heading { level: usize, label: &'a str },
    CodeStart(&'a str),
    CodeEnd,
    Code,
    List { marker: &'a str, text: &'a str },
    Reference,
    Prose,
}

struct Row<'a> {
    source: &'a str,
    kind: Kind<'a>,
    end: usize,
}

pub(super) struct Document<'a> {
    rows: Vec<Row<'a>>,
}

impl<'a> Document<'a> {
    pub(super) fn read(body: &'a str) -> Self {
        let mut rows: Vec<Row<'_>> = Vec::new();
        let mut sections = Vec::<(usize, usize)>::new();
        let mut code: Option<(usize, u8, usize)> = None;
        let line_count = body.split('\n').count();

        for (index, source) in body.split('\n').enumerate() {
            let plain = source.strip_suffix('\r').unwrap_or(source);
            let kind = if let Some((opening, marker, width)) = code {
                if fence(plain).is_some_and(|(found, size, tail)| {
                    found == marker && size >= width && tail.is_empty()
                }) {
                    rows[opening].end = index + 1;
                    code = None;
                    Kind::CodeEnd
                } else {
                    Kind::Code
                }
            } else if let Some((marker, width, info)) = fence(plain) {
                code = Some((index, marker, width));
                Kind::CodeStart(info)
            } else if plain.starts_with("    ") || plain.starts_with('\t') {
                Kind::Code
            } else if let Some((level, label)) = heading(plain) {
                while let Some(&(opening, prior)) = sections.last() {
                    if prior < level {
                        break;
                    }
                    rows[opening].end = index;
                    sections.pop();
                }
                sections.push((index, level));
                Kind::Heading { level, label }
            } else if let Some((marker, text)) = list_item(plain) {
                Kind::List { marker, text }
            } else if plain.trim_start().starts_with('[') && plain.contains("]: ") {
                Kind::Reference
            } else {
                Kind::Prose
            };
            rows.push(Row {
                source,
                kind,
                end: line_count,
            });
        }
        Self { rows }
    }

    pub(super) fn section_end(&self, line: usize) -> io::Result<usize> {
        let row = line
            .checked_sub(1)
            .and_then(|n| self.rows.get(n))
            .ok_or_else(not_foldable)?;
        match row.kind {
            Kind::Heading { .. } | Kind::CodeStart(_) => Ok(row.end),
            _ => Err(not_foldable()),
        }
    }

    pub(super) fn outline(&self, out: &mut dyn Write) -> io::Result<()> {
        let mut found = false;
        for (index, row) in self.rows.iter().enumerate() {
            let line = index + 1;
            match row.kind {
                Kind::Heading { level, label } => {
                    found = true;
                    writeln!(out, "  {line}: [heading {level}] {}", safe(label))?;
                }
                Kind::CodeStart(info) => {
                    found = true;
                    writeln!(out, "  {line}: {}", code_label(info))?;
                }
                _ => {}
            }
        }
        if !found {
            writeln!(out, "No headings or fenced code.")?;
        }
        Ok(())
    }

    pub(super) fn render(&self, folds: &BTreeSet<usize>, out: &mut dyn Write) -> io::Result<()> {
        writeln!(
            out,
            "Rich view. Other markup is shown as source. Use notebook source for exact JSON text."
        )?;
        let mut index = 0;
        let width = self.rows.len().to_string().len();
        while let Some(row) = self.rows.get(index) {
            let line = index + 1;
            let text = match row.kind {
                Kind::Heading { level, label } => {
                    format!("[heading {level}] {}", inline_references(label))
                }
                Kind::CodeStart(info) => code_label(info),
                Kind::CodeEnd => "[end code]".to_owned(),
                Kind::Code => format!("    {}", safe(row.source)),
                Kind::List { marker, text } => {
                    format!("[item] {} {}", safe(marker), inline_references(text))
                }
                Kind::Reference => format!("[reference] {}", safe(row.source)),
                Kind::Prose => inline_references(row.source),
            };
            write!(out, "{line:>width$} | {text}")?;
            if folds.contains(&line) {
                writeln!(out, " [folded {} line(s)]", row.end - line)?;
                index = row.end;
            } else {
                writeln!(out)?;
                index += 1;
            }
        }
        Ok(())
    }

    pub(super) fn fold_kind(&self, line: usize) -> io::Result<&'static str> {
        let row = self.rows.get(line - 1).ok_or_else(not_foldable)?;
        match row.kind {
            Kind::Heading { .. } if row.end > line => Ok("heading"),
            Kind::CodeStart(_) if row.end > line => Ok("code"),
            _ => Err(not_foldable()),
        }
    }

    pub(super) fn reveal(&self, line: usize, folds: &mut BTreeSet<usize>) {
        folds.retain(|opening| *opening >= line || self.rows[*opening - 1].end < line);
    }
}

fn not_foldable() -> io::Error {
    input_error("NOTEBOOK_FOLD: choose a heading or code block with content")
}

fn code_label(info: &str) -> String {
    if info.is_empty() {
        "[code]".to_owned()
    } else {
        format!("[code {}]", safe(info))
    }
}

fn safe(text: &str) -> String {
    escape_terminal_controls(text)
}

// simplify: recognize the documented block subset. Preserve everything else in
// source; use a full parser if the rich projection must support more markup.
fn heading(line: &str) -> Option<(usize, &str)> {
    let (marker, label) = line.trim_start_matches(' ').split_once([' ', '\t'])?;
    if (1..=6).contains(&marker.len()) && marker.bytes().all(|byte| byte == b'#') {
        return Some((marker.len(), label.trim_start()));
    }
    None
}

fn fence(line: &str) -> Option<(u8, usize, &str)> {
    let content = line.trim_start_matches(' ');
    if line.len() - content.len() > 3 {
        return None;
    }
    let marker = *content.as_bytes().first()?;
    if !matches!(marker, b'\x60' | b'~') {
        return None;
    }
    let width = content.bytes().take_while(|byte| *byte == marker).count();
    (width >= 3).then(|| (marker, width, content[width..].trim()))
}

fn list_item(line: &str) -> Option<(&str, &str)> {
    let (marker, text) = line
        .trim_start_matches([' ', '\t'])
        .split_once([' ', '\t'])?;
    let ordered = marker.strip_suffix(['.', ')']).is_some_and(|digits| {
        !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
    });
    (matches!(marker, "-" | "+" | "*") || ordered).then_some((marker, text))
}

fn inline_references(mut text: &str) -> String {
    if text.contains('\x60') {
        return safe(text);
    }
    let mut result = String::new();
    while let Some(start) = text.find('[') {
        let Some(end) = text[start + 1..].find(']') else {
            break;
        };
        let end = start + 1 + end;
        let label = &text[start + 1..end];
        let tail = &text[end + 1..];
        let reference = if label.is_empty()
            || label.contains(['[', '\\'])
            || text[..start].ends_with(['!', '\\'])
        {
            None
        } else {
            target(tail, '(', ')').or_else(|| target(tail, '[', ']'))
        };
        if let Some((destination, remaining, is_id)) = reference {
            result.push_str(&text[..start]);
            result.push_str(label);
            result.push_str(if is_id { " <ref:" } else { " <" });
            result.push_str(destination);
            result.push('>');
            text = remaining;
        } else {
            result.push_str(&text[..=end]);
            text = tail;
        }
    }
    result.push_str(text);
    safe(&result)
}

fn target(text: &str, open: char, close: char) -> Option<(&str, &str, bool)> {
    let text = text.strip_prefix(open)?;
    let end = text.find(|ch: char| ch == close || ch == open || ch.is_whitespace())?;
    let tail = text[end..].strip_prefix(close)?;
    (!text[..end].is_empty()).then_some((&text[..end], tail, open == '['))
}

pub(super) fn diff(before: &str, after: &str, out: &mut dyn Write) -> io::Result<()> {
    if before == after {
        return writeln!(out, "No source differences.");
    }
    let before: Vec<_> = before.split_inclusive('\n').collect();
    let after: Vec<_> = after.split_inclusive('\n').collect();
    let common = before
        .iter()
        .zip(&after)
        .take_while(|(a, b)| a == b)
        .count();
    let tail = before[common..]
        .iter()
        .rev()
        .zip(after[common..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let removed = &before[common..before.len() - tail];
    let added = &after[common..after.len() - tail];
    writeln!(
        out,
        "From line {}: {} before, {} after. Lines shown as exact JSON text.",
        common + 1,
        removed.len(),
        added.len()
    )?;
    for line in removed {
        writeln!(out, "- {}", json(line)?)?;
    }
    for line in added {
        writeln!(out, "+ {}", json(line)?)?;
    }
    Ok(())
}
