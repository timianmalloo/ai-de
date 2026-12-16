//! A printable terminal card and its owned process have distinct lifetimes.
use std::{
    io::{self, Write},
    path::Path,
    process::ExitStatus,
};

#[cfg(windows)]
#[path = "../../native_host/environment.rs"]
mod environment;
#[cfg(windows)]
// Desktop also uses the proxy reader and profile lookup. The CLI never installs a proxy.
#[expect(dead_code, reason = "desktop-only proxy helpers in shared path module")]
#[path = "../../native_host/paths.rs"]
mod paths;

#[cfg(windows)]
mod windows {
    use super::*;
    use paths::{PinnedPath, Scratch, wide};
    use std::{
        ffi::OsString,
        os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
        process::Command,
        ptr::null,
    };
    use windows_sys::Win32::System::Threading::{
        CREATE_NEW_CONSOLE, CREATE_UNICODE_ENVIRONMENT, CreateProcessW, PROCESS_INFORMATION,
        STARTUPINFOW, TerminateProcess, WaitForSingleObject,
    };

    struct Pins {
        shell: PinnedPath,
        directory: PinnedPath,
        _scratch: Scratch,
        vars: Vec<(&'static str, OsString)>,
    }

    impl Pins {
        fn new(dir: &Path) -> io::Result<Self> {
            let directory = PinnedPath::directory(dir)?;
            aide_desktop::scan_scope::require_public_directory(directory.path())?;
            let shell =
                PinnedPath::executable(&paths::program_files()?.join("PowerShell/7/pwsh.exe"))?;
            let scratch = Scratch::new()?;
            let vars = environment::shell_environment(
                &directory,
                &shell,
                &paths::windows_directory()?,
                None,
                scratch.path(),
            )?;
            Ok(Self {
                shell,
                directory,
                _scratch: scratch,
                vars,
            })
        }
    }

    pub fn inline(dir: &Path) -> io::Result<ExitStatus> {
        let pins = Pins::new(dir)?;
        Command::new(pins.shell.path())
            .arg("-NoProfile")
            .env_clear()
            .envs(pins.vars.iter().map(|(k, v)| (*k, v)))
            .current_dir(pins.directory.path())
            .status()
    }

    struct Console {
        process: OwnedHandle,
        pid: u32,
        pins: Pins,
        hidden: bool,
    }
    impl Console {
        fn open(dir: &Path) -> io::Result<Self> {
            let pins = Pins::new(dir)?;
            let app = wide(pins.shell.path().as_os_str());
            let cwd = wide(pins.directory.path().as_os_str());
            let mut cmd = wide(std::ffi::OsStr::new("pwsh.exe -NoLogo -NoProfile"));
            let block = environment::environment_block(&pins.vars);
            let startup = STARTUPINFOW {
                cb: std::mem::size_of::<STARTUPINFOW>() as u32,
                ..Default::default()
            };
            let mut info = PROCESS_INFORMATION::default();
            // SAFETY: buffers stay live, NUL terminated. No inherited handles.
            if unsafe {
                CreateProcessW(
                    app.as_ptr(),
                    cmd.as_mut_ptr(),
                    null(),
                    null(),
                    0,
                    CREATE_NEW_CONSOLE | CREATE_UNICODE_ENVIRONMENT,
                    block.as_ptr().cast(),
                    cwd.as_ptr(),
                    &startup,
                    &mut info,
                )
            } == 0
            {
                return Err(io::Error::last_os_error());
            }
            // SAFETY: successful creation transfers both owned kernel handles.
            let process = unsafe {
                drop(OwnedHandle::from_raw_handle(info.hThread));
                OwnedHandle::from_raw_handle(info.hProcess)
            };
            Ok(Self {
                pid: info.dwProcessId,
                process,
                pins,
                hidden: false,
            })
        }
        fn running(&self) -> io::Result<bool> {
            // SAFETY: the process handle remains live through the wait.
            match unsafe { WaitForSingleObject(self.process.as_raw_handle(), 0) } {
                0 => Ok(false),
                258 => Ok(true),
                _ => Err(io::Error::last_os_error()),
            }
        }
        fn close(&self) -> io::Result<()> {
            if self.running()? {
                let handle = self.process.as_raw_handle();
                // SAFETY: only the exact child we created, never a PID lookup.
                if unsafe { TerminateProcess(handle, 1) } == 0 && self.running()? {
                    return Err(io::Error::last_os_error());
                }
                if unsafe { WaitForSingleObject(handle, 3000) } != 0 {
                    return Err(io::Error::other("Terminal exit not observed"));
                }
            }
            Ok(())
        }
    }
    impl Drop for Console {
        fn drop(&mut self) {
            let _ = self.close();
        }
    }

    #[derive(Default)]
    pub struct Terminal(Option<Console>);
    impl Terminal {
        pub fn handle(
            &mut self,
            workspace: &Path,
            args: &str,
            out: &mut dyn Write,
        ) -> io::Result<()> {
            let (verb, path) = crate::split_once_word(args.trim());
            if self
                .0
                .as_ref()
                .is_some_and(|s| matches!(s.running(), Ok(false)))
            {
                self.0 = None;
                writeln!(out, "Terminal exited.")?;
            }
            let path_error = || {
                io::Error::other(
                    "TERMINAL_PATH: choose an existing public directory inside this workspace.",
                )
            };
            if verb == "open" {
                if self.0.is_some() {
                    return Err(io::Error::other(
                        "A terminal is already open. Use terminal status.",
                    ));
                }
                let relative = crate::safe_relative(path, true).map_err(|_| path_error())?;
                let dir = workspace.join(relative);
                if !dir.is_dir()
                    || aide_core::privacy::contains_sensitive(dir.to_string_lossy().as_bytes())
                    || aide_desktop::scan_scope::require_public_directory(&dir).is_err()
                {
                    return Err(path_error());
                }
                self.0 = Some(Console::open(&dir)?);
                writeln!(
                    out,
                    "Independent Windows console. Quit ends this shell. Hide only hides the status card."
                )?;
            } else if !matches!(
                args.trim(),
                "hide" | "show" | "status" | "close" | "close confirm"
            ) {
                return writeln!(
                    out,
                    "terminal open [PATH] | status | hide | show | close | close confirm"
                );
            }
            let Some(c) = &mut self.0 else {
                return writeln!(out, "No terminal open. Use terminal open [PATH].");
            };
            match args.trim() {
                "hide" => c.hidden = true,
                "show" => c.hidden = false,
                "close" => {
                    return writeln!(
                        out,
                        "terminal close confirm ends PowerShell PID {} and can lose unsaved shell input. No attempt is stopped.",
                        c.pid
                    );
                }
                "close confirm" => {
                    c.close()?;
                    self.0 = None;
                    return writeln!(out, "Terminal closed. External effects are unchanged.");
                }
                _ => {}
            }
            writeln!(
                out,
                "Terminal PID {} {} card={} launch directory={}",
                c.pid,
                if c.running()? { "running" } else { "exited" },
                if c.hidden { "hidden" } else { "visible" },
                if aide_desktop::scan_scope::require_public_directory(c.pins.directory.path())
                    .is_ok()
                {
                    c.pins.directory.path().display().to_string()
                } else {
                    "[withheld]".to_string()
                }
            )
        }
    }
}
#[cfg(windows)]
pub use windows::{Terminal, inline};

#[cfg(not(windows))]
pub fn inline(dir: &Path) -> io::Result<ExitStatus> {
    std::process::Command::new("pwsh")
        .arg("-NoProfile")
        .current_dir(dir)
        .status()
}
#[cfg(not(windows))]
#[derive(Default)]
pub struct Terminal;
#[cfg(not(windows))]
impl Terminal {
    pub fn handle(&mut self, _: &Path, _: &str, out: &mut dyn Write) -> io::Result<()> {
        writeln!(
            out,
            "Independent terminal requires Windows. Use shell for inline PowerShell."
        )
    }
}
