use super::paths::PinnedPath;
use std::{env, ffi::OsString, io, os::windows::ffi::OsStrExt, path::Path};
pub(super) fn shell_environment(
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

pub(super) fn environment_block(environment: &[(&str, OsString)]) -> Vec<u16> {
    let mut entries: Vec<_> = environment.iter().collect();
    entries.sort_unstable_by_key(|(name, _)| name.to_ascii_uppercase());
    let mut block = Vec::new();
    for (name, value) in entries {
        block.extend(name.encode_utf16());
        block.push(u16::from(b'='));
        block.extend(value.encode_wide());
        block.push(0);
    }
    if block.is_empty() {
        block.push(0);
    }
    block.push(0);
    block
}
