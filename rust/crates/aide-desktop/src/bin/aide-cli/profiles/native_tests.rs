use super::*;
use crate::profiles::Profiles;
use std::io::{Write, stdin};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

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
    assert!(
        call(&mut profiles, "select codex non-existent").contains("PROFILE_CANDIDATE_UNAVAILABLE")
    );
    assert!(call(&mut profiles, "status").contains("Selected codex / user-native"));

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

fn fixture_run(fixture: &Fixture, name: &str, timeout: Duration) -> Result<Output, &'static str> {
    let exe = fixture.exe(name);
    let image = Executable::open(&exe).unwrap();
    let mut command = Command::new(&exe);
    command
        .env_clear()
        .current_dir(folder(&SYSTEM).unwrap())
        .args([
            "--exact",
            "profiles::native::tests::probe_child_fixture",
            "--nocapture",
            "--ignored",
        ]);
    run(command, &image, timeout)
}

#[test]
fn real_child_has_bounded_output_closed_stdin_and_no_descendants() {
    let fixture = Fixture::new();
    let output = fixture_run(&fixture, "probe-capture.exe", Duration::from_secs(4))
        .unwrap_or_else(|code| panic!("{code}"));
    assert_eq!(output.exit, Some(0));
    assert!(String::from_utf8_lossy(&output.stdout).contains("probe fixture stdout"));
    assert_eq!(
        String::from_utf8_lossy(&output.stderr).trim(),
        "probe fixture stderr"
    );

    assert!(matches!(
        fixture_run(&fixture, "probe-overflow.exe", Duration::from_secs(4)),
        Err("PROFILE_PROBE_OUTPUT_LIMIT")
    ));
    assert!(matches!(
        fixture_run(&fixture, "probe-timeout.exe", Duration::from_secs(2)),
        Err("PROFILE_PROBE_TIMEOUT")
    ));
}

#[test]
#[ignore = "owned child fixture invoked explicitly by the process test"]
fn probe_child_fixture() {
    let this = std::env::current_exe().unwrap();
    match this.file_name().and_then(|name| name.to_str()) {
        Some("probe-capture.exe") => {
            assert_eq!(stdin().read(&mut [0]).unwrap(), 0);
            assert_eq!(std::env::current_dir().unwrap(), folder(&SYSTEM).unwrap());
            // A safe test-harness listing would succeed if the job allowed a
            // child. This process must fail to create it even by absolute path.
            assert!(Command::new(this).arg("--list").spawn().is_err());
            println!("probe fixture stdout");
            eprintln!("probe fixture stderr");
        }
        Some("probe-overflow.exe") => println!("{}", "x".repeat(STREAM_LIMIT + 1)),
        Some("probe-timeout.exe") => std::thread::sleep(Duration::from_secs(20)),
        _ => {}
    }
}
