//! Deterministic completion from an authorized, current Understand capture.
//! Only identifiers and locations are offered. Never evaluate prompt templates.
use super::*;

#[derive(Default)]
pub(crate) struct Suggestions {
    snapshot: String,
    rows: Vec<Row>,
}

struct Row {
    kind: &'static str,
    value: String,
    source: String,
}

fn selection() -> io::Error {
    io::Error::other("SUGGEST_SELECTION: use suggest find QUERY, then choose a displayed number")
}

fn stale() -> io::Error {
    io::Error::other(
        "SUGGEST_STALE: source changed or unavailable. Run understand refresh and suggest find QUERY",
    )
}

impl Suggestions {
    pub(crate) fn handle(
        &mut self,
        inspector: &Inspector,
        args: &str,
        out: &mut dyn Write,
    ) -> io::Result<Option<String>> {
        let (verb, arg) = args
            .trim()
            .split_once(char::is_whitespace)
            .unwrap_or((args.trim(), ""));
        let arg = arg.trim_start();
        match (verb, arg) {
            ("help" | "", "") => {
                writeln!(
                    out,
                    "After understand inspect, use suggest find QUERY, suggest inspect N, suggest insert N or suggest dismiss. Insert at the notebook caret. Indexed files, SKILL.md paths, parsed symbols, Markdown AC-/REQ- identifiers and {{{{variables}}}} only. No model or template expansion."
                )?;
                return Ok(None);
            }
            ("dismiss", "") => {
                *self = Self::default();
                writeln!(out, "Dismissed. Document unchanged.")?;
                return Ok(None);
            }
            ("find", _) => *self = Self::default(),
            ("insert" | "inspect", _) if !self.rows.is_empty() => (),
            _ => return Err(selection()),
        }
        let Some(s) = inspector.snapshots.back() else {
            return Err(io::Error::other(
                "SUGGEST_INDEX: run understand inspect [PATH] first",
            ));
        };
        if s.stale || (verb != "find" && self.snapshot != s.id) {
            *self = Self::default();
            return Err(stale());
        }
        // The monitor can lag behind a keypress. Check the captured bytes again,
        // including dirty content at unchanged HEAD, before every disclosure.
        let scanner = Scanner::new(&inspector.root);
        if scanner.authorize(&s.scope, &s.inputs).is_err()
            || !scanner
                .scan(&s.scope)
                .is_ok_and(|now| now.digest(&s.scope) == s.source_digest)
        {
            *self = Self::default();
            return Err(stale());
        }
        if verb == "find" {
            if arg.is_empty() || arg.len() > MAX_NAME {
                return Err(selection());
            }
            self.snapshot = s.id.clone();
            self.collect(s, &arg.to_lowercase());
            writeln!(
                out,
                "Deterministic index {} (current). {} capture omissions.",
                s.id,
                s.inputs.omissions.len()
            )?;
            if self.rows.is_empty() {
                writeln!(out, "No indexed match. Try a different filter or scope.")?
            }
            if self.rows.len() > 32 {
                self.rows.truncate(32);
                writeln!(out, "First 32 matches only. Narrow the filter.")?;
            }
            if self.rows.len() > 1 {
                writeln!(
                    out,
                    "Ambiguous selection. Inspect a numbered source before choosing."
                )?
            }
            for (i, r) in self.rows.iter().enumerate() {
                writeln!(out, "{} {} {} — {}", i + 1, r.kind, r.value, r.source)?
            }
            return Ok(None);
        }
        let index = arg
            .parse::<usize>()
            .ok()
            .and_then(|v| v.checked_sub(1))
            .ok_or_else(selection)?;
        let row = self.rows.get(index).ok_or_else(selection)?;
        if verb == "inspect" {
            writeln!(
                out,
                "Deterministic index {} (current). {} {} — {}",
                s.id, row.kind, row.value, row.source
            )?;
            return Ok(None);
        }
        let text = row.value.clone();
        *self = Self::default();
        Ok(Some(text))
    }

    fn collect(&mut self, s: &Snapshot, query: &str) {
        let mut add = |kind, value: &str, source: String| {
            if value.len() <= MAX_PATH
                && !value.chars().any(char::is_control)
                && (value.to_lowercase().contains(query) || source.to_lowercase().contains(query))
                && !aide_core::privacy::contains_sensitive(value.as_bytes())
                && !aide_core::privacy::contains_sensitive(source.as_bytes())
            {
                self.rows.push(Row {
                    kind,
                    value: value.into(),
                    source,
                });
            }
            self.rows.len() > 32
        };
        for def in &s.definitions {
            let arity = def
                .arity
                .map_or_else(|| "unknown".into(), |n| n.to_string());
            if add(
                "symbol",
                &def.symbol,
                format!(
                    "{} byte={} arity={arity}",
                    def.span.location(&s.inputs),
                    def.span.start
                ),
            ) {
                return;
            }
        }
        for file in &s.inputs.files {
            let Some(raw) = file.path.to_str() else {
                continue;
            };
            if raw.chars().any(char::is_control) {
                continue;
            }
            let path = display_path(&file.path);
            let skill = file.path.file_name().is_some_and(|p| p == "SKILL.md");
            if add(if skill { "skill" } else { "file" }, &path, path.clone()) {
                return;
            }
            if file.path.extension().is_none_or(|ext| ext != "md") {
                continue;
            }
            let Ok(text) = std::str::from_utf8(&file.bytes) else {
                continue;
            };
            for (i, line) in text.lines().enumerate() {
                if line.len() > 4096
                    || !(line.contains("AC-") || line.contains("REQ-") || line.contains("{{"))
                {
                    continue;
                }
                for word in line.split(|c: char| {
                    !(c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '{' | '}'))
                }) {
                    if word.len() > MAX_NAME {
                        continue;
                    }
                    let kind = if (word.starts_with("AC-") || word.starts_with("REQ-"))
                        && word.bytes().any(|b| b.is_ascii_digit())
                    {
                        "requirement"
                    } else if word
                        .strip_prefix("{{")
                        .and_then(|w| w.strip_suffix("}}"))
                        .is_some_and(|id| {
                            !id.is_empty()
                                && id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
                        })
                    {
                        "variable"
                    } else {
                        continue;
                    };
                    if word.to_lowercase().contains(query)
                        && !aide_core::privacy::contains_sensitive(line.as_bytes())
                        && add(kind, word, format!("{path}:{}", i + 1))
                    {
                        return;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dirty_file_invalidates_selection_even_without_monitor_event() {
        let dir = std::env::temp_dir().join(format!(
            "aide-suggest-stale-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        let file = dir.join("main.rs");
        fs::write(&file, "fn previous() {}").unwrap();
        let mut inspector = Inspector::new(&dir);
        let mut completion = Suggestions::default();
        let out = &mut io::sink();
        inspector.handle("inspect", out).unwrap();
        completion.handle(&inspector, "find previous", out).unwrap();
        assert_eq!(completion.rows.len(), 1);
        fs::write(&file, "fn replaced() {}").unwrap();
        let error = completion.handle(&inspector, "insert 1", out).unwrap_err();
        assert!(error.to_string().contains("SUGGEST_STALE"));
        assert!(completion.rows.is_empty());
        fs::remove_file(file).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
