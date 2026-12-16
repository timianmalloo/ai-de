use super::*;
use crate::profiles::Profiles;
use std::io::{Write, stdin};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static PROBE_TEST: Mutex<()> = Mutex::new(());

struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let time = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let root = std::env::temp_dir().join(format!(
            "aide-native-profiles-{}-{}-{}",
            std::process::id(),
            time.as_nanos(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        fs::create_dir(&root).unwrap();
        Self { root }
    }

    fn exe(&self, name: &str) -> PathBuf {
        let target = self.root.join(name);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::copy(std::env::current_exe().unwrap(), &target).unwrap();
        target
    }

    fn host(&self) -> Host {
        Host {
            profile: Some(self.root.clone()),
            local: Some(self.root.clone()),
            roaming: Some(self.root.clone()),
            system: folder(&SYSTEM),
            runner: ProbeRunner::default(),
        }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        // The fixture exclusively owns this newly created directory. A child
        // being reaped by Windows can briefly retain a mapped image.
        for _ in 0..25 {
            if fs::remove_dir_all(&self.root).is_ok() || !self.root.exists() {
                return;
            }
            std::thread::sleep(Duration::from_millis(15));
        }
        if !std::thread::panicking() {
            panic!("fixture directory could not be removed");
        }
    }
}

fn call(profiles: &mut Profiles, args: &str) -> String {
    let mut out = Vec::new();
    profiles.handle(args, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn inventory_rejects_shims_hardlinks_and_unlisted_locations() {
    let fixture = Fixture::new();
    let copy = fixture.exe("checkout/codex.exe");
    fs::create_dir_all(fixture.root.join(".local/bin")).unwrap();
    fs::write(fixture.root.join(".local/bin/codex.cmd"), "arbitrary shell").unwrap();
    let trusted = fixture.root.join(".local/bin/codex.exe");
    let host = fixture.host();
    let absent = host.inventory(Family::Codex);
    assert!(absent.candidates.is_empty());
    assert!(!absent.incomplete);
    fs::write(&trusted, "script named as an executable").unwrap();
    let invalid = host.inventory(Family::Codex);
    assert!(invalid.candidates.is_empty());
    assert!(invalid.incomplete);
    fs::remove_file(&trusted).unwrap();
    fs::hard_link(copy, &trusted).unwrap();
    let hard_link = host.inventory(Family::Codex);
    assert!(hard_link.candidates.is_empty());
    assert!(hard_link.incomplete);
}

#[test]
fn selected_bytes_must_match_before_status_can_launch() {
    let fixture = Fixture::new();
    let path = fixture.exe(".local/bin/codex.exe");
    let mut profiles = Profiles {
        host: fixture.host(),
        selected: None,
    };
    assert!(call(&mut profiles, "select codex user-native").contains("Selected codex"));

    // Change a harmless byte in the image suffix, preserving size, timestamps
    // and the OS file ID. An identity check based only on metadata misses this.
    let mut file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&path)
        .unwrap();
    let metadata = file.metadata().unwrap();
    file.seek(SeekFrom::End(-1)).unwrap();
    let mut byte = [0];
    file.read_exact(&mut byte).unwrap();
    file.seek(SeekFrom::End(-1)).unwrap();
    file.write_all(&[byte[0] ^ 0xff]).unwrap();
    file.set_times(fs::FileTimes::new().set_modified(metadata.modified().unwrap()))
        .unwrap();
    drop(file);
    for command in ["check", "check-native --allow-network"] {
        let receipt = call(&mut profiles, command);
        assert!(receipt.contains("PROFILE_CANDIDATE_CHANGED"), "{receipt}");
        assert!(receipt.contains("Dispatch: blocked"), "{receipt}");
    }
}

#[test]
fn refused_replacement_clears_destination_before_either_check_can_launch() {
    let _probe_test = PROBE_TEST.lock().unwrap_or_else(|error| error.into_inner());
    let fixture = Fixture::new();
    fixture.exe(".local/bin/codex.exe");
    let stale = fixture.exe(".local/bin/claude.exe");
    let oversized = fixture.exe(".local/bin/grok.exe");
    fs::OpenOptions::new()
        .write(true)
        .open(oversized)
        .unwrap()
        .set_len(512 * 1024 * 1024 + 1)
        .unwrap();
    let mut profiles = Profiles {
        host: fixture.host(),
        selected: None,
    };
    assert!(
        call(&mut profiles, "list")
            .contains("Anthropic / Claude Code [claude] | Installation: installed")
    );
    fs::remove_file(stale).unwrap();
    let too_long = format!("select codex {}", "x".repeat(256));
    let mut failures = Vec::new();
    for (selection, code) in [
        ("select claude user-native", "PROFILE_CANDIDATE_UNAVAILABLE"),
        ("select grok user-native", "PROFILE_CANDIDATE_CHANGED"),
        ("select codex missing", "PROFILE_CANDIDATE_UNAVAILABLE"),
        ("select unknown user-native", "PROFILE_UNKNOWN_FAMILY"),
        ("select codex ../codex.exe", "PROFILE_COMMAND_REFUSED"),
        ("select codex user-native extra", "PROFILE_COMMAND_REFUSED"),
        ("select codex", "PROFILE_COMMAND_REFUSED"),
        ("select", "PROFILE_COMMAND_REFUSED"),
        (&too_long, "PROFILE_COMMAND_REFUSED"),
    ] {
        assert!(call(&mut profiles, "select codex user-native").contains("Selected codex"));
        assert!(call(&mut profiles, selection).contains(code), "{selection}");
        for (command, expected) in [
            ("status", "No selected profile"),
            ("check", "PROFILE_SELECTION_REQUIRED"),
            ("check-native --allow-network", "PROFILE_SELECTION_REQUIRED"),
        ] {
            let reply = call(&mut profiles, command);
            if !reply.contains(expected) {
                failures.push(format!("{selection:?} -> {command}: {reply}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert_eq!(
        profiles.host.runner.submissions.get(),
        0,
        "a refused selection submitted a vendor probe"
    );
}

fn fixture_run(
    runner: &ProbeRunner,
    fixture: &Fixture,
    name: &str,
    timeout: Duration,
) -> Result<Output, &'static str> {
    let exe = fixture.exe(name);
    let image = Arc::new(Executable::open(&exe).unwrap());
    let mut command = Command::new(&exe);
    command
        .env_clear()
        .env("AIDE_FIXTURE_PROBE_SLOT", ProbeSlot::name())
        .current_dir(folder(&SYSTEM).unwrap())
        .args([
            "--exact",
            "profiles::native::tests::probe_child_fixture",
            "--nocapture",
            "--ignored",
        ]);
    runner.run(Probe::Version, timeout, move |deadline| {
        run(command, image, deadline)
    })
}

#[test]
fn real_child_has_bounded_output_closed_stdin_and_no_descendants() {
    let _probe_test = PROBE_TEST.lock().unwrap_or_else(|error| error.into_inner());
    let fixture = Fixture::new();
    let runner = ProbeRunner::default();
    let output = fixture_run(
        &runner,
        &fixture,
        "probe-capture.exe",
        Duration::from_secs(4),
    )
    .unwrap_or_else(|code| panic!("{code}"));
    assert_eq!(output.exit, Some(0));
    assert!(String::from_utf8_lossy(&output.stdout).contains("probe fixture stdout"));
    assert_eq!(
        String::from_utf8_lossy(&output.stderr).trim(),
        "probe fixture stderr"
    );

    assert!(matches!(
        fixture_run(
            &runner,
            &fixture,
            "probe-overflow.exe",
            Duration::from_secs(4)
        ),
        Err("PROFILE_PROBE_OUTPUT_LIMIT")
    ));
    assert!(fixture.root.join("overflow-completed").is_file());
}

#[test]
fn timed_out_probe_finishes_naturally_under_containment() {
    let _probe_test = PROBE_TEST.lock().unwrap_or_else(|error| error.into_inner());
    let fixture = Fixture::new();
    let runner = ProbeRunner::default();
    let other_runner = ProbeRunner::default();
    let started = Instant::now();
    assert!(matches!(
        fixture_run(
            &runner,
            &fixture,
            "probe-timeout.exe",
            Duration::from_secs(2)
        ),
        Err("PROFILE_PROBE_TIMEOUT")
    ));
    assert!(started.elapsed() < Duration::from_secs(4));
    assert!(
        fixture.root.join("started").is_file(),
        "child never executed"
    );
    assert!(
        !fixture.root.join("completed").exists(),
        "child already exited"
    );
    assert!(matches!(
        fixture_run(
            &runner,
            &fixture,
            "probe-capture.exe",
            Duration::from_secs(2)
        ),
        Err("PROFILE_PROBE_BUSY")
    ));
    assert!(matches!(
        fixture_run(
            &other_runner,
            &fixture,
            "probe-capture.exe",
            Duration::from_secs(2)
        ),
        Err("PROFILE_PROBE_BUSY")
    ));
    assert!(
        !fixture.root.join("capture-started").exists(),
        "overlapping probe launched"
    );
    fs::write(fixture.root.join("may-finish"), "continue").unwrap();
    drop(runner); // Normal shutdown must wait for natural completion.
    assert_eq!(
        fs::read_to_string(fixture.root.join("completed"))
            .as_deref()
            .ok(),
        Some("slot busy, descendant blocked")
    );
    assert!(
        fixture_run(
            &other_runner,
            &fixture,
            "probe-capture.exe",
            Duration::from_secs(4)
        )
        .is_ok()
    );
}

#[test]
#[ignore = "owned child fixture invoked explicitly by the process test"]
fn probe_child_fixture() {
    let this = std::env::current_exe().unwrap();
    match this.file_name().and_then(|name| name.to_str()) {
        Some("probe-capture.exe") => {
            fs::write(this.with_file_name("capture-started"), "running").unwrap();
            assert_eq!(stdin().read(&mut [0]).unwrap(), 0);
            assert_eq!(std::env::current_dir().unwrap(), folder(&SYSTEM).unwrap());
            // A safe test-harness listing would succeed if the job allowed a
            // child. This process must fail to create it even by absolute path.
            assert!(Command::new(this).arg("--list").spawn().is_err());
            println!("probe fixture stdout");
            eprintln!("probe fixture stderr");
        }
        Some("probe-overflow.exe") => {
            println!("{}", "x".repeat(STREAM_LIMIT * 32));
            fs::write(this.with_file_name("overflow-completed"), "done").unwrap();
        }
        Some("probe-timeout.exe") => {
            let root = this.parent().unwrap();
            fs::write(root.join("started"), "running").unwrap();
            let deadline = Instant::now() + Duration::from_secs(10);
            while !root.join("may-finish").is_file() {
                assert!(Instant::now() < deadline, "fixture was never released");
                thread::sleep(Duration::from_millis(25));
            }
            println!("{}", "x".repeat(STREAM_LIMIT * 32));
            let name = std::env::var("AIDE_FIXTURE_PROBE_SLOT").unwrap();
            assert!(matches!(ProbeSlot::take(&name), Err("PROFILE_PROBE_BUSY")));
            let result = match Command::new(&this).arg("--list").spawn() {
                Err(_) => "slot busy, descendant blocked",
                Ok(mut child) => {
                    child.wait().unwrap();
                    "descendant ran"
                }
            };
            fs::write(root.join("completed"), result).unwrap();
        }
        _ => {}
    }
}
