use super::native::{Output, Probe};
use super::status::deferred_probe;
use super::{Family, NATIVE_DISCLOSURE};

pub(super) struct StatusCommand {
    version: &'static str,
    probe: Probe,
    display: &'static str,
    parse: fn(&Output) -> Authentication,
}

impl StatusCommand {
    pub(super) fn for_family(family: Family) -> Option<Self> {
        let (version, probe, display, parse): (_, _, _, fn(&Output) -> Authentication) =
            match family {
                Family::Codex => (
                    "0.177.4",
                    Probe::CodexNativeSignIn,
                    "codex login status",
                    codex,
                ),
                Family::Claude => (
                    "2.1.305",
                    Probe::ClaudeNativeSignIn,
                    "claude auth status",
                    claude,
                ),
                _ => return None,
            };
        Some(Self {
            version,
            probe,
            display,
            parse,
        })
    }

    pub(super) fn observe(
        &self,
        version: &str,
        mut run: impl FnMut(Probe) -> Result<Output, &'static str>,
    ) -> (&'static str, String) {
        if self.version != version {
            return unsupported();
        }
        let (code, state) = match run(self.probe) {
            Ok(output) => (self.parse)(&output).receipt(),
            Err(code) => (
                code,
                match deferred_probe(code) {
                    Some(state) => format!("Native sign-in: {state}\nAuth method: Not checked"),
                    None => {
                        format!("Native sign-in: Not recorded ({code})\nAuth method: Not recorded")
                    }
                },
            ),
        };
        (
            code,
            format!(
                "Status command: {}\n{NATIVE_DISCLOSURE}\n{state}\nNetwork activity: Not recorded\nSign-in expiry and account eligibility: Not recorded",
                self.display,
            ),
        )
    }
}

pub(super) fn unsupported() -> (&'static str, String) {
    (
        "PROFILE_NATIVE_AUTH_UNSUPPORTED",
        "Native sign-in: Unsupported for this family/version. No vendor status command was run."
            .into(),
    )
}

#[derive(Debug, PartialEq, Eq)]
enum Authentication {
    Reported(&'static str),
    Configured(&'static str),
    Absent,
    Unknown,
}

impl Authentication {
    fn receipt(self) -> (&'static str, String) {
        match self {
            Self::Reported(method) => (
                "PROFILE_NATIVE_SIGN_IN_REPORTED",
                format!("Native sign-in: Reported signed in\nAuth method: {method}"),
            ),
            Self::Configured(method) => (
                "PROFILE_NATIVE_AUTH_CONFIGURED",
                format!(
                    "Native sign-in: Method configured. Provider authentication is unverified.\nAuth method: {method}"
                ),
            ),
            Self::Absent => (
                "PROFILE_SIGN_IN_ABSENT",
                "Native sign-in: Native status reports no sign-in\nAuth method: None".into(),
            ),
            Self::Unknown => (
                "PROFILE_AUTH_NOT_RECORDED",
                "Native sign-in: Not recorded (unexpected native response)\nAuth method: Not recorded".into(),
            ),
        }
    }
}

fn codex(output: &Output) -> Authentication {
    // On this version the native status writes its result to stderr.
    // Only exact method markers or the exact API-key message shape are evidence.
    if !output.stdout.trim_ascii().is_empty() {
        return Authentication::Unknown;
    }
    let Ok(status) = std::str::from_utf8(&output.stderr) else {
        return Authentication::Unknown;
    };
    let mut lines = status.trim_ascii().lines();
    match (output.exit, lines.next(), lines.next(), lines.next()) {
        (Some(0), Some("Logged in using ChatGPT"), None, None) => {
            Authentication::Reported("ChatGPT")
        }
        (Some(0), Some("Logged in using access token"), None, None) => {
            Authentication::Reported("Access token")
        }
        (Some(0), Some("Logged in using personal access token"), None, None) => {
            Authentication::Reported("Personal access token")
        }
        (Some(0), Some("Logged in using Amazon Bedrock API key"), None, None) => {
            Authentication::Configured("Amazon Bedrock API key")
        }
        (Some(0), Some("Logged in using Amazon Bedrock AWS access keys"), None, None) => {
            Authentication::Configured("Amazon Bedrock AWS access keys")
        }
        (
            Some(0),
            Some(first),
            Some("Authentication is checked when you send a request."),
            None,
        ) if first.starts_with("API key configured - ") => Authentication::Configured("API key"),
        (Some(1), Some("Not logged in"), None, None) => Authentication::Absent,
        _ => Authentication::Unknown,
    }
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct ClaudeStatus {
    logged_in: bool,
    auth_method: ClaudeMethod,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "snake_case")]
enum ClaudeMethod {
    None,
    #[serde(rename = "claude.ai")]
    ClaudeAccount,
    OauthToken,
    ApiKey,
    ApiKeyHelper,
    ThirdParty,
}

fn claude(output: &Output) -> Authentication {
    // Deserialize just the typed status fields. All other JSON fields (such
    // as email, organization and configuration location) are ignored.
    let Ok(status) = serde_json::from_slice::<ClaudeStatus>(&output.stdout) else {
        return Authentication::Unknown;
    };
    match (output.exit, status.logged_in, status.auth_method) {
        (Some(0), true, ClaudeMethod::ClaudeAccount) => {
            Authentication::Reported("Claude account (claude.ai)")
        }
        (Some(0), true, ClaudeMethod::OauthToken) => Authentication::Configured("OAuth token"),
        (Some(0), true, ClaudeMethod::ApiKey) => Authentication::Configured("API key"),
        (Some(0), true, ClaudeMethod::ApiKeyHelper) => Authentication::Configured("API key helper"),
        (Some(0), true, ClaudeMethod::ThirdParty) => {
            Authentication::Configured("Third-party provider")
        }
        (Some(1), false, ClaudeMethod::None) => Authentication::Absent,
        _ => Authentication::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn output(exit: i32, stdout: &str, stderr: &str) -> Output {
        Output {
            exit: Some(exit),
            stdout: stdout.as_bytes().to_owned(),
            stderr: stderr.as_bytes().to_owned(),
        }
    }

    #[test]
    fn exact_native_versions_choose_only_their_own_status_command() {
        let cases = [
            (Family::Codex, "0.177.4", "codex login status"),
            (Family::Claude, "2.1.305", "claude auth status"),
        ];
        for (family, version, command) in cases {
            let (code, receipt) =
                StatusCommand::for_family(family)
                    .unwrap()
                    .observe(version, |probe| {
                        assert!(matches!(
                            (family, probe),
                            (Family::Codex, Probe::CodexNativeSignIn)
                                | (Family::Claude, Probe::ClaudeNativeSignIn)
                        ));
                        Err("PROFILE_PROBE_TIMEOUT")
                    });
            assert_eq!(code, "PROFILE_PROBE_TIMEOUT");
            assert!(receipt.contains(command), "{receipt}");
            assert!(receipt.contains("may contact the provider"), "{receipt}");
            assert!(
                receipt.contains("Network activity: Not recorded"),
                "{receipt}"
            );
        }
        for (family, version) in [
            (Family::Codex, "0.177.5"),
            (Family::Claude, "2.1.304"),
            (Family::Claude, "0.177.4"),
        ] {
            let (code, _) = StatusCommand::for_family(family)
                .unwrap()
                .observe(version, |_| panic!("unqualified executable launched"));
            assert_eq!(code, "PROFILE_NATIVE_AUTH_UNSUPPORTED");
        }
        assert!(StatusCommand::for_family(Family::Copilot).is_none());
    }

    #[test]
    fn codex_status_distinguishes_sign_in_configuration_and_unknown() {
        for (exit, stderr, expected) in [
            (
                0,
                "Logged in using ChatGPT",
                Authentication::Reported("ChatGPT"),
            ),
            (1, "Not logged in", Authentication::Absent),
            (0, "Not logged in", Authentication::Unknown),
            (1, "Logged in using ChatGPT", Authentication::Unknown),
            (
                0,
                "Logged in using ChatGPT\nSECRET_SENTINEL",
                Authentication::Unknown,
            ),
            (
                0,
                "API key configured - SECRET_SENTINEL\nAuthentication is checked when you send a request.",
                Authentication::Configured("API key"),
            ),
            (
                1,
                "Error checking login status: SECRET_SENTINEL",
                Authentication::Unknown,
            ),
            (
                0,
                "Logged in using workload identity\nAccount email: SECRET_SENTINEL",
                Authentication::Unknown,
            ),
        ] {
            let observed = codex(&output(exit, "", stderr));
            assert_eq!(observed, expected);
            assert!(!observed.receipt().1.contains("SECRET_SENTINEL"));
        }
        assert_eq!(
            codex(&output(0, "Logged in using ChatGPT", "")),
            Authentication::Unknown
        );
    }

    #[test]
    fn claude_status_uses_only_typed_fields_with_matching_exit_code() {
        let status = r#"{"loggedIn":true,"authMethod":"claude.ai","email":"SECRET_SENTINEL","subscriptionType":"max","token":"SECRET_SENTINEL","configDirectory":"SECRET_SENTINEL"}"#;
        let observed = claude(&output(0, status, "SECRET_SENTINEL"));
        assert_eq!(
            observed,
            Authentication::Reported("Claude account (claude.ai)")
        );
        let (code, receipt) = observed.receipt();
        assert_eq!(code, "PROFILE_NATIVE_SIGN_IN_REPORTED");
        assert!(!receipt.contains("SECRET_SENTINEL"));
        assert!(!receipt.contains("max"));
        let no_login = r#"{"loggedIn":false,"authMethod":"none"}"#;
        assert_eq!(claude(&output(1, no_login, "")), Authentication::Absent);
        assert_eq!(claude(&output(0, no_login, "")), Authentication::Unknown);
        assert_eq!(claude(&output(1, status, "")), Authentication::Unknown);

        for (method, label) in [
            ("oauth_token", "OAuth token"),
            ("api_key", "API key"),
            ("api_key_helper", "API key helper"),
            ("third_party", "Third-party provider"),
        ] {
            let json = format!(r#"{{"loggedIn":true,"authMethod":"{method}"}}"#);
            assert_eq!(
                claude(&output(0, &json, "")),
                Authentication::Configured(label)
            );
        }
        for stdout in [
            r#"{"loggedIn":true,"authMethod":"SECRET_SENTINEL"}"#,
            r#"{"loggedIn":false,"loggedIn":true,"authMethod":"claude.ai"}"#,
            r#"{"loggedIn":true}"#,
        ] {
            assert_eq!(claude(&output(0, stdout, "")), Authentication::Unknown);
        }
    }
}
