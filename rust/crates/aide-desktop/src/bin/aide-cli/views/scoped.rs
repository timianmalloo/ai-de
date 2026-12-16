use super::View;
use std::{
    borrow::Cow,
    io::{self, Write},
};

pub(super) fn args<'a>(view: View, pin: Option<&str>, args: &'a str) -> Option<Cow<'a, str>> {
    let (verb, rest) = super::super::split_once_word(args.trim());
    if view == View::Execution {
        match (verb, rest) {
            ("" | "help", _) => {
                println!(
                    "Execution commands: . status [ID] | . history [ID]. Use compare for explicit execution controls."
                );
                return None;
            }
            ("status" | "history", "") if pin.is_some() => (),
            ("status" | "history", _) if pin.is_none() => return Some(Cow::Borrowed(args)),
            _ => {
                println!(
                    "Execution view accepts status and history only. In a pinned view, omit the ID."
                );
                return None;
            }
        }
    }
    let Some(id) = pin else {
        return Some(Cow::Borrowed(args));
    };
    let scoped = match (view, verb) {
        (View::Source, "") => format!("edges {id}"),
        (View::Source, "edges" | "graph" | "source") => format!("{verb} {id} {rest}"),
        (View::Review, "") => format!("{id} tests"),
        (
            View::Review,
            "tests" | "coverage" | "evals" | "proofs" | "hold" | "readiness" | "worthiness"
            | "drift" | "risks" | "summary" | "packet" | "question",
        ) => {
            format!("{id} {verb} {rest}")
        }
        (View::Execution, "status" | "history") => format!("{verb} {id}"),
        (View::Source, "help") => {
            println!("Pinned Source commands: . edges [PATH] | . graph [PATH] | . source EDGE.");
            return None;
        }
        (View::Review, "help") => {
            println!(
                "Pinned Review commands: . tests|coverage|evals|proofs [REPORT [DETAIL]]. Omit the baseline ID."
            );
            return None;
        }
        _ => {
            println!(
                "Command unavailable in the pinned view. Use view link to use the tool's regular scope."
            );
            return None;
        }
    };
    Some(Cow::Owned(scoped.trim_end().to_owned()))
}

/// Limit displayed rows after the common renderer's disclosure and escaping.
/// It finishes the producer read on every request and retains no output.
pub struct Output {
    terminal: io::Stdout,
    view: View,
    remaining: Option<usize>,
    omitted: bool,
}

impl Output {
    pub(super) fn new(view: View, rows: Option<usize>) -> Self {
        Self {
            terminal: io::stdout(),
            view,
            remaining: rows,
            omitted: false,
        }
    }
}

impl Write for Output {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let Some(remaining) = &mut self.remaining else {
            return self.terminal.write(bytes);
        };
        let mut length = 0;
        for &byte in bytes {
            if *remaining == 0 {
                break;
            }
            length += 1;
            if byte == b'\n' {
                *remaining -= 1;
            }
        }
        self.terminal.write_all(&bytes[..length])?;
        self.omitted |= length < bytes.len();
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        if self.omitted {
            writeln!(
                self.terminal,
                "More rows available. Use view size {} full and repeat the read.",
                self.view.name()
            )?;
            self.omitted = false;
        }
        self.terminal.flush()
    }
}
