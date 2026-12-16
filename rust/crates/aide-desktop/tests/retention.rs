//! AC-L01: keyboard-only copy retention; all data is disposable fixture data.
use std::{
    fs,
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
};
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        static N: AtomicUsize = AtomicUsize::new(0);
        let p = std::env::temp_dir().join(format!(
            "aide-retention-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        fs::create_dir(p.join("workspace")).unwrap();
        Self(p)
    }
    fn run(&self, text: &str, entries: bool) -> String {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_aide-cli"));
        cmd.current_dir(self.0.join("workspace"))
            .args(["--workbench", "--data"])
            .arg(self.0.join("notes"));
        if entries {
            cmd.arg("--entries").arg(self.0.join("entries"));
        }
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(text.as_bytes())
            .unwrap();
        let r = child.wait_with_output().unwrap();
        assert!(r.status.success(), "{r:?}");
        format!(
            "{}{}",
            String::from_utf8(r.stdout).unwrap(),
            String::from_utf8(r.stderr).unwrap()
        )
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn empty_command_shows_disclosed_policy_and_help() {
    let f = Fixture::new();
    let out = f.run("retention\nquit\n", false);
    assert!(
        out.contains("retention export ID PATH") && out.contains("Provider retention: unknown"),
        "{out}"
    );
}

#[test]
fn explicit_export_detached_inspection_and_copy_only_clear() {
    let f = Fixture::new();
    let path = f.0.join("copy.json");
    let out = f.run(
        &format!(
            "investigate new 7 retained question\nretention status\nretention export 7 {}\nquit\n",
            path.display()
        ),
        true,
    );
    assert!(out.contains("Provider retention: unknown"), "{out}");
    assert!(out.contains("Preview"), "{out}");
    assert!(!path.exists());
    let out = f.run(
        &format!("retention export 7 {} confirm\nquit\n", path.display()),
        true,
    );
    assert!(out.contains("Exported"), "{out}");
    fs::rename(f.0.join("workspace"), f.0.join("unavailable")).unwrap();
    fs::create_dir(f.0.join("workspace")).unwrap();
    let out = f.run(
        &format!(
            "retention inspect {}\nretention clear {} confirm\nquit\n",
            path.display(),
            path.display()
        ),
        false,
    );
    assert!(
        out.contains("Historical") && out.contains("retained question"),
        "{out}"
    );
    assert!(out.contains("RETENTION_NOT_AUTHORIZED"), "{out}");
    assert!(path.exists());
}

#[test]
fn clear_requires_confirmation_and_preserves_history() {
    let f = Fixture::new();
    let path = f.0.join("copy.json");
    let out = f.run(&format!("investigate new 7 keep me\nretention export 7 {} confirm\nretention clear {}\nretention clear {} confirm\ninvestigate open 7\nquit\n", path.display(),path.display(),path.display()), true);
    assert!(
        out.contains("Preview clear") && out.contains("Cleared local export copy"),
        "{out}"
    );
    assert!(!path.exists());
    assert!(
        f.run("investigate open 7\nquit\n", true)
            .contains("keep me")
    );
}

#[test]
fn private_secret_stale_and_arbitrary_paths_fail_closed() {
    let f = Fixture::new();
    let path = f.0.join("copy.json");
    let out = f.run(&format!("investigate new 7 api_key=fixture-secret\nretention export 7 {} confirm\nretention clear {} confirm\nquit\n",path.display(),path.display()), true);
    assert!(out.contains("RETENTION_SENSITIVE"), "{out}");
    assert!(!path.exists());
    for marker in [".private", ".stale"] {
        fs::write(f.0.join("workspace").join(marker), "").unwrap();
        let out = f.run(
            &format!(
                "investigate new 8 clean\nretention export 8 {} confirm\nquit\n",
                path.display()
            ),
            true,
        );
        assert!(out.contains("RETENTION_SCOPE"), "{marker}: {out}");
        assert!(!path.exists());
        fs::remove_file(f.0.join("workspace").join(marker)).unwrap();
    }
    fs::write(&path, "arbitrary user file").unwrap();
    let out = f.run(
        &format!(
            "retention inspect {}\nretention clear {} confirm\nquit\n",
            path.display(),
            path.display()
        ),
        false,
    );
    assert!(
        out.contains("RETENTION_FORMAT") && out.contains("RETENTION_NOT_AUTHORIZED"),
        "{out}"
    );
    assert_eq!(fs::read_to_string(path).unwrap(), "arbitrary user file");
}

#[test]
fn overwrite_traversal_oversize_escaped_secrets_and_private_ancestors_are_refused() {
    let f = Fixture::new();
    let path = f.0.join("existing.json");
    fs::write(&path, "user data").unwrap();
    let out = f.run(&format!("investigate new 9 clean\nretention export 9 {} confirm\nretention export 9 {}/../escape.json confirm\nquit\n",path.display(),f.0.join("workspace").display()), true);
    assert!(!out.contains("Exported"), "{out}");
    assert!(out.contains("RETENTION_PATH"), "{out}");
    assert_eq!(fs::read_to_string(&path).unwrap(), "user data");
    fs::write(&path, vec![b' '; 1024 * 1024 + 1]).unwrap();
    let out = f.run(
        &format!("retention inspect {}\nquit\n", path.display()),
        false,
    );
    assert!(out.contains("RETENTION_LIMIT"), "{out}");
    fs::write(&path, r#"{"format":"aide-entry-export-v1","workspace":"missing","id":1,"purpose":"investigation","text":"api\u005fkey=hidden","obligation":null,"origin":null}"#).unwrap();
    let out = f.run(
        &format!("retention inspect {}\nquit\n", path.display()),
        false,
    );
    assert!(
        out.contains("RETENTION_SENSITIVE") && !out.contains("hidden"),
        "{out}"
    );
    fs::create_dir(f.0.join("private")).unwrap();
    fs::write(f.0.join("private/store.lock"), "private").unwrap();
    fs::create_dir(f.0.join("private/child")).unwrap();
    let dest = f.0.join("private/child/export.json");
    let out = f.run(
        &format!("retention export 9 {} confirm\nquit\n", dest.display()),
        true,
    );
    assert!(out.contains("RETENTION_SCOPE") && !dest.exists(), "{out}");
}
