#![cfg(windows)]
use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

const SENTINEL: &str = "aide-sentinel-credential-v1";

#[test]
fn raw_child_output_is_checked_before_display_without_touching_the_native_shell() {
    let dir = std::env::temp_dir().join(format!("aide-child-guard-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("response.txt"), SENTINEL).unwrap();
    fs::write(dir.join("fixture.cmd"),
        b"@echo off\r\nif defined AIDE_TEST_CREDENTIAL exit /b 42\r\ntype response.txt\r\ntype response.txt 1>&2\r\necho done>finished\r\n").unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_aide-cli"))
        .current_dir(&dir)
        .args(["--workbench", "--data", "notes"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("AIDE_TEST_CREDENTIAL", SENTINEL)
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    input
        .write_all(b"draft cmd.exe /d /c fixture.cmd\nrun\n")
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while !dir.join("finished").exists() {
        assert!(
            std::time::Instant::now() < deadline,
            "child did not finish with isolated credentials"
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    input.write_all(b"status\nreview\nquit\n").unwrap();
    drop(input);
    let reply = child.wait_with_output().unwrap();
    let text = String::from_utf8(reply.stdout).unwrap();
    assert!(
        reply.status.success()
            && text.contains("stdout: [REDACTED]")
            && text.contains("stderr: [REDACTED]"),
        "{text}"
    );
    assert!(!text.contains(SENTINEL) && !String::from_utf8_lossy(&reply.stderr).contains(SENTINEL));
    fs::remove_dir_all(dir).unwrap();
}

fn visit(dir: &Path, lines: &str) -> String {
    let mut cli = Command::new(env!("CARGO_BIN_EXE_aide-cli"))
        .current_dir(dir)
        .args(["--workbench", "--entries", "entries", "--data", "notes"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("AIDE_TEST_CREDENTIAL", SENTINEL)
        .spawn()
        .unwrap();
    cli.stdin
        .take()
        .unwrap()
        .write_all(lines.as_bytes())
        .unwrap();
    let output = cli.wait_with_output().unwrap();
    assert!(output.status.success());
    let displayed = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let encoded = SENTINEL
        .bytes()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    assert!(
        !displayed.contains(SENTINEL) && !displayed.contains(&encoded),
        "sensitive bytes disclosed"
    );
    displayed
}

#[test]
fn sensitive_replacements_do_not_leave_runnable_drafts_or_grants() {
    let dir = std::env::temp_dir().join(format!("aide-guard-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("sensitive.txt"), SENTINEL).unwrap();
    let result = visit(
        &dir,
        &format!(
            "draft cmd.exe /d /c mkdir should-not-run\ndraft cmd.exe /d /c echo \"{SENTINEL}\"\npreview\nrun\n\
         compare bind one a cmd.exe /d /c mkdir sent\ncompare bind two b cmd.exe /d /c mkdir other\n\
         compare draft clean\ncompare preview one two\ncompare grant 1 one\ncompare draft {SENTINEL}\n\
         compare run 1 one\ncompare draft clean\ncompare context sensitive.txt\ncompare preview one two\n\
         compare bind bad model cmd.exe /d /c echo {SENTINEL}\ncompare status\n\
         note {SENTINEL}\nreview\nquit\n"
        ),
    );
    assert!(result.contains("COMPARISON_SENSITIVE"), "{result}");
    assert!(!result.contains("Started ") && !result.contains("Bound bad"));
    assert!(!dir.join("should-not-run").exists() && !dir.join("sent").exists());
    for store in ["notes", "entries"] {
        for entry in fs::read_dir(dir.join(store)).unwrap() {
            let bytes = fs::read(entry.unwrap().path()).unwrap();
            assert!(
                !bytes
                    .windows(SENTINEL.len())
                    .any(|part| part == SENTINEL.as_bytes())
            );
        }
    }
    fs::remove_dir_all(dir).unwrap();
}
