//! Exercise the shipped console binaries on a fresh Windows pseudoconsole.
#![cfg(windows)]

use std::env;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::mem::{size_of, size_of_val};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr::{null, null_mut};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use windows_sys::Win32::Foundation::{HANDLE, INVALID_HANDLE_VALUE, WAIT_OBJECT_0};
use windows_sys::Win32::System::Console::{COORD, ClosePseudoConsole, CreatePseudoConsole, HPCON};
use windows_sys::Win32::System::Threading::{
    CREATE_UNICODE_ENVIRONMENT, CreateProcessW, DeleteProcThreadAttributeList,
    EXTENDED_STARTUPINFO_PRESENT, GetExitCodeProcess, InitializeProcThreadAttributeList,
    OpenProcess, PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE, PROCESS_INFORMATION, PROCESS_SYNCHRONIZE,
    STARTF_USESTDHANDLES, STARTUPINFOEXW, TerminateProcess, UpdateProcThreadAttribute,
    WaitForSingleObject,
};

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
        let time = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let root = env::temp_dir().join(format!(
            "aide-native-{}-{}",
            std::process::id(),
            time.as_nanos()
        ));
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
    terminal.send("Write-Output ('DEFERRED' + ':' + (-not (Test-Path (Join-Path $env:USERPROFILE 'rust-bin'))) + ':' + (-not $env:RUSTUP_HOME))\r");
    terminal.until("DEFERRED:True:True");
    terminal.send("Write-Output ('DEFAULT' + ':' + [bool](Get-Command git -ErrorAction SilentlyContinue) + ':' + [bool](Get-Command dotnet -ErrorAction SilentlyContinue) + ':' + [bool](Get-Command node -ErrorAction SilentlyContinue))\r");
    terminal.until("DEFAULT:True:True:True");
    terminal.send(
        "git init --quiet; git status --porcelain; Write-Output ('GIT' + ':' + $LASTEXITCODE)\r",
    );
    terminal.until("GIT:0");
    terminal.send("dotnet --version; Write-Output ('DOTNET' + ':' + $LASTEXITCODE)\r");
    terminal.until("DOTNET:0");
    terminal.send("aide-dev unexpected\r");
    terminal.until("NATIVE_DEV_ARGUMENTS");
    terminal.send("aide-dev\r");
    terminal.until("NATIVE_DEV_READY");
    terminal.send("Write-Output ('ISOLATED' + ':' + (-not $env:AIDE_TEST_CREDENTIAL) + ':' + ($env:CARGO_HOME -like ($env:USERPROFILE + '*')) + ':' + (-not ($script:AideHostEnvironment.PATH -match 'cargo|Git|dotnet|nodejs')))\r");
    terminal.until("ISOLATED:True:True:True");
    terminal.send("Write-Output ('HISTORY' + ':' + (Get-PSReadLineOption).HistorySaveStyle + ':' + (-not $script:AideHostEnvironment.ContainsKey('RUSTUP_HOME')) + ':' + ((Get-Command git).Source -eq (Join-Path ([Environment]::GetFolderPath('ProgramFiles')) 'Git/cmd/git.exe')))\r");
    terminal.until("HISTORY:SaveNothing:True:True");
    fs::create_dir(fixture.workspace.join("src")).unwrap();
    // Copy only known repository Cargo inputs, never a user's Cargo home/config.
    let core = Path::new(env!("CARGO_MANIFEST_DIR")).join("../aide-core");
    fs::copy(
        core.join("Cargo.toml"),
        fixture.workspace.join("Cargo.toml"),
    )
    .unwrap();
    fs::copy(
        core.join("src/lib.rs"),
        fixture.workspace.join("src/lib.rs"),
    )
    .unwrap();
    terminal.send("cargo metadata --offline --no-deps --format-version 1 > $null; Write-Output ('CARGO' + ':' + $LASTEXITCODE)\r");
    terminal.until("CARGO:0");
    terminal.send("aide\r");
    terminal.until("aide>");
    terminal.send("quit\r");
    terminal.until("PS ");
    terminal.send("cargo metadata --offline --no-deps --format-version 1 > $null; Write-Output ('RETURN' + ':' + $LASTEXITCODE)\r");
    terminal.until("RETURN:0");
    terminal.send("aide-dev; Write-Output ('REPEAT' + ':' + (@($env:PATH.Split(';') | Where-Object { $_ -eq [Aide.SessionRust]::Bin }).Count))\r");
    terminal.until("REPEAT:1");
    terminal.send("Write-Output ('SLEEP' + '-READY'); Start-Sleep -Seconds 60\r");
    terminal.until("SLEEP-READY");
    terminal.send("\x03");
    terminal.until("PS ");
    terminal.send("Write-Output ('INTERRUPTED' + ':' + (Test-Path ([Aide.SessionRust]::Bin + '/cargo.exe')))\r");
    terminal.until("INTERRUPTED:True");
    terminal.send("exit\r");
    assert_eq!(terminal.exit_code(), 0);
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
