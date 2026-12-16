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
            "aide-notebook-{}-{}",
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
fn exact_multiline_revisions_reopen_and_branch_without_dispatch() {
    let scratch = Scratch::new();
    let original = "  α λ  \n\ncmd.exe /d /c mkdir notebook-dispatched  ";
    let sha = "63d12961533fa460c0ecdf965ebf7c090eac7bff5a70e9630ac8a06b576884d6";
    let (output, errors) = scratch.session(
        "work new 7 goal | obligation\ninvestigate new 8 question\n\
         notebook new 7\nnotebook line   α λ  \nnotebook line\n\
         notebook line cmd.exe /d /c mkdir notebook-dispatched  \n\
         notebook save\nnotebook save\nnotebook show\n\
         notebook new 8\nnotebook line scope\nnotebook save\n\
         notebook open 7 3\nnotebook line revised\nnotebook save\nquit\n",
    );
    assert!(!errors.contains("NOTEBOOK_"), "{errors}");
    assert!(
        output.contains(&format!("Saved revision 3 for work 7 (sha256 {sha})")),
        "{output}"
    );
    assert!(output.contains("Already saved as revision 3"), "{output}");
    assert!(output.contains(&format!("{original}\n")), "{output}");
    assert!(output.contains("Saved revision 4"), "{output}");
    assert!(output.contains("Saved revision 5"), "{output}");

    let (output, errors) = scratch.session(
        "notebook open 8 3\n\
         notebook open 7 3\nnotebook show\nnotebook line stale\nnotebook save\n\
         notebook discard\nnotebook branch 7 3\nnotebook line alternative\n\
         notebook save\nnotebook open 7 5\nnotebook show\n\
         notebook open 7 6\nnotebook show\nnotebook list 7\nnotebook list 8\nquit\n",
    );
    assert!(errors.contains("NOTEBOOK_REVISION_NOT_FOUND"), "{errors}");
    assert!(errors.contains("NOTEBOOK_STALE_PARENT"), "{errors}");
    for suffix in ["", "\nrevised", "\nalternative"] {
        assert!(
            output.contains(&format!("{original}{suffix}\n")),
            "{output}"
        );
    }
    assert!(output.contains("Saved revision 6"), "{output}");
    assert!(
        output.contains(&format!("revision 3 parent none sha256 {sha}")),
        "{output}"
    );
    assert!(output.contains("revision 5 parent 3"), "{output}");
    assert!(output.contains("revision 6 parent 3"), "{output}");
    assert!(output.contains("investigation 8"), "{output}");
    assert!(output.contains("work 7"), "{output}");
    assert!(!output.contains("revision 7"), "{output}");
    assert!(!scratch.0.join("workspace/notebook-dispatched").exists());
}

#[test]
fn recognized_credentials_are_refused_and_never_reopened() {
    let scratch = Scratch::new();
    let (output, errors) = scratch.session(
        "investigate new 11 scope\nnotebook new 11\nnotebook line   preserve  \n\
         notebook line DB_PASSWORD = notebook_sentinel_ONE\n\
         notebook line {\"api_key\":\"notebook_sentinel_TWO\"}\n\
         notebook line Authorization:Bearer notebook_sentinel_THREE\n\
         notebook save\nquit\n",
    );
    assert_eq!(errors.matches("NOTEBOOK_CREDENTIAL").count(), 3, "{errors}");
    assert!(!output.contains("notebook_sentinel") && !errors.contains("notebook_sentinel"));
    assert!(output.contains("Saved revision 2"), "{output}");
    let (output, _) = scratch.session("notebook open 11 2\nnotebook show\nquit\n");
    assert!(output.contains("  preserve  \n"), "{output}");
    assert!(!output.contains("notebook_sentinel"));
    for entry in fs::read_dir(scratch.0.join("entries")).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_file() {
            let bytes = fs::read(entry.path()).unwrap();
            assert!(
                !bytes
                    .windows(b"notebook_sentinel".len())
                    .any(|window| { window == b"notebook_sentinel" })
            );
        }
    }
}
