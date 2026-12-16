//! Export the product sources and compile a disposable composition root. This
//! avoids importing (and rerunning) entire private module test suites by path.
//!
//! W4 / F6 AC-B02a receipt (2026-12-16, rustc 1.98.1):
//! cargo test --manifest-path rust/Cargo.toml --locked --offline -p aide-desktop
//!   --test active_context -- --nocapture
//! Passed: exported offline build, two rejected disclosure mutants, then four
//! independent processes (pin/private/reopen/revoked/clear). The CLI binary regression
//! suite passed 72 tests, with three explicit process helpers ignored.
//! Original implementation preceded the failing behavioral tests: mutation
//! evidence does not satisfy that missing red-first ordering. Primary owns the
//! audit/defect register, independent review, and production dispatcher wiring.
//! Attempt facts have no work/revision binding: the supplied reference is an
//! explicit navigation association, limited to public-context-free v2 facts.
//! Defect class for primary's register: a reference reader bypasses its source
//! reader's private-ancestor boundary. Sweep: baseline uses disposition_pin;
//! attempt now probes ancestor markers. Control: the private process was seen
//! red (Attempt 4 disclosed) before the marker check, then green.
use std::{fs, path::Path, process::Command};

struct Scratch(std::path::PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn export(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for item in fs::read_dir(from).unwrap() {
        let item = item.unwrap();
        if ["target", ".git"].contains(&item.file_name().to_str().unwrap()) {
            continue;
        }
        if item.file_type().unwrap().is_dir() {
            export(&item.path(), &to.join(item.file_name()));
        } else {
            fs::copy(item.path(), to.join(item.file_name())).unwrap();
        }
    }
}

#[test]
fn saved_work_context_survives_processes_without_restoring_authority() {
    let root = std::env::temp_dir().join(format!(
        "aide-context-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let _cleanup = Scratch(root.clone());
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    export(source, &root.join("rust"));
    let original =
        fs::read_to_string(source.join("crates/aide-desktop/src/bin/aide-cli/main.rs")).unwrap();
    let mut driver = DRIVER.to_owned();
    for name in ["positive_id", "escape_terminal_controls", "is_secret_key"] {
        let start = original.find(&format!("fn {name}(")).unwrap();
        let end = original[start..].find("\n}").unwrap() + start + 2;
        driver.push_str(&original[start..end]);
        driver.push('\n');
    }
    fs::write(
        root.join("rust/crates/aide-desktop/src/bin/aide-cli/main.rs"),
        driver,
    )
    .unwrap();
    let context_path = root.join("rust/crates/aide-desktop/src/bin/aide-cli/active_context.rs");
    let context = fs::read_to_string(&context_path).unwrap();
    // Deliberate faults must fail their behavioral oracle before the final run.
    // This is mutation evidence; it is not a claim of original red-first ordering.
    for (label, from, to) in [
        ("revoked", "Ok(prepared && !revoked)", "Ok(prepared)"),
        (
            "stale",
            "current.is_some() && current == pin.evidence",
            "true",
        ),
    ] {
        assert!(context.contains(from));
        fs::write(&context_path, context.replace(from, to)).unwrap();
        build(&root);
        let scenario = root.join(label);
        fs::create_dir(&scenario).unwrap();
        let mut failure = None;
        for mode in ["pin", "reopen", "revoked"] {
            let result = run(&root, &scenario, mode);
            if !result.status.success() {
                failure = Some(result);
                break;
            }
        }
        let failure = failure.expect("disclosure mutation escaped");
        let error = String::from_utf8_lossy(&failure.stderr);
        assert!(
            error.contains(if label == "revoked" {
                "Attempt withheld"
            } else {
                "Baseline withheld"
            }),
            "{error}"
        );
        println!("{label} fault: disclosure oracle failed as required");
    }
    fs::write(context_path, context).unwrap();
    build(&root);
    let scenario = root.join("final");
    fs::create_dir(&scenario).unwrap();
    for mode in ["pin", "private", "reopen", "revoked", "clear"] {
        let result = run(&root, &scenario, mode);
        assert!(
            result.status.success(),
            "{mode}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        println!("{mode}: {}", String::from_utf8_lossy(&result.stdout));
    }
    fs::remove_dir_all(root).unwrap();
}

fn build(root: &Path) {
    let result = Command::new("cargo")
        .args(["build", "--manifest-path"])
        .arg(root.join("rust/Cargo.toml"))
        .args([
            "--locked",
            "--offline",
            "-p",
            "aide-desktop",
            "--bin",
            "aide-cli",
        ])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

fn run(root: &Path, scenario: &Path, mode: &str) -> std::process::Output {
    let exe = root
        .join("rust/target/debug")
        .join(format!("aide-cli{}", std::env::consts::EXE_SUFFIX));
    Command::new(exe).arg(scenario).arg(mode).output().unwrap()
}

const DRIVER: &str = r#"
mod store;
mod entries;
mod notebook;
mod review_artifacts;
mod active_context;
use entries::{EntryStore, EntryKind};
use aide_desktop::history::Stream;
use sha2::{Digest, Sha256};
use std::{fs, path::PathBuf};
fn main() {
    let mut args = std::env::args().skip(1);
    let root = PathBuf::from(args.next().unwrap());
    let mode = args.next().unwrap();
    let workspace = root.join("workspace");
    let evidence = root.join("evidence");
    if mode == "pin" {
        fs::create_dir(&workspace).unwrap(); fs::create_dir(&evidence).unwrap();
        fs::write(workspace.join("scope.txt"), "original").unwrap();
        let hash = format!("{:x}", Sha256::digest(b"original"));
        let manifest = serde_json::json!({"version":1,"workspace":workspace.canonicalize().unwrap(),"baseline":"b1","files":[{"path":"scope.txt","sha256":hash}],"reports":[]});
        fs::write(evidence.join("b1.json"), manifest.to_string()).unwrap();
    }
    let mut entries = EntryStore::open(&root.join("entries"), &workspace).unwrap();
    let mut review = review_artifacts::Review::open(&workspace, &evidence).unwrap();
    let mut context = active_context::Context::new();
    let mut output = Vec::new();
    if mode == "pin" {
        entries.save(7, EntryKind::Work, "goal", Some("proof")).unwrap();
        entries.save(8, EntryKind::Investigation, "question", None).unwrap();
        let mut notebook = notebook::Notebook::new();
        for cmd in ["new 7", "line saved", "save", "line draft remains"] {
            notebook.handle(&entries, cmd, &mut output).unwrap();
        }
        let attempt = entries.history().append(Stream::Attempt, &serde_json::json!({"version":2,"kind":"prepared","has_context":false})).unwrap();
        assert_eq!(attempt, 4);
        for (work, args) in [(7,"pin 99 - -"),(8,"pin 3 - -"),(99,"pin 3 - -"),(7,"pin 3 - 99"),(7,"pin 3 missing -")] {
            assert!(context.handle(&entries, Some(work), Some(&mut review), args, &mut output).is_err());
        }
        context.handle(&entries, Some(7), Some(&mut review), "pin 3 b1 4", &mut output).unwrap();
        output.clear();
        context.handle(&entries, None, None, "show", &mut output).unwrap(); assert!(output.is_empty());
        context.handle(&entries, Some(7), Some(&mut review), "show", &mut output).unwrap();
        assert!(String::from_utf8_lossy(&output).contains("Baseline b1"));
        output.clear(); notebook.handle(&entries, "show", &mut output).unwrap();
        assert!(String::from_utf8_lossy(&output).contains("draft remains"));
        let contexts = entries.history().read(Stream::Context).unwrap();
        assert_eq!(contexts.len(), 1);
        let durable = contexts[0].1.to_string();
        assert!(!durable.contains("draft remains")); assert!(!durable.contains("saved"));
        assert!(!durable.contains("grant")); assert!(!durable.contains("body"));
        let private = entries.history().append(Stream::Attempt, &serde_json::json!({"version":2,"kind":"prepared","has_context":true})).unwrap();
        assert!(context.handle(&entries, Some(7), None, &format!("pin 3 - {private}"), &mut Vec::new()).is_err());
        notebook.handle(&entries, "save", &mut Vec::new()).unwrap();
        notebook.handle(&entries, "new 8", &mut Vec::new()).unwrap();
        notebook.handle(&entries, "line investigation", &mut Vec::new()).unwrap();
        notebook.handle(&entries, "save", &mut Vec::new()).unwrap();
        let foreign = entries.history().read(Stream::Revision).unwrap().last().unwrap().0;
        assert!(context.handle(&entries, Some(7), None, &format!("pin {foreign} - -"), &mut Vec::new()).is_err());
        assert_eq!(entries.history().read(Stream::Context).unwrap().len(), 1);
    } else if mode == "private" {
        fs::write(workspace.join("store.lock"), "synthetic private marker").unwrap();
        context.handle(&entries, Some(7), Some(&mut review), "show", &mut output).unwrap();
        let text = String::from_utf8_lossy(&output);
        assert!(text.contains("Attempt withheld"), "{text}");
        assert!(!text.contains("Attempt 4"));
        fs::remove_file(workspace.join("store.lock")).unwrap();
    } else if mode == "reopen" {
        context.handle(&entries, Some(7), Some(&mut review), "show", &mut output).unwrap();
        let text = String::from_utf8_lossy(&output);
        for expected in ["work 7, revision 3", "Baseline b1", "Attempt 4", "Grants are not restored"] { assert!(text.contains(expected), "{text}"); }
        let mut denied = Vec::new();
        context.handle(&entries, Some(7), None, "show", &mut denied).unwrap();
        assert!(String::from_utf8_lossy(&denied).contains("Baseline withheld"));
        assert!(!String::from_utf8_lossy(&denied).contains("Baseline b1"));
        fs::write(workspace.join("scope.txt"), "changed").unwrap();
        entries.history().append(Stream::Attempt, &serde_json::json!({"version":2,"kind":"revoked","preview":4,"route":"left"})).unwrap();
    } else if mode == "revoked" {
        context.handle(&entries, Some(7), Some(&mut review), "show", &mut output).unwrap();
        let text = String::from_utf8_lossy(&output);
        assert!(text.contains("Baseline withheld")); assert!(text.contains("Attempt withheld"));
        assert!(!text.contains("Baseline b1")); assert!(!text.contains("Attempt 4"));
        assert!(context.handle(&entries, Some(7), Some(&mut review), "pin 3 b1 -", &mut Vec::new()).is_err());
        assert!(context.handle(&entries, Some(7), None, "pin 3 - 4", &mut Vec::new()).is_err());
        context.handle(&entries, Some(7), None, "clear", &mut Vec::new()).unwrap();
    } else {
        context.handle(&entries, Some(7), None, "show", &mut output).unwrap(); assert!(output.is_empty());
    }
    println!("{mode} assertions passed");
}
"#;
