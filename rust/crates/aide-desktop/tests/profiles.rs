//! W3 / AC-H01a and AC-H02c, AC-A01a–c at the command boundary.
#[cfg(windows)]
#[allow(dead_code)]
mod clients {
    type Result<T> = std::result::Result<T, &'static str>;
    pub(crate) mod process {
        include!("../src/bin/aide-cli/clients/process.rs");
    }
}
#[path = "../src/bin/aide-cli/profiles.rs"]
mod profiles;

use profiles::Profiles;

fn call(profiles: &mut Profiles, args: &str) -> String {
    let mut result = Vec::new();
    profiles.handle(args, &mut result).unwrap();
    String::from_utf8(result).unwrap()
}

#[test]
fn inventory_distinguishes_six_native_families_without_qualifying_dispatch() {
    let mut profiles = Profiles::new();
    let list = call(&mut profiles, "list");
    for name in [
        "Anthropic / Claude Code",
        "OpenAI / Codex",
        "Microsoft / GitHub Copilot",
        "Meta / Muse Code",
        "xAI / Grok Build",
        "Google / Antigravity",
    ] {
        assert_eq!(list.matches(name).count(), 1, "{name}: {list}");
    }
    assert_eq!(list.matches("Dispatch: blocked").count(), 6, "{list}");
    assert!(!list.contains("Dispatch: ready"), "{list}");
}

#[test]
fn selection_cannot_supply_a_path_or_dispatch_authority() {
    let mut profiles = Profiles::new();
    for input in [
        "select codex ../SECRET_SENTINEL",
        "select codex npm-x64 --profile SECRET_SENTINEL",
        "check claude",
        "run SECRET_SENTINEL",
        "login codex",
        "approve",
    ] {
        let result = call(&mut profiles, input);
        assert!(
            result.contains("PROFILE_COMMAND_REFUSED"),
            "{input}: {result}"
        );
        assert!(!result.contains("SECRET_SENTINEL"), "{result}");
    }
    assert!(call(&mut profiles, "check").contains("PROFILE_SELECTION_REQUIRED"));
    assert!(call(&mut profiles, "status").contains("No selected profile"));
}

#[test]
fn native_status_discloses_network_and_requires_exact_opt_in_and_selection() {
    let mut profiles = Profiles::new();
    let disclosure = call(&mut profiles, "check-native");
    assert!(
        disclosure.contains("PROFILE_NETWORK_CONFIRMATION_REQUIRED"),
        "{disclosure}"
    );
    assert!(
        disclosure.contains("may contact the provider"),
        "{disclosure}"
    );
    assert!(
        disclosure.contains("profiles check-native --allow-network"),
        "{disclosure}"
    );
    for args in [
        "check-native --allow-network codex",
        "check-native --allow-network --config SECRET_SENTINEL",
        "check-native login",
    ] {
        let result = call(&mut profiles, args);
        assert!(result.contains("PROFILE_COMMAND_REFUSED"), "{result}");
        assert!(!result.contains("SECRET_SENTINEL"), "{result}");
    }
    assert!(
        call(&mut profiles, "check-native --allow-network").contains("PROFILE_SELECTION_REQUIRED")
    );
    assert!(call(&mut profiles, "help").contains("check-native --allow-network"));
}
