//! W3 AC-E01 and AC-E03 through the shipped terminal input and history path.
use sha2::{Digest, Sha256};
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
            "aide-notebook-edit-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        fs::create_dir(path.join("workspace")).unwrap();
        Self(path)
    }

    fn run(&self, commands: Vec<String>) -> (String, String) {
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
        writeln!(child.stdin.take().unwrap(), "{}\nquit", commands.join("\n")).unwrap();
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

const JOURNEYS: [(&str, &str); 2] = [
    ("work", "work new 7 goal | obligation"),
    ("investigation", "investigate new 7 question"),
];

fn commands(text: &str) -> Vec<String> {
    text.lines().map(str::to_owned).collect()
}

fn json(text: &str) -> String {
    serde_json::to_string(text).unwrap()
}

fn assert_receipts(output: &str, receipts: &[&str]) {
    for receipt in receipts {
        assert!(output.contains(receipt), "missing {receipt:?} in {output}");
    }
}

#[test]
fn both_journeys_share_the_editor_and_reopen_exact_source() {
    for (owner, entry) in JOURNEYS {
        let scratch = Scratch::new();
        let original = "# Trial\r\n  文  \r\n- step\r\nSee [spec](docs/plan.md#goal).\r\n\x60\x60\x60rust\r\n# plain code\r\n\tlet x = 2;  \r\n\x60\x60\x60\r\n## Notes\r\n<table><tr><td>original</td></tr></table>\r\n";
        let expected = original.replace('文', "文🦀");
        let mut input = commands(entry);
        input.extend(commands("notebook new 7"));
        input.push(format!("notebook insert {}", json(original)));
        input.extend(commands(
            "notebook view rich\nnotebook outline\nnotebook fold 1\nnotebook show\n\
             notebook search \"文\"\nnotebook goto 2:4\nnotebook insert \"🦀\"\n\
             notebook view source\nnotebook save",
        ));
        let (output, errors) = scratch.run(input);
        assert!(!errors.contains("NOTEBOOK_"), "{owner}: {errors}");
        let sha = format!("{:x}", Sha256::digest(expected.as_bytes()));
        assert_receipts(
            &output,
            &[
                "[heading 1] Trial",
                "[item] - step",
                "spec <docs/plan.md#goal>",
                "[code rust]",
                "let x = 2;  ",
                "[heading 2] Notes",
                "<table><tr><td>original</td></tr></table>",
                "Other markup is shown as source",
                "Folded heading at line 1",
                "1 match(es)",
                "Caret 2:5",
                &format!("Saved revision 2 for {owner} 7 (sha256 {sha})"),
            ],
        );
        assert!(!output.contains("[heading 1] plain code"), "{output}");
        let (reopened, errors) = scratch.run(commands(
            "notebook open 7 2\nnotebook view source\nnotebook list 7",
        ));
        assert!(!errors.contains("NOTEBOOK_"), "{errors}");
        assert_receipts(&reopened, &["  文🦀  ", "[spec](docs/plan.md#goal)", &sha]);
    }
}

#[test]
fn repeated_edit_has_exact_before_after_ranges_and_one_undo() {
    for (_, entry) in JOURNEYS {
        let scratch = Scratch::new();
        let mut input = commands(entry);
        input.extend(commands(
            "notebook new 7\nnotebook insert \"λ λ\\nλ\"\n\
         notebook preview \"λ\" \"🦀x\"\nnotebook apply 1\nnotebook show\n\
         notebook undo\nnotebook show\nnotebook undo\nnotebook save\n\
         notebook preview \"λ\" \"a\"\nnotebook goto 1:1\nnotebook replace 1:2 \"β\"\n\
         notebook apply 2\nnotebook show\nnotebook undo\nnotebook show\nnotebook save",
        ));
        let (output, errors) = scratch.run(input);
        assert_receipts(
            &output,
            &[
                "Preview 1: 3 match(es)",
                "before bytes 0..2 \"λ\" -> after bytes 0..5 \"🦀x\"",
                "before bytes 3..5 \"λ\" -> after bytes 6..11 \"🦀x\"",
                "before bytes 6..8 \"λ\" -> after bytes 12..17 \"🦀x\"",
                "🦀x 🦀x\n🦀x",
                "Undo scope: current notebook draft only",
                "λ λ\nλ",
                "β λ\nλ",
                "Already saved as revision 2",
            ],
        );
        assert_receipts(&errors, &["NOTEBOOK_STALE_PREVIEW", "NOTEBOOK_NO_UNDO"]);
        assert_eq!(errors.matches("Notebook refused:").count(), 2, "{errors}");
    }
}

#[test]
fn scratch_survives_revision_navigation_and_branching() {
    for (owner, entry) in JOURNEYS {
        let scratch = Scratch::new();
        let mut input = commands(entry);
        input.extend(commands(
            "notebook new 7\nnotebook line baseline\nnotebook save\n\
         notebook line second\nnotebook save\nnotebook line scratch A\n\
         notebook preview \"scratch\" \"still scratch\"\n\
         notebook diff 7 2 draft\nnotebook open 7 2\nnotebook prepare\n\
         notebook branch 7 2\nnotebook line branch B\nnotebook save\n\
         notebook drafts\nnotebook resume 1\nnotebook apply 1\nnotebook show\n\
         notebook save\nnotebook diff 7 3 4\nnotebook open 7 3\nnotebook show",
        ));
        let (output, errors) = scratch.run(input);
        assert_receipts(
            &output,
            &[
                "Saved revision 2",
                "Saved revision 3",
                "Opened revision 2",
                "Saved revision 4",
                &format!("Draft 1 for {owner} 7 from revision 3"),
                "Resumed draft 1",
                "second\nstill scratch A",
                &format!("Diff for {owner} 7: revision 3 -> revision 4"),
                "- \"second\"",
                "+ \"branch B\"",
                &format!("Revision 3 for {owner} 7.\nbaseline\nsecond"),
            ],
        );
        assert_eq!(
            errors.matches("NOTEBOOK_STALE_PARENT").count(),
            1,
            "{errors}"
        );
        assert_eq!(errors.matches("Notebook refused:").count(), 1, "{errors}");
    }
}

#[test]
fn invalid_edits_and_preview_text_are_refused_before_display_and_save() {
    let scratch = Scratch::new();
    let (output, errors) = scratch.run(commands(
        "work new 7 goal | proof\nnotebook new 7\nnotebook insert \"DB_PASSWOR=fixture_value\"\n\
         notebook goto 1:11\nnotebook insert \"D\"\nnotebook preview \"PASSWOR\" \"PASSWORD\"\n\
         notebook search \"DB_PASSWORD=hidden_value\"\nnotebook goto 1:999\n\
         notebook goto 1:1\nnotebook insert \"\\u001b[A\"\nnotebook view rich\nnotebook save\n\
         notebook open 7 2\nnotebook view source",
    ));
    assert_eq!(errors.matches("NOTEBOOK_CREDENTIAL").count(), 3, "{errors}");
    assert_receipts(
        &errors,
        &[
            "NOTEBOOK_POSITION",
            "event=tool name=\"Notebook\" elapsed_us=",
        ],
    );
    assert!(!output.contains("DB_PASSWORD") && !errors.contains("hidden_value"));
    assert!(!output.contains('\u{001b}'), "{output}");
    assert_receipts(&output, &["Saved revision 2", "DB_PASSWOR=fixture_value"]);
}

#[test]
fn exact_json_source_and_unsupported_lines_survive_terminal_rendering() {
    let scratch = Scratch::new();
    let (output, errors) = scratch.run(commands(
        "investigate new 7 scope\nnotebook new 7\n\
         notebook insert \"# Top\\r\\n    # code [x](y)\\r\\nA\\u0085B\\u001bC\\r\\n\"\n\
         notebook view rich\nnotebook source\nnotebook save",
    ));
    assert!(!errors.contains("Notebook refused:"), "{errors}");
    assert_receipts(&output, &["    # code [x](y)", "[heading 1] Top"]);
    assert!(!output.contains("[heading 1] code"), "{output}");
    let quoted = output
        .lines()
        .find_map(|line| line.strip_prefix("aide> \""))
        .map(|line| format!("\"{line}"))
        .unwrap();
    assert_eq!(
        serde_json::from_str::<String>(&quoted).unwrap(),
        "# Top\r\n    # code [x](y)\r\nA\u{0085}B\u{001b}C\r\n"
    );
}

#[test]
fn preview_expansion_is_bounded_and_bad_inputs_leave_the_draft_untouched() {
    let scratch = Scratch::new();
    let (output, errors) = scratch.run(commands(
        "work new 7 goal | proof\nnotebook new 7\nnotebook insert \"🦀🦀\"\n\
         notebook goto 1:2\nnotebook replace 1:1 \"x\"\nnotebook search \"\"\n\
         notebook insert \"bad\\q\"\nnotebook caret\nnotebook source",
    ));
    assert_receipts(
        &errors,
        &["NOTEBOOK_POSITION", "NOTEBOOK_QUERY_EMPTY", "NOTEBOOK_TEXT"],
    );
    assert_receipts(&output, &["Caret 1:2 (byte 4).", "\"🦀🦀\""]);

    let large = "a".repeat(128 * 1024);
    let input = vec![
        "notebook new 7".to_owned(),
        format!("notebook insert {}", json(&large)),
        "notebook preview \"a\" \"bc\"".to_owned(),
        "notebook insert \"b\"".to_owned(),
        "notebook save".to_owned(),
    ];
    let (output, errors) = scratch.run(input);
    let sha = format!("{:x}", Sha256::digest(large.as_bytes()));
    assert_receipts(&output, &[&sha]);
    assert_eq!(errors.matches("NOTEBOOK_BODY_LIMIT").count(), 2, "{errors}");
    assert!(!output.contains("Preview "), "{output}");
}

#[test]
fn preview_disjoint_unicode_ranges_in_source_order_and_undo_as_one() {
    let f = Scratch::new();
    let (out, err) = f.run(
        [
            "investigate new 3 question",
            "notebook new 3",
            "notebook line αbc def ghi",
            "notebook ranges 1:9..1:12 1:1..1:3 | \"雪\"",
            "notebook apply 1",
            "notebook source",
            "notebook undo",
            "notebook source",
            "notebook ranges 1:1..1:4 1:3..1:6 | \"X\"",
            "notebook apply 2",
            "quit",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
    );
    assert!(
        out.contains("2 selected ranges")
            && out.contains("雪c def 雪")
            && out.contains("αbc def ghi"),
        "{out} {err}"
    );
    assert!(
        err.contains("NOTEBOOK_OVERLAP") && err.contains("NOTEBOOK_STALE_PREVIEW"),
        "{err}"
    );
}

#[test]
#[cfg(windows)]
fn redirected_input_cannot_request_clipboard_contents() {
    let f = Scratch::new();
    let (out, err) = f.run(
        [
            "investigate new 3 question",
            "notebook new 3",
            "notebook line original",
            "notebook paste text",
            "notebook apply 1",
            "notebook source",
            "quit",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
    );
    assert!(
        out.contains("original")
            && err.contains("NOTEBOOK_INTERACTIVE_REQUIRED")
            && err.contains("NOTEBOOK_STALE_PREVIEW"),
        "{out} {err}"
    );
}
