//! Shell-first Windows console host. The job owns process lifetime. PowerShell owns input.
mod paths;
mod process;

use std::env;
use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::time::Instant;

use paths::{PinnedPath, Scratch, program_files, windows_directory};

const BOOTSTRAP: &str = include_str!("bootstrap.ps1");

pub fn run() -> Result<u8, String> {
    let console = process::Console::open().map_err(|error| {
        format!("NATIVE_CONSOLE_REQUIRED: Open aide-desktop from an interactive Windows terminal ({error}).")
    })?;

    let workspace = env::current_dir()
        .and_then(|path| PinnedPath::directory(&path))
        .map_err(|error| {
            format!("NATIVE_WORKSPACE_REFUSED: Open a directory on a local fixed disk without reparse points ({error}).")
        })?;
    let pwsh = program_files()
        .and_then(|path| PinnedPath::executable(&path.join("PowerShell/7/pwsh.exe")))
        .map_err(|error| {
            format!("NATIVE_POWERSHELL_UNAVAILABLE: PowerShell 7 is required in Program Files/PowerShell/7 ({error}).")
        })?;
    let windows =
        windows_directory().map_err(|error| format!("NATIVE_WINDOWS_DIRECTORY_FAILED: {error}"))?;
    let cli = sibling_tools();
    let scratch = Scratch::new().map_err(|error| {
        format!(
            "NATIVE_SESSION_DATA_FAILED: Cannot create a temporary session directory ({error})."
        )
    })?;
    let environment = shell_environment(&workspace, &pwsh, &windows, cli.as_ref(), scratch.path())
        .map_err(|error| format!("NATIVE_ENVIRONMENT_FAILED: {error}"))?;
    // Keep every validated executable pinned for the lifetime of the interactive shell.
    let mut environment = environment;
    let mut developer_tools = Vec::new();
    if let Ok(root) = program_files() {
        for relative in ["Git/cmd/git.exe", "dotnet/dotnet.exe", "nodejs/node.exe"] {
            if let Ok(tool) = PinnedPath::executable(&root.join(relative)) {
                developer_tools.push(tool);
            }
        }
    }
    let directories: Vec<_> = developer_tools
        .iter()
        .filter_map(|tool| tool.path().parent())
        .collect();
    environment.push((
        "AIDE_HOST_INTERACTIVE_PATH",
        env::join_paths(directories).map_err(|error| error.to_string())?,
    ));
    let mut rust_proxy = None;
    let mut rust_home = None;
    if let Ok(profile) = paths::user_profile() {
        rust_proxy = PinnedPath::executable(&profile.join(".cargo/bin/rustup.exe")).ok();
        rust_home = PinnedPath::directory(&profile.join(".rustup")).ok();
    }
    if let (Some(proxy), Some(home)) = (&rust_proxy, &rust_home) {
        // Rustup dispatches by executable name. Copy only the pinned executable, never
        // user configuration or credentials; user cargo/rustc symlinks are not followed.
        let bin = scratch.path().join("rust-bin");
        let copied = std::fs::create_dir(&bin).and_then(|()| {
            for name in ["cargo.exe", "rustc.exe", "rustup.exe"] {
                std::fs::copy(proxy.path(), bin.join(name))?;
            }
            Ok(())
        });
        if copied.is_ok() {
            environment.push(("AIDE_HOST_DEV_BIN", bin.into()));
            environment.push(("AIDE_HOST_RUSTUP_HOME", home.path().into()));
        }
    }
    let started = Instant::now();
    let status = console
        .run(pwsh.path(), workspace.path(), BOOTSTRAP, &environment)
        .map_err(|error| format!("NATIVE_POWERSHELL_FAILED: Could not launch or wait for the owned PowerShell process ({error})."))?;
    if status != 0 {
        eprintln!(
            "aide-desktop: NATIVE_POWERSHELL_EXIT: PowerShell exited with code {status} after {} ms. Run aide-desktop to reopen it.",
            started.elapsed().as_millis()
        );
    }
    Ok(u8::try_from(status).unwrap_or(70))
}

fn sibling_tools() -> Option<PinnedPath> {
    let result = env::current_exe().and_then(|desktop| {
        let desktop = PinnedPath::executable(&desktop)?;
        PinnedPath::executable(&desktop.path().with_file_name("aide-cli.exe"))
    });
    match result {
        Ok(cli) => Some(cli),
        Err(error) => {
            eprintln!(
                "aide-desktop: NATIVE_TOOLS_UNAVAILABLE: Place the trusted aide-cli.exe next to aide-desktop.exe and reopen ({error})."
            );
            None
        }
    }
}

fn shell_environment(
    workspace: &PinnedPath,
    pwsh: &PinnedPath,
    windows: &Path,
    cli: Option<&PinnedPath>,
    scratch: &Path,
) -> io::Result<Vec<(&'static str, OsString)>> {
    let shell_home = pwsh
        .path()
        .parent()
        .expect("PowerShell executable has a parent");
    let system = windows.join("System32");
    let path = env::join_paths([shell_home, &system, windows]).map_err(io::Error::other)?;
    let mut environment = vec![
        ("AIDE_HOST_WORKSPACE", workspace.path().into()),
        ("AIDE_HOST_SESSION", scratch.into()),
        ("APPDATA", scratch.into()),
        ("COMSPEC", system.join("cmd.exe").into()),
        ("LOCALAPPDATA", scratch.into()),
        ("PATH", path),
        ("PATHEXT", ".COM;.EXE;.BAT;.CMD".into()),
        ("POWERSHELL_TELEMETRY_OPTOUT", "1".into()),
        ("POWERSHELL_UPDATECHECK", "Off".into()),
        ("PSModulePath", shell_home.join("Modules").into()),
        ("SystemRoot", windows.into()),
        ("TEMP", scratch.into()),
        ("TMP", scratch.into()),
        ("USERPROFILE", scratch.into()),
        ("WINDIR", windows.into()),
    ];
    if let Some(cli) = cli {
        environment.push(("AIDE_HOST_TOOLS", cli.path().into()));
    }
    Ok(environment)
}
