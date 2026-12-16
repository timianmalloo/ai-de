#![cfg(windows)]

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let path = std::env::temp_dir().join(format!(
            "aide-native-test-{}-{}",
            std::process::id(),
            stamp.as_nanos()
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn redirected_startup_has_a_specific_refusal_and_never_starts_tools() {
    let scratch = Scratch::new();
    let result = Command::new(env!("CARGO_BIN_EXE_aide-desktop"))
        .current_dir(&scratch.0)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(70));
    assert!(result.stdout.is_empty(), "{result:?}");
    let diagnostic = String::from_utf8(result.stderr).unwrap();
    assert!(
        diagnostic.contains("NATIVE_CONSOLE_REQUIRED") && diagnostic.contains("Windows terminal"),
        "{diagnostic}"
    );
    assert_eq!(fs::read_dir(&scratch.0).unwrap().count(), 0);
}

#[test]
fn desktop_flags_are_rejected_before_console_or_workbench_checks() {
    let scratch = Scratch::new();
    for flag in [
        "--draft",
        "--qualification",
        "--smoke",
        "--debug",
        "--authority",
        "--authoritative",
        "--production",
        "--workbench",
        "--data",
        "--entries",
        "--evidence",
        "--side",
        "--native-host-helper",
        "unknown",
    ] {
        let result = Command::new(env!("CARGO_BIN_EXE_aide-desktop"))
            .current_dir(&scratch.0)
            .arg(flag)
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(64), "{flag}: {result:?}");
        assert!(String::from_utf8_lossy(&result.stderr).contains("unsupported arguments"));
    }
}
