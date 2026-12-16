//! Exercise the same dispatcher as an operator, without changing the test process directory.
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Write,
    process::{Command, Stdio},
};

#[test]
fn piped_input_does_not_authorize_a_human_disposition() {
    let root = std::env::temp_dir().join(format!("aide-piped-disposition-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::create_dir(root.join("evidence")).unwrap();
    fs::write(root.join("source"), b"original").unwrap();
    let manifest = json!({"version":1,"workspace":root.canonicalize().unwrap(),"baseline":"b1","files":[{"path":"source","sha256":format!("{:x}",Sha256::digest(b"original"))}],"reports":[]});
    fs::write(root.join("evidence/b1.json"), manifest.to_string()).unwrap();
    let mut cli = Command::new(env!("CARGO_BIN_EXE_aide-cli"))
        .current_dir(&root)
        .args([
            "--workbench",
            "--data",
            "notes",
            "--entries",
            "entries",
            "--evidence",
            "evidence",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    cli.stdin.take().unwrap().write_all(b"work new 1 deliver | proof\ndisposition preview 1 b1 HOLD missing | check\ndisposition confirm\ndisposition list 1\nquit\n").unwrap();
    let result = cli.wait_with_output().unwrap();
    let text = String::from_utf8(result.stdout).unwrap();
    assert!(
        result.status.success()
            && text.contains("PREVIEW")
            && text.contains("REFUSED")
            && !text.contains("RECORDED"),
        "{text}"
    );
    fs::remove_dir_all(root).unwrap();
}
