#![cfg(windows)]
//! Exercise notebook commands with the real CLI and workspace-bound writer.
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "aide-terminal-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        fs::create_dir(path.join("workspace")).unwrap();
        Self(path)
    }

    fn session(&self, commands: &str) -> (String, String) {
        let mut child = Command::new(env!("CARGO_BIN_EXE_aide-cli"))
            .current_dir(self.0.join("workspace"))
            .arg("--workbench")
            .arg("--data")
            .arg(self.0.join("notes"))
            .arg("--entries")
            .arg(self.0.join("entries"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(commands.as_bytes())
            .unwrap();
        let result = child.wait_with_output().unwrap();
        assert!(result.status.success(), "{result:?}");
        (
            String::from_utf8(result.stdout).unwrap(),
            String::from_utf8(result.stderr).unwrap(),
        )
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn terminal_refuses_traversal_and_missing_folders_without_launching() {
    let root = Scratch::new();
    let (text, err) =
        root.session("terminal open ..\nterminal open missing\nterminal status\nquit\n");
    assert!(
        text.contains("No terminal open") && err.matches("TERMINAL_PATH").count() == 2,
        "{text} {err}"
    );
}
#[test]
fn independent_console_survives_view_switch_and_closes_only_on_explicit_request() {
    let root = Scratch::new();
    let (text,err)=root.session("work new 1 goal | proof\nnotebook new 1\nnotebook line scratch kept\nterminal open\nterminal hide\nview source\nview back\nterminal status\nterminal show\nnotebook show\nterminal close\nterminal close confirm\nquit\n");
    for item in [
        "Terminal PID",
        "hidden",
        "running",
        "scratch kept",
        "ends PowerShell",
        "Terminal closed",
    ] {
        assert!(text.contains(item), "{item} {text} {err}");
    }
}
