//! Read-only observations of explicitly selected native installations.
use std::io::{self, Write};
use std::time::Instant;

#[cfg(windows)]
#[path = "profiles/native.rs"]
mod native;
#[cfg(windows)]
#[path = "profiles/native_auth.rs"]
mod native_auth;
#[cfg(windows)]
#[path = "profiles/status.rs"]
mod status;

const HELP: &str = "profiles list | select FAMILY CANDIDATE | status | check | check-native [--allow-network] | help";
const QUALIFICATION: &str = "Model access: Not recorded\nQuota and usage: Not recorded\nProfile concurrency: Not recorded\nInteractive write approval: unsupported\nDispatch: blocked";
#[cfg(windows)]
const NATIVE_PROFILE: &str = "Profile: native default for the current Windows user";

const NATIVE_DISCLOSURE: &str =
    "The vendor status command may contact the provider or refresh its native sign-in cache.";

#[derive(Clone, Copy)]
enum Check {
    Local,
    Native,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Family {
    Claude,
    Codex,
    Copilot,
    Muse,
    Grok,
    Antigravity,
}

impl Family {
    const ALL: [Self; 6] = [
        Self::Claude,
        Self::Codex,
        Self::Copilot,
        Self::Muse,
        Self::Grok,
        Self::Antigravity,
    ];

    fn id(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
            Self::Copilot => "copilot",
            Self::Muse => "muse",
            Self::Grok => "grok",
            Self::Antigravity => "antigravity",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Claude => "Anthropic / Claude Code",
            Self::Codex => "OpenAI / Codex",
            Self::Copilot => "Microsoft / GitHub Copilot",
            Self::Muse => "Meta / Muse Code",
            Self::Grok => "xAI / Grok Build",
            Self::Antigravity => "Google / Antigravity",
        }
    }
}

#[cfg(windows)]
pub struct Profiles {
    host: native::Host,
    selected: Option<native::Candidate>,
}

#[cfg(not(windows))]
pub struct Profiles;

struct Reply {
    code: &'static str,
    body: String,
}

impl Reply {
    fn new(code: &'static str, body: impl Into<String>) -> Self {
        Self {
            code,
            body: body.into(),
        }
    }
}

impl Profiles {
    pub fn new() -> Self {
        #[cfg(windows)]
        {
            Self {
                host: native::Host::new(),
                selected: None,
            }
        }
        #[cfg(not(windows))]
        Self
    }

    pub fn handle(&mut self, args: &str, out: &mut dyn Write) -> io::Result<()> {
        let started = Instant::now();
        let (operation, reply) = self.dispatch(args);
        let written = writeln!(out, "{}", reply.body);
        let _ = writeln!(
            io::stderr().lock(),
            "{}",
            serde_json::json!({
                "event": "native_profiles.request",
                "operation": operation,
                "code": if written.is_ok() { reply.code } else { "OUTPUT_FAILED" },
                "elapsed_ms": started.elapsed().as_millis(),
                "output_bytes": written.is_ok().then_some(reply.body.len() + 1),
            })
        );
        written
    }

    fn dispatch(&mut self, args: &str) -> (&'static str, Reply) {
        let mut words = args.split_ascii_whitespace();
        let operation = words.next();
        #[cfg(windows)]
        if operation == Some("select") {
            self.selected = None;
        }
        if args.len() <= 256 {
            match (operation, words.next(), words.next(), words.next()) {
                (None | Some("list"), None, None, None) => ("list", self.list()),
                (Some("help"), None, None, None) => ("help", Reply::new("OK", help())),
                (Some("status"), None, None, None) => ("status", self.selection()),
                (Some("check"), None, None, None) => ("check", self.check(Check::Local)),
                (Some("check-native"), None, None, None) => (
                    "check-native",
                    Reply::new(
                        "PROFILE_NETWORK_CONFIRMATION_REQUIRED",
                        format!(
                            "PROFILE_NETWORK_CONFIRMATION_REQUIRED: {NATIVE_DISCLOSURE}\nRun profiles check-native --allow-network to check the selected installation."
                        ),
                    ),
                ),
                (Some("check-native"), Some("--allow-network"), None, None) => {
                    ("check-native", self.check(Check::Native))
                }
                (Some("select"), Some(family), Some(candidate), None) if valid_id(candidate) => {
                    if let Some(family) = Family::ALL.into_iter().find(|item| item.id() == family) {
                        return ("select", self.select(family, candidate));
                    }
                    return (
                        "select",
                        Reply::new(
                            "PROFILE_UNKNOWN_FAMILY",
                            "PROFILE_UNKNOWN_FAMILY: use profiles list.",
                        ),
                    );
                }
                _ => (
                    "invalid",
                    Reply::new(
                        "PROFILE_COMMAND_REFUSED",
                        format!("PROFILE_COMMAND_REFUSED: {HELP}. {QUALIFICATION}"),
                    ),
                ),
            }
        } else {
            (
                "invalid",
                Reply::new(
                    "PROFILE_COMMAND_REFUSED",
                    "PROFILE_COMMAND_REFUSED: command too long.",
                ),
            )
        }
    }

    fn list(&self) -> Reply {
        let rows: Vec<_> = Family::ALL
            .into_iter()
            .map(|family| {
                format!(
                    "{} [{}] | {} | Dispatch: blocked",
                    family.name(),
                    family.id(),
                    self.availability(family)
                )
            })
            .collect();
        Reply::new(
            "OK",
            format!(
                "{}\nSelect by family and candidate ID. Checks are explicit.",
                rows.join("\n")
            ),
        )
    }

    #[cfg(windows)]
    fn availability(&self, family: Family) -> String {
        let slots = self.host.inventory(family);
        let installed: Vec<_> = slots
            .candidates
            .iter()
            .map(|candidate| candidate.label())
            .collect();
        let mut summary = if installed.is_empty() && !slots.incomplete {
            "Installation: missing in supported locations".into()
        } else if installed.is_empty() {
            "Installation: unverified".into()
        } else {
            format!("Installation: installed ({})", installed.join(", "))
        };
        if slots.incomplete {
            summary.push_str(" | Some candidates or locations could not be inspected safely");
        }
        summary.push_str(" | Readiness: not qualified");
        summary
    }

    #[cfg(not(windows))]
    fn availability(&self, _: Family) -> String {
        "Installation: unsupported on this platform | Readiness: not qualified".into()
    }

    #[cfg(windows)]
    fn select(&mut self, family: Family, id: &str) -> Reply {
        if let Some(candidate) = self
            .host
            .inventory(family)
            .candidates
            .into_iter()
            .find(|candidate| candidate.id == id)
        {
            let Ok(selection) = self.host.bind(candidate) else {
                return Reply::new(
                    "PROFILE_CANDIDATE_CHANGED",
                    "PROFILE_CANDIDATE_CHANGED: installation changed or cannot be read safely. List and select again.",
                );
            };
            self.selected = Some(selection);
            self.selection()
        } else {
            Reply::new(
                "PROFILE_CANDIDATE_UNAVAILABLE",
                "PROFILE_CANDIDATE_UNAVAILABLE: choose an installed candidate shown by profiles list.",
            )
        }
    }

    #[cfg(not(windows))]
    fn select(&mut self, _: Family, _: &str) -> Reply {
        Reply::new(
            "PROFILE_PLATFORM_UNSUPPORTED",
            "PROFILE_PLATFORM_UNSUPPORTED: native profile checks require Windows.",
        )
    }

    fn selection(&self) -> Reply {
        #[cfg(windows)]
        if let Some(candidate) = &self.selected {
            return Reply::new(
                "OK",
                format!(
                    "Selected {} / {}\n{NATIVE_PROFILE}\nRun profiles check for local evidence or profiles check-native for native status details.\nDispatch: blocked",
                    candidate.family.id(),
                    candidate.label()
                ),
            );
        }
        Reply::new(
            "PROFILE_SELECTION_REQUIRED",
            "No selected profile. Use profiles list and profiles select.",
        )
    }

    fn check(&self, _mode: Check) -> Reply {
        #[cfg(windows)]
        if let Some(candidate) = &self.selected {
            return status::check(&self.host, candidate, _mode);
        }
        Reply::new(
            "PROFILE_SELECTION_REQUIRED",
            "PROFILE_SELECTION_REQUIRED: select one installed candidate before checking.",
        )
    }
}

fn help() -> String {
    format!(
        "{HELP}\nChecks use the selected installation and its default native profile. {NATIVE_DISCLOSURE} To opt in for one check, run profiles check-native --allow-network.\nFor model or quota issues, inspect access and allowance in the native tool. If the profile is busy, wait for it to finish and recheck the same selection. Review permission policy in the native tool before choosing any write-capable route."
    )
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 48
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'.')
        && id.as_bytes()[0].is_ascii_alphanumeric()
}
