use crate::disposition::Disposition;
use crate::entries::{EntryKind, EntryStore};
use crate::review_artifacts::Review;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
pub(super) struct Fixture {
    pub(super) root: PathBuf,
}
impl Fixture {
    pub(super) fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "aide-disposition-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(root.join("evidence")).unwrap();
        fs::write(root.join("source"), "original").unwrap();
        let digest = format!("{:x}", Sha256::digest(b"original"));
        let manifest = json!({"version":1,"workspace":root.canonicalize().unwrap(),"baseline":"b1","files":[{"path":"source","sha256":digest}],"reports":[]});
        fs::write(root.join("evidence/b1.json"), manifest.to_string()).unwrap();
        Self { root }
    }
    pub(super) fn entries(&self) -> EntryStore {
        let mut s = EntryStore::open(&self.root.join("entries"), &self.root).unwrap();
        s.save(1, EntryKind::Work, "deliver", Some("mandatory proof"))
            .unwrap();
        s.save(2, EntryKind::Investigation, "investigate", None)
            .unwrap();
        s
    }
    pub(super) fn review(&self) -> Review {
        Review::open(&self.root, &self.root.join("evidence")).unwrap()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}
fn run(d: &mut Disposition, s: &EntryStore, r: Option<&mut Review>, args: &str) -> String {
    let mut out = Vec::new();
    d.handle(s, r, args, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}
#[test]
fn preview_binds_current_work_and_cancel_never_writes() {
    let f = Fixture::new();
    let s = f.entries();
    let mut r = f.review();
    let mut d = Disposition::new();
    let p = run(
        &mut d,
        &s,
        Some(&mut r),
        "preview 1 b1 HOLD missing proof | obtain proof",
    );
    assert!(
        p.contains("PREVIEW") && p.contains("obligation=") && p.contains("basis="),
        "{p}"
    );
    assert!(p.contains("acceptance=blocked"), "{p}");
    assert!(
        s.history()
            .read(aide_desktop::history::Stream::Disposition)
            .unwrap()
            .is_empty()
    );
    assert!(run(&mut d, &s, None, "cancel").contains("cancelled"));
    assert!(run(&mut d, &s, Some(&mut r), "confirm").contains("REFUSED"));
}
#[test]
fn stale_wrong_workspace_inaccessible_investigation_and_bad_commands_refuse() {
    let f = Fixture::new();
    let s = f.entries();
    let mut r = f.review();
    let mut d = Disposition::new();
    for cmd in [
        "preview 2 b1 HOLD reason | next",
        "preview 1 b1 ACCEPT reason | next",
        "preview 1 b1 DEFER reason",
        "preview 1 b1 HOLD reason | ",
        "preview 1 b1 HOLD reason | next | extra",
        "confirm actor=owner",
    ] {
        assert!(
            run(&mut d, &s, Some(&mut r), cmd).contains("REFUSED"),
            "{cmd}"
        );
    }
    assert!(run(&mut d, &s, None, "preview 1 b1 HOLD reason | next").contains("REFUSED"));
    fs::write(f.root.join("source"), "stale").unwrap();
    assert!(run(&mut d, &s, Some(&mut r), "preview 1 b1 HOLD reason | next").contains("REFUSED"));
    fs::write(f.root.join("source"), "original").unwrap();
    let other = f.root.join("other");
    fs::create_dir(&other).unwrap();
    let mut foreign = Review::open(&other, &f.root.join("evidence")).unwrap();
    assert!(
        run(
            &mut d,
            &s,
            Some(&mut foreign),
            "preview 1 b1 HOLD reason | next"
        )
        .contains("REFUSED")
    );

    fs::remove_file(f.root.join("evidence/b1.json")).unwrap();
    assert!(run(&mut d, &s, Some(&mut r), "preview 1 b1 HOLD reason | next").contains("REFUSED"));
    assert!(
        s.history()
            .read(aide_desktop::history::Stream::Disposition)
            .unwrap()
            .is_empty()
    );
}
#[test]
fn pipe_confirmation_cannot_persist_or_restore_a_preview() {
    let f = Fixture::new();
    let s = f.entries();
    let mut r = f.review();
    let mut d = Disposition::new();
    assert!(
        run(
            &mut d,
            &s,
            Some(&mut r),
            "preview 1 b1 DEFER missing | later"
        )
        .contains("PREVIEW")
    );
    if !std::io::IsTerminal::is_terminal(&std::io::stdin()) {
        assert!(run(&mut d, &s, Some(&mut r), "confirm").contains("REFUSED"));
        assert!(
            s.history()
                .read(aide_desktop::history::Stream::Disposition)
                .unwrap()
                .is_empty()
        );
    }
    let mut restarted = Disposition::new();
    assert!(run(&mut restarted, &s, Some(&mut r), "confirm").contains("REFUSED"));
}

#[test]
fn confirmation_rechecks_manifest_and_obligation_and_rejects_bad_history() {
    let f = Fixture::new();
    let s = f.entries();
    let mut r = f.review();
    let mut d = Disposition::new();
    assert!(run(&mut d, &s, Some(&mut r), "preview 1 b1 HOLD missing | next").contains("PREVIEW"));
    fs::write(f.root.join("source"), "changed").unwrap();
    assert!(run(&mut d, &s, Some(&mut r), "confirm").contains("DISPOSITION_STALE"));
    fs::write(f.root.join("source"), "original").unwrap();
    assert!(run(&mut d, &s, Some(&mut r), "preview 1 b1 HOLD missing | next").contains("PREVIEW"));
    let mut other = EntryStore::open(&f.root.join("other-store"), &f.root).unwrap();
    other
        .save(1, EntryKind::Work, "deliver", Some("different obligation"))
        .unwrap();
    assert!(run(&mut d, &other, Some(&mut r), "confirm").contains("DISPOSITION_BINDING_CHANGED"));
    assert!(run(&mut d, &s, Some(&mut r), "preview 1 b1 HOLD missing | next").contains("PREVIEW"));
    let file = f.root.join("evidence/b1.json");
    let old = fs::read_to_string(&file).unwrap();
    fs::write(&file, format!("{old} ")).unwrap();
    assert!(
        run(&mut d, &s, Some(&mut r), "confirm").contains("immutable baseline manifest changed")
    );
    assert!(
        s.history()
            .read(aide_desktop::history::Stream::Disposition)
            .unwrap()
            .is_empty()
    );
    s.history()
        .append(
            aide_desktop::history::Stream::Disposition,
            &json!({"version":999}),
        )
        .unwrap();
    assert!(run(&mut d, &s, None, "list 1").contains("DISPOSITION_HISTORY_SCHEMA"));
}

#[cfg(windows)]
#[test]
fn real_console_confirmation_and_restart() {
    use std::os::windows::process::CommandExt;
    let binary = std::env::current_exe().unwrap();
    let helper = "disposition::tests::console_child";
    let listed = std::process::Command::new(&binary)
        .args(["--exact", helper, "--ignored", "--list"])
        .output()
        .unwrap();
    assert!(
        listed.status.success()
            && String::from_utf8_lossy(&listed.stdout)
                .lines()
                .any(|line| line == format!("{helper}: test"))
    );
    let result = std::process::Command::new(binary)
        .args(["--exact", helper, "--ignored", "--nocapture"])
        .creation_flags(0x08000000)
        .status()
        .unwrap();
    assert!(result.success(), "console child exit={result}");
}

#[cfg(windows)]
#[test]
#[ignore = "real OS console helper invoked by parent"]
fn console_child() {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::{
        System::Console::{
            AllocConsole, FreeConsole, GetConsoleWindow, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE,
            SetStdHandle,
        },
        UI::WindowsAndMessaging::{SW_HIDE, ShowWindow},
    };
    unsafe {
        FreeConsole();
        assert_ne!(AllocConsole(), 0);
        ShowWindow(GetConsoleWindow(), SW_HIDE);
    }
    let input = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open("CONIN$")
        .unwrap();
    let output = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open("CONOUT$")
        .unwrap();
    unsafe {
        assert_ne!(SetStdHandle(STD_INPUT_HANDLE, input.as_raw_handle()), 0);
        assert_ne!(SetStdHandle(STD_OUTPUT_HANDLE, output.as_raw_handle()), 0);
    }
    let f = Fixture::new();
    let mut s = f.entries();
    let mut r = f.review();
    let mut d = Disposition::new();
    let mut actor = None;
    for kind in ["HOLD", "DEFER"] {
        let preview = run(
            &mut d,
            &s,
            Some(&mut r),
            &format!("preview 1 b1 {kind} secret reason | private next step"),
        );
        assert!(preview.contains("PREVIEW"), "{preview}");
        let confirmed = run(&mut d, &s, Some(&mut r), "confirm");
        assert!(confirmed.contains("RECORDED"), "{confirmed}");
        let events = s
            .history()
            .read(aide_desktop::history::Stream::Disposition)
            .unwrap();
        let event = &events.last().unwrap().1;
        assert_eq!(event["kind"], kind);
        assert_eq!(event["version"], 1);
        assert_eq!(
            event["binding"]["basis"],
            format!(
                "{:x}",
                Sha256::digest(fs::read(f.root.join("evidence/b1.json")).unwrap())
            )
        );
        assert_eq!(
            event["binding"]["obligation"],
            format!("{:x}", Sha256::digest(b"mandatory proof"))
        );
        let serialized = event.to_string();
        assert!(
            !serialized.contains("secret reason")
                && !serialized.contains("private next step")
                && !serialized.contains("aide-disposition-")
        );
        let this_actor = event["actor"].as_str().unwrap().to_owned();
        assert_eq!(this_actor.len(), 64);
        if let Some(prior) = &actor {
            assert_eq!(prior, &this_actor);
        }
        actor = Some(this_actor);
        assert!(preview.contains(event["binding"]["basis"].as_str().unwrap()));
        drop(s);
        s = EntryStore::open(&f.root.join("entries"), &f.root).unwrap();
        d = Disposition::new();
        r = f.review();
        let listed = run(&mut d, &s, None, "list 1");
        assert!(
            listed.contains(kind)
                && listed.contains("acceptance=blocked")
                && listed.contains(actor.as_deref().unwrap()),
            "{listed}"
        );
        assert!(run(&mut d, &s, Some(&mut r), "confirm").contains("DISPOSITION_NO_PREVIEW"));
    }
    assert_eq!(
        s.history()
            .read(aide_desktop::history::Stream::Disposition)
            .unwrap()
            .len(),
        2
    );
    // Mutation probes: current Work, obligation, policy, basis syntax, workspace,
    // actor and version are checked on replay; a green writer is not admission.
    let valid = s
        .history()
        .read(aide_desktop::history::Stream::Disposition)
        .unwrap()[0]
        .1
        .clone();
    for (index, key) in ["work_digest", "obligation", "policy", "workspace", "basis"]
        .into_iter()
        .enumerate()
    {
        let mut bad = valid.clone();
        bad["binding"][key] = json!(if key == "basis" {
            "not-a-digest".to_owned()
        } else {
            "0".repeat(64)
        });
        let mut target =
            EntryStore::open(&f.root.join(format!("mutation-{index}")), &f.root).unwrap();
        target
            .save(1, EntryKind::Work, "deliver", Some("mandatory proof"))
            .unwrap();
        target
            .history()
            .append(aide_desktop::history::Stream::Disposition, &bad)
            .unwrap();
        assert!(
            run(&mut d, &target, None, "list 1").contains("DISPOSITION_HISTORY_MISMATCH"),
            "{key}"
        );
    }
    // Actual shared-writer I/O refusal must never become a successful decision.
    let p = run(&mut d, &s, Some(&mut r), "preview 1 b1 HOLD missing | next");
    assert!(p.contains("PREVIEW"));
    fs::create_dir(f.root.join("entries/pending")).unwrap();
    let failure = run(&mut d, &s, Some(&mut r), "confirm");
    assert!(
        failure.contains("REFUSED") && !failure.contains("RECORDED"),
        "{failure}"
    );
    assert!(run(&mut d, &s, Some(&mut r), "confirm").contains("DISPOSITION_NO_PREVIEW"));
    assert_eq!(
        s.history()
            .read(aide_desktop::history::Stream::Disposition)
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn preview_write_failure_revokes_confirmation_without_writing() {
    struct ClosedOutput;
    impl std::io::Write for ClosedOutput {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::ErrorKind::BrokenPipe.into())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    let fixture = Fixture::new();
    let entries = fixture.entries();
    let mut review = fixture.review();
    let mut disposition = Disposition::new();
    let failure = disposition.handle(
        &entries,
        Some(&mut review),
        "preview 1 b1 HOLD missing | followup",
        &mut ClosedOutput,
    );
    assert_eq!(failure.unwrap_err().kind(), std::io::ErrorKind::BrokenPipe);
    assert!(
        run(&mut disposition, &entries, Some(&mut review), "confirm")
            .contains("DISPOSITION_NO_PREVIEW")
    );
    assert!(
        entries
            .history()
            .read(aide_desktop::history::Stream::Disposition)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn private_preview_replacement_revokes_confirmation_without_writing() {
    let fixture = Fixture::new();
    let entries = fixture.entries();
    let mut review = fixture.review();
    let mut disposition = Disposition::new();
    for command in [
        "preview 1 b1 HOLD client-secret=demo1234 | get proof",
        "preview 1 b1 DEFER get proof | [sensitive] demo1234",
    ] {
        assert!(
            run(
                &mut disposition,
                &entries,
                Some(&mut review),
                "preview 1 b1 HOLD reason | followup"
            )
            .contains("PREVIEW")
        );
        let output = run(&mut disposition, &entries, Some(&mut review), command);
        assert!(output.contains("DISPOSITION_SENSITIVE"), "{output}");
        assert!(!output.contains("demo1234"));
        assert!(
            run(&mut disposition, &entries, Some(&mut review), "confirm")
                .contains("DISPOSITION_NO_PREVIEW")
        );
        assert!(
            entries
                .history()
                .read(aide_desktop::history::Stream::Disposition)
                .unwrap()
                .is_empty()
        );
    }
}
