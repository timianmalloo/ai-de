//! Direct-program argv grammar, not a shell: quotes group text; no expansion.

pub fn parse(text: &str) -> Result<Vec<String>, &'static str> {
    if text.chars().any(|ch| matches!(ch, '\0' | '\r' | '\n')) {
        return Err("COMMAND_CONTROL: NUL and line breaks are not arguments");
    }
    let mut chars = text.chars().peekable();
    let mut quote = None;
    let mut started = false;
    let mut word = String::new();
    let mut argv = Vec::new();
    while let Some(ch) = chars.next() {
        match (quote, ch) {
            (Some(delimiter), ch) if ch == delimiter => quote = None,
            (None, '\'' | '"') => {
                quote = Some(ch);
                started = true;
            }
            (None | Some('"'), '\\') => {
                let Some(&next) = chars.peek() else {
                    return Err(
                        "COMMAND_ESCAPE: dangling escape; quote a trailing backslash with single quotes",
                    );
                };
                if word.is_empty() && next == '\\' {
                    // Windows UNC prefix is a path prefix, including inside double quotes.
                    word.push(ch);
                    word.push(chars.next().unwrap());
                } else if next == '\\'
                    || next == '"'
                    || (quote.is_none() && (next == '\'' || next.is_whitespace()))
                {
                    word.push(chars.next().unwrap());
                } else {
                    word.push(ch);
                }
                started = true;
            }
            (None, ch) if ch.is_whitespace() => {
                if started {
                    argv.push(std::mem::take(&mut word));
                    started = false;
                }
            }
            _ => {
                word.push(ch);
                started = true;
            }
        }
    }
    if quote.is_some() {
        return Err("COMMAND_QUOTE: close the matching quote before running");
    }
    if started {
        argv.push(word);
    }
    if argv.first().is_none_or(String::is_empty) {
        return Err("COMMAND_PROGRAM: provide a non-empty program name");
    }
    Ok(argv)
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn quoted_paths_escapes_unicode_and_empty_arguments_are_exact() {
        assert_eq!(
            parse(r#""C:\Program Files\λ tool.exe" "" '' " a  b " escaped\ space "say \"hi\"" 'C:\tail\' λ"#).unwrap(),
            ["C:\\Program Files\\λ tool.exe", "", "", " a  b ", "escaped space", "say \"hi\"", "C:\\tail\\", "λ"]
        );
        assert_eq!(
            parse("tool pre\"mid dle\"post").unwrap(),
            ["tool", "premid dlepost"]
        );
    }

    #[test]
    fn malformed_and_empty_programs_are_rejected() {
        for text in [
            "",
            "  ",
            "'' arg",
            "\"\" arg",
            "tool 'open",
            "tool \"open",
            "tool dangling\\",
            "tool\0arg",
            "tool\narg",
            "tool\rarg",
        ] {
            assert!(parse(text).is_err(), "{text:?}");
        }
    }

    #[test]
    fn windows_unc_prefix_is_preserved_unquoted_and_double_quoted() {
        assert_eq!(
            parse(r#"\\server\share\tool.exe "\\server\share with spaces\λ""#).unwrap(),
            [r"\\server\share\tool.exe", r"\\server\share with spaces\λ"]
        );
    }

    #[test]
    fn single_quoted_arguments_round_trip_without_normalization() {
        let alphabet = ["", " ", "λ", "🦀", "a", "\\", "\"", "|", "\t"];
        for left in alphabet {
            for right in alphabet {
                let value = format!("{left}{right}");
                assert_eq!(
                    parse(&format!("tool '{value}'")).unwrap(),
                    ["tool", value.as_str()]
                );
            }
        }
    }
}
