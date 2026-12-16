use super::native::{Candidate, Host, Output, Probe};
use super::{Check, Family, NATIVE_PROFILE, QUALIFICATION, Reply, native_auth};

pub(super) fn check(host: &Host, candidate: &Candidate, mode: Check) -> Reply {
    let subject = format!(
        "{} / {}\n{NATIVE_PROFILE}",
        candidate.family.name(),
        candidate.label()
    );
    let executable = match host.open(candidate) {
        Ok(executable) => executable,
        Err(code) => {
            return Reply::new(
                code,
                format!(
                    "{subject}\n{code}: selection changed or cannot be inspected. List and select again.\n{QUALIFICATION}"
                ),
            );
        }
    };
    let (code, evidence) = observe(candidate.family, mode, |probe| host.run(&executable, probe));
    Reply::new(
        code,
        format!(
            "{subject}\nInstallation: pinned native executable\n{evidence}\nBilling route: Not recorded\n{QUALIFICATION}"
        ),
    )
}

fn observe(
    family: Family,
    mode: Check,
    mut run: impl FnMut(Probe) -> Result<Output, &'static str>,
) -> (&'static str, String) {
    let native_command = match mode {
        Check::Local => None,
        Check::Native => match native_auth::StatusCommand::for_family(family) {
            Some(command) => Some(command),
            None => return native_auth::unsupported(),
        },
    };
    let version = match run(Probe::Version) {
        Ok(output) => match native_version(family, &output) {
            Some(version) => version.to_owned(),
            None => return (
                "PROFILE_VERSION_UNRECOGNIZED",
                "Version: Not recorded (unexpected native response)\nSign-in: Not recorded. Check this installation in its native tool.".into(),
            ),
        },
        Err(code) => return (
            code,
            match deferred_probe(code) {
                Some(state) => format!("Version: {state}\nSign-in: Not checked."),
                None => format!("Version: Not recorded ({code})\nSign-in: Not recorded. Inspect the selected installation before retrying."),
            },
        ),
    };

    let version_receipt =
        format!("Version: {version} (--version)\nCapability observed: native version reporting");
    if let Some(command) = native_command {
        let (code, status) = command.observe(&version, run);
        return (code, format!("{version_receipt}\n{status}"));
    }

    // Codex rust-v0.100.0's run_login_status only loads stored auth and
    // distinguishes ChatGPT/API key/absent. Newer status implementations can
    // hydrate network-backed token routes. Claude can refresh on status startup.
    // Expand this allowlist only with an audited local-only command contract.
    let (code, cached) = match (family, version.as_str()) {
        (Family::Codex, "0.100.0") => match run(Probe::CodexCachedSignIn) {
            Ok(output) => cached_codex_status(&output),
            Err(code) => (
                code,
                deferred_probe(code).unwrap_or(
                    "Not recorded. Inspect the selected native profile before retrying.",
                ),
            ),
        },
        _ => (
            "PROFILE_AUTH_UNSUPPORTED",
            "Unsupported for this family/version under local-only checks.",
        ),
    };
    let remedy = match code {
        "PROFILE_CACHED_SIGN_IN" => {
            "Reuse the existing native sign-in where supported. Its expiry and account eligibility are unverified."
        }
        "PROFILE_SIGN_IN_ABSENT" => {
            "Run codex login yourself in your trusted native terminal, then recheck this candidate."
        }
        "PROFILE_AUTH_UNSUPPORTED" => {
            "Inspect sign-in in the selected native tool. Use its native sign-in only if it reports an absent or expired login."
        }
        _ => {
            "Inspect the selected native account and sign-in method. Keep the existing route until you explicitly choose a change."
        }
    };
    (
        code,
        format!(
            "{version_receipt}\nCached sign-in: {cached}\n{remedy}\nModel or policy recovery: inspect native model access and permission policy before any later dispatch."
        ),
    )
}

pub(super) fn deferred_probe(code: &str) -> Option<&'static str> {
    match code {
        "PROFILE_PROBE_TIMEOUT" => Some(
            "Not checked (PROFILE_PROBE_TIMEOUT). The probe may still be running. Normal CLI exit waits for it. Forced shutdown can interrupt it.",
        ),
        "PROFILE_PROBE_BUSY" => Some(
            "Not checked (PROFILE_PROBE_BUSY). Wait for the active probe to finish before retrying.",
        ),
        _ => None,
    }
}

fn native_version(family: Family, output: &Output) -> Option<&str> {
    if output.exit != Some(0) {
        return None;
    }
    let stream = one_stream(output)?;
    let line = if family == Family::Copilot {
        copilot_version_line(stream)?
    } else {
        single_line(stream)?
    };
    let version = match family {
        Family::Claude => line.strip_suffix(" (Claude Code)")?,
        Family::Codex => line.strip_prefix("codex-cli ")?,
        Family::Copilot => line.strip_prefix("GitHub Copilot CLI ").unwrap_or(line),
        Family::Muse => {
            // The release line may carry both the marketing and build versions.
            let line = line.strip_prefix("Muse Code ").unwrap_or(line);
            if let Some((release, build)) = line.split_once(" (") {
                let build = build.strip_suffix(')')?;
                if version_token(release)? != build.split('-').next()? {
                    return None;
                }
                build
            } else {
                line.strip_prefix("muse ").unwrap_or(line)
            }
        }
        Family::Grok => grok_version_line(line)?,
        Family::Antigravity => line.strip_prefix("agy ").unwrap_or(line),
    };
    version_token(version)
}

/// Admit numeric versions and the observed numeric or release-build suffixes.
/// Always project parsed values. Never forward diagnostics or arbitrary text.
pub(super) fn version_token(text: &str) -> Option<&str> {
    let digits = |part: &str| {
        !part.is_empty() && part.len() <= 6 && part.bytes().all(|byte| byte.is_ascii_digit())
    };
    let mut core = text.split('-');
    let mut components = core.next()?.split('.');
    let (major, minor, patch) = (components.next()?, components.next()?, components.next()?);
    if ![major, minor, patch].into_iter().all(digits) || components.next().is_some() {
        return None;
    }
    if let Some(suffix) = core.next() {
        if let Some(build) = suffix.strip_prefix('R') {
            let (generation, revision) = build.split_once('.')?;
            if !digits(generation) || !digits(revision) {
                return None;
            }
        } else if !digits(suffix) {
            return None;
        }
    }
    core.next().is_none().then_some(text)
}

fn one_stream(output: &Output) -> Option<&str> {
    let stdout = std::str::from_utf8(&output.stdout).ok()?.trim_ascii();
    let stderr = std::str::from_utf8(&output.stderr).ok()?.trim_ascii();
    match (stdout, stderr) {
        ("", text) | (text, "") if !text.is_empty() => Some(text),
        _ => None,
    }
}

fn single_line(text: &str) -> Option<&str> {
    (!text.contains(['\r', '\n'])).then_some(text)
}

fn copilot_version_line(text: &str) -> Option<&str> {
    let mut lines = text.lines();
    let first = lines.next()?;
    match (lines.next(), lines.next()) {
        (None | Some("Run 'copilot update' to check for updates."), None) => {
            Some(first.strip_suffix('.').unwrap_or(first))
        }
        _ => None,
    }
}

fn grok_version_line(line: &str) -> Option<&str> {
    let line = line.strip_prefix("grok ").unwrap_or(line);
    match line.split_once(" (") {
        Some((version, build)) => {
            let build = build.strip_suffix(')')?;
            if build.is_empty()
                || build.len() > 64
                || !build
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"_-./+".contains(&byte))
            {
                return None;
            }
            Some(version)
        }
        None => Some(line),
    }
}

fn cached_codex_status(output: &Output) -> (&'static str, &'static str) {
    match (output.exit, one_stream(output).and_then(single_line)) {
        (Some(0), Some("Logged in using ChatGPT")) => (
            "PROFILE_CACHED_SIGN_IN",
            "ChatGPT sign-in reported by native login status.",
        ),
        (Some(1), Some("Not logged in")) => (
            "PROFILE_SIGN_IN_ABSENT",
            "Native login status reports no sign-in.",
        ),
        (Some(0), Some(line)) if line.starts_with("Logged in using an API key - ") => (
            "PROFILE_AUTH_ROUTE_UNQUALIFIED",
            "Native login status reports an API-key route. Subscription evidence unavailable.",
        ),
        _ => (
            "PROFILE_AUTH_NOT_RECORDED",
            "Not recorded (unexpected native response).",
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn output(exit: i32, stdout: &str, stderr: &str) -> Output {
        Output {
            exit: Some(exit),
            stdout: stdout.as_bytes().into(),
            stderr: stderr.as_bytes().into(),
        }
    }

    #[test]
    fn cached_evidence_needs_exact_status_and_exit_agreement() {
        for (output, expected) in [
            (
                output(0, "", "Logged in using ChatGPT\r\n"),
                "PROFILE_CACHED_SIGN_IN",
            ),
            (output(1, "", "Not logged in\n"), "PROFILE_SIGN_IN_ABSENT"),
            (
                output(1, "", "Logged in using ChatGPT"),
                "PROFILE_AUTH_NOT_RECORDED",
            ),
            (output(0, "", "Not logged in"), "PROFILE_AUTH_NOT_RECORDED"),
            (
                output(0, "", "Logged in using an API key - SECRET_SENTINEL"),
                "PROFILE_AUTH_ROUTE_UNQUALIFIED",
            ),
            (
                output(1, "", "Error checking login status: SECRET_SENTINEL"),
                "PROFILE_AUTH_NOT_RECORDED",
            ),
            (
                output(0, "untrusted", "Logged in using ChatGPT"),
                "PROFILE_AUTH_NOT_RECORDED",
            ),
            (
                output(0, "", "Logged in using ChatGPT\nSECRET_SENTINEL"),
                "PROFILE_AUTH_NOT_RECORDED",
            ),
        ] {
            let (code, summary) = cached_codex_status(&output);
            assert_eq!(code, expected);
            assert!(!summary.contains("SECRET_SENTINEL"));
        }
    }

    #[test]
    fn only_the_audited_version_can_request_cached_sign_in() {
        for family in Family::ALL {
            let (code, receipt) = observe(family, Check::Local, |probe| match probe {
                Probe::Version => Ok(output(
                    0,
                    match family {
                        Family::Claude => "2.1.268 (Claude Code)",
                        Family::Codex => "codex-cli 0.177.4",
                        Family::Copilot => {
                            "GitHub Copilot CLI 1.0.98.\nRun 'copilot update' to check for updates."
                        }
                        Family::Muse => "Muse Code 1.4.10 (1.4.10-R6427.1)",
                        Family::Grok => "grok 1.0.41 (2026-12-01)",
                        Family::Antigravity => "agy 1.5.25",
                    },
                    "",
                )),
                _ => panic!("unsupported status probe"),
            });
            assert_eq!(code, "PROFILE_AUTH_UNSUPPORTED");
            assert!(
                receipt.contains("Capability observed: native version reporting"),
                "{receipt}"
            );
        }
        let (code, receipt) = observe(Family::Codex, Check::Local, |probe| match probe {
            Probe::Version => Ok(output(0, "codex-cli 0.100.0", "")),
            Probe::CodexCachedSignIn => Ok(output(0, "", "Logged in using ChatGPT")),
            _ => panic!("native status probe without explicit opt-in"),
        });
        assert_eq!(code, "PROFILE_CACHED_SIGN_IN");
        assert!(receipt.contains("expiry and account eligibility are unverified"));
    }

    #[test]
    fn native_status_refuses_other_families_before_launch() {
        let (code, _) = observe(Family::Copilot, Check::Native, |_| {
            panic!("unsupported family launched a child")
        });
        assert_eq!(code, "PROFILE_NATIVE_AUTH_UNSUPPORTED");
    }

    #[test]
    fn unrecognized_version_prevents_auth_probe_and_never_echoes_output() {
        let (code, receipt) = observe(Family::Codex, Check::Local, |probe| match probe {
            Probe::Version => Ok(output(0, "codex-cli 0.100.0-SECRET_SENTINEL", "")),
            _ => panic!("unverified version was allowed"),
        });
        assert_eq!(code, "PROFILE_VERSION_UNRECOGNIZED");
        assert!(!receipt.contains("SECRET_SENTINEL"));
    }

    #[test]
    fn timed_out_version_and_sign_in_are_not_checked() {
        for (mode, version, missing_probe, label) in [
            (Check::Local, "0.100.0", Probe::Version, "Version"),
            (
                Check::Local,
                "0.100.0",
                Probe::CodexCachedSignIn,
                "Cached sign-in",
            ),
            (
                Check::Native,
                "0.177.4",
                Probe::CodexNativeSignIn,
                "Native sign-in",
            ),
        ] {
            let (code, receipt) = observe(Family::Codex, mode, |probe| {
                if probe == missing_probe {
                    return Err("PROFILE_PROBE_TIMEOUT");
                }
                assert!(matches!(probe, Probe::Version));
                Ok(output(0, &format!("codex-cli {version}"), ""))
            });
            assert_eq!(code, "PROFILE_PROBE_TIMEOUT");
            assert!(
                receipt.contains(&format!("{label}: Not checked")),
                "{receipt}"
            );
        }
    }
}
