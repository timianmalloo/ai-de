//! Exercise the shipped console binaries on a fresh Windows pseudoconsole.
#![cfg(windows)]

// Reuse the Windows launcher with hidden startup in the process-level console test.
#[path = "../src/native_host/environment.rs"]
mod environment;
#[allow(dead_code)]
#[path = "../src/native_host/paths.rs"]
mod paths;
#[allow(dead_code)]
#[path = "../src/native_host/process.rs"]
mod process;

use std::env;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::mem::{size_of, size_of_val};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr::{null, null_mut};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{HANDLE, INVALID_HANDLE_VALUE, WAIT_OBJECT_0, WAIT_TIMEOUT};
use windows_sys::Win32::System::Console::{
    AttachConsole, COORD, ClosePseudoConsole, CreatePseudoConsole, FreeConsole, GetConsoleMode,
    GetConsoleProcessList, GetConsoleWindow, HPCON, INPUT_RECORD, KEY_EVENT, KEY_EVENT_RECORD,
    KEY_EVENT_RECORD_0, WriteConsoleInputW,
};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, IsProcessInJob,
};
use windows_sys::Win32::System::Threading::{
    CREATE_NO_WINDOW, CREATE_UNICODE_ENVIRONMENT, CreateProcessW, DeleteProcThreadAttributeList,
    EXTENDED_STARTUPINFO_PRESENT, GetCurrentProcess, GetExitCodeProcess,
    InitializeProcThreadAttributeList, OpenProcess, PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE,
    PROCESS_INFORMATION, PROCESS_SYNCHRONIZE, STARTF_USESHOWWINDOW, STARTF_USESTDHANDLES,
    STARTUPINFOEXW, STARTUPINFOW, TerminateProcess, UpdateProcThreadAttribute, WaitForSingleObject,
};

use windows_sys::Win32::UI::WindowsAndMessaging::{IsWindowVisible, SW_HIDE};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreatePipe(read: *mut HANDLE, write: *mut HANDLE, attributes: *const u8, size: u32) -> i32;
}

const DEADLINE: Duration = Duration::from_secs(12);

struct Fixture {
    root: PathBuf,
    workspace: PathBuf,
    desktop: PathBuf,
}

impl Fixture {
    fn new(with_tools: bool) -> Self {
        let time = fixture::stamp();
        let root = env::temp_dir().join(format!("aide-native-{}-{}", std::process::id(), time));
        fs::create_dir(&root).unwrap();
        let workspace = root.join("workspace files");
        let binaries = root.join("product binaries");
        let fake = root.join("fake");
        for directory in [&workspace, &binaries, &fake] {
            fs::create_dir(directory).unwrap();
        }
        let desktop = binaries.join("aide-desktop.exe");
        fs::copy(env!("CARGO_BIN_EXE_aide-desktop"), &desktop).unwrap();
        fs::copy(env!("CARGO_BIN_EXE_aide-cli"), fake.join("aide-cli.exe")).unwrap();
        fs::copy(env!("CARGO_BIN_EXE_aide-cli"), fake.join("pwsh.exe")).unwrap();
        if with_tools {
            fs::copy(
                env!("CARGO_BIN_EXE_aide-cli"),
                binaries.join("aide-cli.exe"),
            )
            .unwrap();
        }
        fs::write(workspace.join("offline.fixture"), "offline read").unwrap();
        fs::write(
            workspace.join("profile.ps1"),
            "Set-Content -LiteralPath profile-ran.fixture -Value entered",
        )
        .unwrap();
        Self {
            root,
            workspace,
            desktop,
        }
    }

    fn open(&self, workspace: &Path) -> Terminal {
        Terminal::new(&self.desktop, workspace, &self.root)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

struct PseudoConsole(HPCON);

impl Drop for PseudoConsole {
    fn drop(&mut self) {
        // The background reader drains output while ConPTY closes.
        unsafe { ClosePseudoConsole(self.0) };
    }
}

struct Terminal {
    _console: PseudoConsole,
    process: OwnedHandle,
    input: File,
    output: Receiver<Vec<u8>>,
    pending: Vec<u8>,
}

impl Terminal {
    fn new(executable: &Path, workspace: &Path, root: &Path) -> Self {
        let (console_input, input) = pipe();
        let (mut reader, console_output) = pipe();
        let mut hpcon = 0;
        // Both pipe ends stay open through creation. ConPTY retains duplicates.
        let status = unsafe {
            CreatePseudoConsole(
                COORD { X: 150, Y: 32 },
                console_input.as_raw_handle(),
                console_output.as_raw_handle(),
                0,
                &mut hpcon,
            )
        };
        assert!(status >= 0, "CreatePseudoConsole returned {status:#x}");
        let console = PseudoConsole(hpcon);
        drop((console_input, console_output));

        let (sender, output) = mpsc::channel();
        thread::spawn(move || {
            let mut bytes = [0; 4096];
            while let Ok(count) = reader.read(&mut bytes) {
                if count == 0 || sender.send(bytes[..count].to_vec()).is_err() {
                    break;
                }
            }
        });

        let application: Vec<_> = executable.as_os_str().encode_wide().chain([0]).collect();
        let directory: Vec<_> = workspace.as_os_str().encode_wide().chain([0]).collect();
        let fake = root.join("fake");
        let mut environment = Vec::new();
        for (name, value) in [
            (
                "AIDE_HOST_TOOLS",
                fake.join("aide-cli.exe").into_os_string(),
            ),
            ("AIDE_TEST_CREDENTIAL", "fixture-secret".into()),
            ("APPDATA", fake.clone().into_os_string()),
            ("PATH", fake.clone().into_os_string()),
            ("ProgramFiles", fake.into_os_string()),
            ("USERPROFILE", root.join("fake").into_os_string()),
            ("CARGO_HOME", root.join("fake").into_os_string()),
            ("RUSTUP_HOME", root.join("fake").into_os_string()),
            ("SystemRoot", env::var_os("SystemRoot").unwrap()),
            ("TEMP", root.into()),
            ("TMP", root.into()),
        ] {
            environment.extend(
                name.encode_utf16()
                    .chain([b'=' as u16])
                    .chain(value.encode_wide())
                    .chain([0]),
            );
        }
        environment.push(0);

        let mut attributes_size = 0;
        unsafe { InitializeProcThreadAttributeList(null_mut(), 1, 0, &mut attributes_size) };
        assert!(attributes_size > 0);
        let mut storage = vec![0usize; attributes_size.div_ceil(size_of::<usize>())];
        let attributes = storage.as_mut_ptr().cast();
        assert_ne!(
            unsafe { InitializeProcThreadAttributeList(attributes, 1, 0, &mut attributes_size) },
            0
        );
        let mut process = PROCESS_INFORMATION::default();
        let mut startup = STARTUPINFOEXW::default();
        startup.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
        // Otherwise Windows may copy the test runner's redirected handles into the ConPTY.
        startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        startup.StartupInfo.hStdInput = INVALID_HANDLE_VALUE;
        startup.StartupInfo.hStdOutput = INVALID_HANDLE_VALUE;
        startup.StartupInfo.hStdError = INVALID_HANDLE_VALUE;
        startup.lpAttributeList = attributes;
        // The pseudoconsole attribute takes the HPCON value, unlike HANDLE_LIST and JOB_LIST.
        let result = unsafe {
            let updated = UpdateProcThreadAttribute(
                attributes,
                0,
                PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE as usize,
                hpcon as *const _,
                size_of_val(&hpcon),
                null_mut(),
                null(),
            );
            let started = updated != 0
                && CreateProcessW(
                    application.as_ptr(),
                    null_mut(),
                    null(),
                    null(),
                    0,
                    EXTENDED_STARTUPINFO_PRESENT | CREATE_UNICODE_ENVIRONMENT,
                    environment.as_ptr().cast(),
                    directory.as_ptr(),
                    &startup.StartupInfo,
                    &mut process,
                ) != 0;
            let result = started
                .then_some(())
                .ok_or_else(std::io::Error::last_os_error);
            DeleteProcThreadAttributeList(attributes);
            result
        };
        result.unwrap();
        // Windows returned new handles after a successful process creation.
        let process = unsafe {
            drop(OwnedHandle::from_raw_handle(process.hThread));
            OwnedHandle::from_raw_handle(process.hProcess)
        };
        Self {
            _console: console,
            process,
            input,
            output,
            pending: Vec::new(),
        }
    }

    fn send(&mut self, text: &str) {
        self.input.write_all(text.as_bytes()).unwrap();
    }

    fn until(&mut self, expected: &str) {
        let deadline = Instant::now() + DEADLINE;
        loop {
            self.pending = terminal_text(&self.pending);
            if let Some(index) = self
                .pending
                .windows(expected.len())
                .position(|part| part == expected.as_bytes())
            {
                self.pending.drain(..index + expected.len());
                return;
            }
            assert!(
                Instant::now() < deadline,
                "waiting for {expected:?} exceeded the deadline"
            );
            assert!(
                self.pending.len() < 1024 * 1024,
                "waiting for {expected:?} exceeded the output limit"
            );
            match self
                .output
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            {
                Ok(chunk) => self.pending.extend(chunk),
                Err(error) => panic!(
                    "waiting for {expected:?}: {error}\n{}",
                    String::from_utf8_lossy(&self.pending)
                ),
            }
        }
    }

    fn exit_code(&mut self) -> u32 {
        let handle = self.process.as_raw_handle();
        assert_eq!(
            unsafe { WaitForSingleObject(handle, DEADLINE.as_millis() as u32) },
            WAIT_OBJECT_0
        );
        let mut code = 0;
        assert_ne!(unsafe { GetExitCodeProcess(handle, &mut code) }, 0);
        code
    }
}

// ConPTY may split an echoed word with cursor/style sequences at any byte.
// Retain unfinished sequences until the next read instead of matching raw VT bytes.
fn terminal_text(bytes: &[u8]) -> Vec<u8> {
    let mut text = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != 0x1b {
            text.push(bytes[i]);
            i += 1;
            continue;
        }
        let start = i;
        let Some(&kind) = bytes.get(i + 1) else {
            text.extend_from_slice(&bytes[start..]);
            break;
        };
        i += 2;
        if kind == b'[' {
            while i < bytes.len() && !(0x40..=0x7e).contains(&bytes[i]) {
                i += 1;
            }
            if i == bytes.len() {
                text.extend_from_slice(&bytes[start..]);
                break;
            }
            i += 1;
        } else if kind == b']' {
            while i < bytes.len()
                && bytes[i] != 7
                && !(bytes[i] == 0x1b && bytes.get(i + 1) == Some(&b'\\'))
            {
                i += 1;
            }
            if i == bytes.len() {
                text.extend_from_slice(&bytes[start..]);
                break;
            }
            i += if bytes[i] == 7 { 1 } else { 2 };
        }
    }
    text
}

impl Drop for Terminal {
    fn drop(&mut self) {
        let process = self.process.as_raw_handle();
        unsafe { TerminateProcess(process, 1) };
    }
}

fn fixture_process(pid_file: &Path) -> OwnedHandle {
    let pid = fs::read_to_string(pid_file)
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    let handle = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, pid) };
    assert!(!handle.is_null(), "fixture process {pid} was not openable");
    // OpenProcess returns a new handle on success.
    unsafe { OwnedHandle::from_raw_handle(handle) }
}

fn pipe() -> (File, File) {
    let (mut read, mut write) = (null_mut(), null_mut());
    assert_ne!(unsafe { CreatePipe(&mut read, &mut write, null(), 0) }, 0);
    // Windows returned new handles after successful creation.
    unsafe { (File::from_raw_handle(read), File::from_raw_handle(write)) }
}

#[test]
fn native_first_key_tools_round_trip_and_session_restore() {
    let fixture = Fixture::new(true);
    let mut terminal = fixture.open(&fixture.workspace);
    terminal.until("AI-DE | PowerShell");
    terminal.until("exit to close.");
    terminal
        .send("Write-Output ('native=' + (21*2) + ';clean=' + (-not $env:AIDE_TEST_CREDENTIAL))\r");
    terminal.until("native=42;clean=True");
    assert!(!fixture.workspace.join("profile-ran.fixture").exists());

    terminal.send("Set-Location ..\r");
    terminal.send("aide\r");
    terminal.until("AI-DE local workbench");
    terminal.until("aide>");
    terminal.send("files\r");
    terminal.until("offline.fixture");
    terminal.until("aide>");
    terminal.send("investigate new 7 Offline question\r");
    terminal.until("Saved investigate 7");
    terminal.until("aide>");
    terminal.send("notebook new 7\r");
    terminal.until("aide>");
    terminal.send("notebook line session-only-scratch\r");
    terminal.until("aide>");
    terminal.send("notebook save\r");
    terminal.until("Saved revision 2");
    terminal.until("aide>");
    terminal.send("note retained-across-visits\r");
    terminal.until("aide>");
    terminal.send("quit\r");
    terminal.until("PS ");

    terminal.send("Write-Output 'abcd'\x1b[D\x1b[D\x1b[D");
    terminal.until("abcd");
    terminal.send("\x1b[24;3~"); // Alt+F12, sent to this private ConPTY.
    terminal.until("AI-DE local workbench");
    terminal.until("aide>");
    terminal.send("restore\r");
    terminal.until("retained-across-visits");
    terminal.until("aide>");
    terminal.send("notebook open 7 2\r");
    terminal.until("aide>");
    terminal.send("notebook show\r");
    terminal.until("session-only-scratch");
    terminal.until("aide>");
    terminal.send("quit\r");
    terminal.until("abcd");
    terminal.send("X\r");
    terminal.until("\r\nabXcd");

    terminal.send("aide-tools --data 'explicit data; ampersand & space'\r");
    terminal.until("AI-DE local workbench");
    terminal.until("aide>");
    terminal.send("note explicit-data-argument\r");
    terminal.until("aide>");
    terminal.send("quit\r");
    terminal.until("PS ");
    terminal.send("exit\r");
    assert_eq!(terminal.exit_code(), 0);
    assert!(
        fixture
            .workspace
            .join("explicit data; ampersand & space")
            .is_dir()
    );
    assert!(!fixture.root.read_dir().unwrap().any(|entry| {
        entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with("aide-desktop-")
    }));
}

#[test]
fn missing_sibling_preserves_shell_and_host_termination_reaps_it() {
    let fixture = Fixture::new(false);
    let mut terminal = fixture.open(&fixture.workspace);
    terminal.until("NATIVE_TOOLS_UNAVAILABLE");
    terminal.until("exit to close.");
    terminal.send("aide-tools\r");
    terminal.until("NATIVE_TOOLS_UNAVAILABLE");
    terminal
        .send("Set-Content -LiteralPath runner.pid -Value $PID; Write-Output ('SHELL' + '-OK')\r");
    terminal.until("SHELL-OK");
    let pid = fs::read_to_string(fixture.workspace.join("runner.pid"))
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    // Intentionally terminate the desktop without closing its console or asking PowerShell to exit.
    let shell = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, pid) };
    assert!(!shell.is_null(), "native PowerShell PID was not openable");
    let shell = unsafe { OwnedHandle::from_raw_handle(shell) };
    assert_ne!(
        unsafe { TerminateProcess(terminal.process.as_raw_handle(), 19) },
        0
    );
    assert_eq!(terminal.exit_code(), 19);
    assert_eq!(
        unsafe { WaitForSingleObject(shell.as_raw_handle(), DEADLINE.as_millis() as u32) },
        WAIT_OBJECT_0,
        "PowerShell outlived the desktop job"
    );
}

#[test]
fn junction_workspace_is_refused_before_powershell_launch() {
    let fixture = Fixture::new(true);
    let alias = fixture.root.join("workspace-alias");
    let command = Path::new(&env::var_os("SystemRoot").unwrap())
        .join("System32")
        .join("cmd.exe");
    let result = Command::new(command)
        .current_dir(&fixture.root)
        .args(["/d", "/c", "mklink", "/J"])
        .arg(&alias)
        .arg(&fixture.workspace)
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");

    let mut terminal = fixture.open(&alias);
    terminal.until("NATIVE_WORKSPACE_REFUSED");
    assert_eq!(terminal.exit_code(), 70);
}

#[test]
fn native_developer_tools_are_session_only_and_tools_stays_minimal() {
    let fixture = Fixture::new(true);
    let fake_profile = fixture.root.join("fake");
    fs::create_dir_all(fake_profile.join(".cargo/bin")).unwrap();
    fs::create_dir(fake_profile.join(".rustup")).unwrap();
    fs::copy(
        env!("CARGO_BIN_EXE_aide-cli"),
        fake_profile.join(".cargo/bin/rustup.exe"),
    )
    .unwrap();
    fs::copy(
        env!("CARGO_BIN_EXE_aide-cli"),
        fixture.workspace.join("git.exe"),
    )
    .unwrap();
    fs::copy(
        env!("CARGO_BIN_EXE_aide-cli"),
        fixture.workspace.join("pwsh.exe"),
    )
    .unwrap();
    let mut terminal = fixture.open(&fixture.workspace);
    terminal.until("exit to close.");
    terminal.send("Write-Output ('DEFERRED' + ':' + (-not (Test-Path (Join-Path $env:USERPROFILE 'rust-bin'))) + ':' + (-not $env:RUSTUP_HOME) + ':' + (-not (Get-Command cargo -ErrorAction SilentlyContinue)) + ':' + (-not ($env:PATH -match '\\.cargo|rust-bin')))\r");
    terminal.until("DEFERRED:True:True:True:True");
    terminal.send("Write-Output ('DEFAULT' + ':' + [bool](Get-Command git -ErrorAction SilentlyContinue) + ':' + [bool](Get-Command dotnet -ErrorAction SilentlyContinue) + ':' + [bool](Get-Command node -ErrorAction SilentlyContinue))\r");
    terminal.until("DEFAULT:True:True:True");
    terminal.send(
        "git init --quiet; git status --porcelain; Write-Output ('GIT' + ':' + $LASTEXITCODE)\r",
    );
    terminal.until("GIT:0");
    terminal.send("dotnet --version; Write-Output ('DOTNET' + ':' + $LASTEXITCODE)\r");
    terminal.until("DOTNET:0");
    terminal.send("function global:Add-Type { throw 'C# compilation is forbidden in this fixture' }; Set-Variable -Name CompileGuard -Value 'active'\r");
    terminal.send("aide-dev unexpected\r");
    terminal.until("NATIVE_DEV_ARGUMENTS");
    terminal.send("try { $null = Start-AideHostHelper @{ mode = 'rust'; destination = 'misdirected' } } catch { Write-Output ('HELPER' + '-REFUSED') }\r");
    terminal.until("HELPER-REFUSED");
    assert!(!fixture.workspace.join("misdirected").exists());
    terminal.send("aide-dev\r");
    terminal.until("NATIVE_DEV_READY");
    terminal.send("Write-Output ('ISOLATED' + ':' + (-not $env:AIDE_TEST_CREDENTIAL) + ':' + ($env:CARGO_HOME -like ($env:USERPROFILE + '*')) + ':' + (-not ($script:AideHostEnvironment.PATH -match 'cargo|Git|dotnet|nodejs')))\r");
    terminal.until("ISOLATED:True:True:True");
    terminal.send("Write-Output ('HISTORY' + ':' + (Get-PSReadLineOption).HistorySaveStyle + ':' + (-not $script:AideHostEnvironment.ContainsKey('RUSTUP_HOME')) + ':' + ((Get-Command git).Source -eq (Join-Path ([Environment]::GetFolderPath('ProgramFiles')) 'Git/cmd/git.exe')))\r");
    terminal.until("HISTORY:SaveNothing:True:True");
    terminal.send("Write-Output ('PINNED' + ':' + ($CompileGuard -eq 'active') + ':' + (-not ('Aide.SessionRust' -as [type])) + ':' + ($env:RUSTUP_HOME -eq (Join-Path ([Environment]::GetFolderPath('UserProfile')) '.rustup'))); Set-Content -LiteralPath helper.pid -Value $script:AideHostRust.Reply.pid; Set-Content -LiteralPath helper.bin -Value (Split-Path (Get-Command cargo).Source)\r");
    terminal.until("PINNED:True:True:True");
    terminal.send("Write-Output ('HELPER' + '-PROBED')\r");
    terminal.until("HELPER-PROBED");
    let helper = fixture_process(&fixture.workspace.join("helper.pid"));
    let bin = PathBuf::from(
        fs::read_to_string(fixture.workspace.join("helper.bin"))
            .unwrap()
            .trim(),
    );
    assert!(bin.starts_with(&fixture.root));
    assert!(
        ["cargo.exe", "rustc.exe", "rustup.exe"]
            .iter()
            .all(|name| bin.join(name).is_file())
    );
    assert_eq!(
        unsafe { WaitForSingleObject(helper.as_raw_handle(), 0) },
        WAIT_TIMEOUT
    );

    let rust = fixture.workspace.join("rust");
    fs::create_dir_all(rust.join("src")).unwrap();
    // Copy only known repository Cargo inputs, never a user's Cargo home/config.
    let core = Path::new(env!("CARGO_MANIFEST_DIR")).join("../aide-core");
    fs::copy(core.join("Cargo.toml"), rust.join("Cargo.toml")).unwrap();
    fs::copy(core.join("src/lib.rs"), rust.join("src/lib.rs")).unwrap();
    fs::write(
        rust.join("Cargo.lock"),
        "version = 4\n\n[[package]]\nname = \"aide-core\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    terminal.send("$metadata = cargo metadata --manifest-path rust/Cargo.toml --locked --offline --no-deps --format-version 1 | ConvertFrom-Json; Write-Output ('CARGO' + ':' + $LASTEXITCODE + ':' + $metadata.packages[0].name)\r");
    terminal.until("CARGO:0:aide-core");
    fs::write(
        fixture.workspace.join("probe-tools.ps1"),
        concat!(
            "[Console]::WriteLine(('TOOLS-PROBED' + ':' + (-not $env:AIDE_TEST_CREDENTIAL)",
            " + ':' + (-not $env:RUSTUP_HOME) + ':' + (-not $env:CARGO_HOME)",
            " + ':' + (-not ($env:PATH -match '\\.cargo|rust-bin|Git|dotnet|nodejs'))))\n",
        ),
    )
    .unwrap();
    terminal.send("$env:AIDE_TEST_CREDENTIAL = 'added-after-startup'; aide\r");
    terminal.until("aide>");
    terminal.send("draft pwsh -NoProfile -File probe-tools.ps1\r");
    terminal.until("aide>");
    terminal.send("run\r");
    terminal.until("TOOLS-PROBED:True:True:True:True");
    terminal.send("stop\r");
    terminal.until("aide>");
    terminal.send("quit\r");
    terminal.until("PS ");
    terminal.send("cargo metadata --manifest-path rust/Cargo.toml --locked --offline --no-deps --format-version 1 > $null; Write-Output ('RETURN' + ':' + $LASTEXITCODE)\r");
    terminal.until("RETURN:0");
    terminal.send("aide-dev; $bin = Split-Path (Get-Command cargo).Source; Write-Output ('REPEAT' + ':' + (@($env:PATH.Split(';') | Where-Object { $_ -eq $bin }).Count) + ':' + ($script:AideHostRust.Reply.pid -eq (Get-Content helper.pid)) + ':' + ($bin -eq (Get-Content helper.bin)))\r");
    terminal.until("REPEAT:1:True:True");
    terminal.send("Write-Output ('SLEEP' + '-READY'); Start-Sleep -Seconds 60\r");
    terminal.until("SLEEP-READY");
    terminal.send("\x03");
    terminal.until("PS ");
    terminal.send("Write-Output ('INTERRUPTED' + ':' + (Test-Path (Get-Command cargo).Source))\r");
    terminal.until("INTERRUPTED:True");
    terminal.send("exit\r");
    assert_eq!(terminal.exit_code(), 0);
    assert_eq!(
        unsafe { WaitForSingleObject(helper.as_raw_handle(), 0) },
        WAIT_OBJECT_0,
        "Rust helper outlived the desktop job",
    );
    assert!(!bin.exists(), "Rust proxy directory survived clean exit");
    let mut fresh = fixture.open(&fixture.workspace);
    fresh.until("exit to close.");
    fresh.send("Write-Output ('FRESH' + ':' + (-not $env:RUSTUP_HOME) + ':' + (-not (Get-Command cargo -ErrorAction SilentlyContinue)))\r");
    fresh.until("FRESH:True:True");
    fresh.send("exit\r");
    assert_eq!(fresh.exit_code(), 0);
}

#[test]
fn terminal_matching_handles_split_vt_sequences() {
    assert_eq!(terminal_text(b"ab\x1b[?25hcd"), b"abcd");
    assert_eq!(terminal_text(b"ab\x1b[?25"), b"ab\x1b[?25");
    assert_eq!(terminal_text(b"\x1b]0;title\x07ready"), b"ready");
    assert_eq!(terminal_text(b"\x1b]0;title\x1b\\ready"), b"ready");
}

#[test]
fn rust_discovery_has_no_startup_call_site() {
    let host = include_str!("../src/native_host/mod.rs");
    assert!(!host.contains("user_profile"));
    assert!(!host.contains("rustup.exe"));
    let bootstrap = include_str!("../src/native_host/bootstrap.ps1");
    let (startup, _) = bootstrap.split_once("function global:aide-dev {").unwrap();
    assert!(!startup.contains("SHGetKnownFolderPath"));
    assert!(!startup.contains(".cargo"));
    assert!(!startup.contains(".rustup"));
    assert!(!bootstrap.to_ascii_lowercase().contains("add-type"));
    assert!(!bootstrap.contains("TypeDefinition"));
}

#[test]
fn side_tools_is_explicit_and_validated_before_any_console_launch() {
    let fixture = Fixture::new(true);
    let mut terminal = fixture.open(&fixture.workspace);
    terminal.until("exit to close.");
    terminal.send("aide-tools --help\r");
    terminal.until("aide-tools [--side]");
    terminal.send("aide-tools --side --side\r");
    terminal.until("NATIVE_TOOLS_ARGUMENTS");
    terminal.send("aide-tools --side --data\r");
    terminal.until("NATIVE_TOOLS_ARGUMENTS");
    // An embedded NUL reaches the Rust process boundary but fails before CreateProcessW.
    terminal.send("aide-tools --side --data ('unsafe' + [char]0 + 'path')\r");
    terminal.until("NATIVE_TOOLS_FAILED");
    terminal.send("Write-Output ('NATIVE' + '-READY'); exit\r");
    terminal.until("NATIVE-READY");
    assert_eq!(terminal.exit_code(), 0);
}

#[test]
fn side_launcher_uses_independent_console_input_and_literal_arguments() {
    const PROBE: &str = "AIDE_TEST_HIDDEN_SIDE_CONSOLE";
    if env::var_os(PROBE).is_none() {
        // AttachConsole changes process-wide state. Run the probe in its own hidden test process.
        let output = Command::new(env::current_exe().unwrap())
            .args([
                "--exact",
                "side_launcher_uses_independent_console_input_and_literal_arguments",
            ])
            .env(PROBE, "1")
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        return;
    }

    let fixture = Fixture::new(true);
    let job = unsafe { CreateJobObjectW(null(), null()) };
    assert!(!job.is_null());
    // The probe owns a non-breakaway job and checks membership for the actual Tools process.
    let job = unsafe { OwnedHandle::from_raw_handle(job) };
    assert_ne!(
        unsafe { AssignProcessToJobObject(job.as_raw_handle(), GetCurrentProcess()) },
        0
    );
    let cli =
        paths::PinnedPath::executable(&fixture.desktop.with_file_name("aide-cli.exe")).unwrap();
    let mut native = fixture.open(&fixture.workspace);
    native.until("exit to close.");
    let data = "side data; ampersand & space";
    let args = ["aide-cli.exe", "--workbench", "--data", data];
    let startup = STARTUPINFOW {
        dwFlags: STARTF_USESHOWWINDOW,
        wShowWindow: SW_HIDE as u16,
        ..Default::default()
    };
    let (pid, child) =
        process::start_side_console(cli.path(), &fixture.workspace, &args, startup).unwrap();

    struct Cleanup(OwnedHandle);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            unsafe {
                TerminateProcess(self.0.as_raw_handle(), 1);
                FreeConsole();
            }
        }
    }

    let child = Cleanup(child);
    let mut member = 0;
    assert_ne!(
        unsafe { IsProcessInJob(child.0.as_raw_handle(), job.as_raw_handle(), &mut member) },
        0,
    );
    assert_ne!(member, 0, "Tools escaped the probe's job");
    // CREATE_NO_WINDOW may still initialize console state for the probe process.
    assert_ne!(unsafe { FreeConsole() }, 0);
    let deadline = Instant::now() + DEADLINE;
    loop {
        assert_eq!(
            unsafe { WaitForSingleObject(child.0.as_raw_handle(), 0) },
            WAIT_TIMEOUT
        );
        if unsafe { AttachConsole(pid) } != 0 {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "could not attach to the private Tools console: {}",
            std::io::Error::last_os_error(),
        );
        thread::sleep(Duration::from_millis(10));
    }
    let window = unsafe { GetConsoleWindow() };
    assert!(window.is_null() || unsafe { IsWindowVisible(window) } == 0);

    let mut console_processes = [0; 4];
    let count = unsafe { GetConsoleProcessList(console_processes.as_mut_ptr(), 4) };
    assert_eq!(count, 2, "the private console has unexpected input readers");
    assert!(console_processes[..2].contains(&pid));
    assert!(console_processes[..2].contains(&std::process::id()));
    native.send("Write-Output ('NATIVE' + ':' + (6*7))\r");
    native.until("NATIVE:42");
    assert_eq!(
        unsafe { WaitForSingleObject(child.0.as_raw_handle(), 0) },
        WAIT_TIMEOUT
    );

    let console_input = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open("CONIN$")
        .unwrap();
    let input = console_input.as_raw_handle();
    let mut mode = 0;
    assert_ne!(unsafe { GetConsoleMode(input, &mut mode) }, 0);
    let keys: Vec<_> = "note hidden-side-console\rquit\r"
        .encode_utf16()
        .map(|unit| INPUT_RECORD {
            EventType: KEY_EVENT as u16,
            Event: windows_sys::Win32::System::Console::INPUT_RECORD_0 {
                KeyEvent: KEY_EVENT_RECORD {
                    bKeyDown: 1,
                    wRepeatCount: 1,
                    wVirtualKeyCode: if unit == 13 { 13 } else { 0 },
                    uChar: KEY_EVENT_RECORD_0 { UnicodeChar: unit },
                    ..Default::default()
                },
            },
        })
        .collect();
    let mut written = 0;
    assert_ne!(
        unsafe { WriteConsoleInputW(input, keys.as_ptr(), keys.len() as u32, &mut written) },
        0,
    );
    assert_eq!(written as usize, keys.len());
    assert_eq!(
        unsafe { WaitForSingleObject(child.0.as_raw_handle(), DEADLINE.as_millis() as u32) },
        WAIT_OBJECT_0,
        "Tools did not receive quit on its private input",
    );
    let mut exit = 1;
    assert_ne!(
        unsafe { GetExitCodeProcess(child.0.as_raw_handle(), &mut exit) },
        0
    );
    assert_eq!(exit, 0);
    let data_dir = fixture.workspace.join(data);
    assert!(data_dir.is_dir(), "data argument changed at launch");
    let note = fs::read_dir(data_dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.extension().is_some_and(|extension| extension == "rec"))
        .expect("Tools did not persist the note sent to the side console");
    assert!(
        fs::read(note)
            .unwrap()
            .windows(b"hidden-side-console".len())
            .any(|text| text == b"hidden-side-console")
    );
    native.send("exit\r");
    assert_eq!(native.exit_code(), 0);
}

#[test]
fn rust_opt_in_refuses_existing_local_proxy_shadow() {
    let fixture = Fixture::new(true);
    let mut terminal = fixture.open(&fixture.workspace);
    terminal.until("exit to close.");
    terminal.send("New-Item -ItemType Directory (Join-Path $env:USERPROFILE 'rust-bin') > $null; Set-Content (Join-Path $env:USERPROFILE 'rust-bin/cargo.exe') 'fake'; aide-dev\r");
    terminal.until("NATIVE_DEV_UNAVAILABLE");
    terminal.send("Write-Output ('REFUSED' + ':' + (-not $env:RUSTUP_HOME) + ':' + (-not (Get-Command cargo -ErrorAction SilentlyContinue)))\r");
    terminal.until("REFUSED:True:True");
    terminal.send("exit\r");
    assert_eq!(terminal.exit_code(), 0);
}

#[path = "support/fixture.rs"]
mod fixture;
