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
            "aide-return-{}-{}",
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
fn work_return_restores_references_only() {
    let root = Scratch::new();
    let (out, err) = root.session("work new 7 goal | proof\ninvestigate new 8 question\nwork open 7\nnotebook new 7\nnotebook line saved\nnotebook save\nnotebook line scratch\ncontext pin 3 - -\ninvestigate open 8\nback\nnotebook show\nexit\n");
    assert!(
        out.contains("Context pinned for work 7.")
            && out.contains("Context work 7, revision 3.")
            && out.contains("scratch"),
        "{out} {err}"
    );
    let (out, err) = root.session("work open 7\ncontext clear\nexit\n");
    assert!(
        out.contains("Context work 7, revision 3. Grants are not restored.")
            && !out.contains("scratch"),
        "{out} {err}"
    );
    let (out, err) = root.session("work open 7\ncontext show\nexit\n");
    assert!(!out.contains("Context work"), "{out} {err}");
}
