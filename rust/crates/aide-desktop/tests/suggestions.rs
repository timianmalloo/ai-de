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
            "aide-suggest-{}-{}",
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
fn completions_preserve_identity_and_dismiss_without_editing() {
    let root = Scratch::new();
    let dir = root.0.join("workspace");
    for path in ["one.rs", "two.rs"] {
        fs::write(dir.join(path), "fn duplicated(x: i32) {}\n").unwrap();
    }
    fs::write(dir.join("SKILL.md"), "AC-PLAN01a {{input_path}}").unwrap();
    let (out,err)=root.session("work new 7 goal | proof\nnotebook new 7\nnotebook line original\nunderstand inspect\nsuggest find duplicated\nsuggest inspect 2\nsuggest dismiss\nsuggest insert 1\nnotebook show\nsuggest find AC-PLAN\nsuggest find input_path\nsuggest find SKILL\nsuggest find missing_symbol\nquit\n");
    for expected in [
        "Ambiguous",
        "one.rs:1",
        "two.rs:1",
        "arity=1",
        "Dismissed",
        "original",
        "requirement AC-PLAN01a",
        "variable {{input_path}}",
        "skill SKILL.md",
        "No indexed match",
    ] {
        assert!(out.contains(expected), "{expected}\n{out} {err}");
    }
    assert!(err.contains("SUGGEST_SELECTION"), "{err}");
}
