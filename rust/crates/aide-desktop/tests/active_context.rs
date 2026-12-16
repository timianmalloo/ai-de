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

#[cfg(windows)]
#[test]
fn a_comparison_remembers_its_saved_origin_without_carrying_authority() {
    let root = Scratch::new();
    let (out,err)=root.session("work new 7 goal | proof\nwork open 7\nnotebook new 7\nnotebook line saved\nnotebook save\nnotebook prepare\ncompare bind one a cmd.exe /d /c mkdir sent\ncompare bind two b cmd.exe /d /c mkdir other\ncompare preview\ncontext pin 2 - 3\nnotebook line edit\ncompare grant 3 one\ncompare run 3 one\nquit\n");
    assert!(
        out.contains("Origin entry 7 revision 2") && out.contains("Context pinned for work 7."),
        "{out} {err}"
    );
    assert!(
        !root.0.join("workspace/sent").exists(),
        "edited origin kept send authority"
    );
    let (out, err) = root.session("work open 7\ncompare history 3\nquit\n");
    assert!(
        out.contains("Origin entry 7 revision 2")
            && out.contains("Comparison 3. Bound to revision 2"),
        "{out} {err}"
    );
}

#[test]
#[cfg(windows)]
fn resumed_scratch_supersedes_saved_send_permission() {
    let root = Scratch::new();
    let (out,err)=root.session("work new 7 goal | proof\nwork open 7\nnotebook new 7\nnotebook line saved\nnotebook save\nnotebook line draft\nnotebook open 7 2\nnotebook prepare\ncompare bind one a cmd.exe /d /c mkdir sent\ncompare bind two b cmd.exe /d /c mkdir other\ncompare preview\ncompare grant 3 one\nnotebook resume 1\nnotebook save\ncompare run 3 one\nquit\n");
    assert!(
        out.contains("Saved revision 4")
            && out.contains("Granted preview 3")
            && !out.contains("Started preview")
            && !root.0.join("workspace/sent").exists(),
        "{out} {err}"
    );
}
