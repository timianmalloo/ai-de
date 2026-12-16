use std::env;
use std::io::{self, BufRead, Read, Seek, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::time::Instant;

use serde::Deserialize;
use serde_json::{Value, json};
use windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ;

use super::paths::{PinnedPath, Scratch, user_profile};
use super::process;

pub(super) fn requested() -> bool {
    env::var_os("AIDE_HOST_HELPER").is_some_and(|value| value == "1")
        && process::in_job_with_piped_io()
}

#[derive(Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    Rust {},
    Side {
        data: String,
        entries: Option<String>,
        evidence: Option<String>,
    },
}

pub(super) fn run() -> u8 {
    let started = Instant::now();
    let mut stdin = io::stdin().lock();
    let result = receive(&mut stdin).and_then(|request| match request {
        Request::Rust {} => prepare_rust().map(|lease| {
            let response = json!({
                "bin": lease.bin.path(),
                "home": lease.home.path(),
                "pid": std::process::id(),
            });
            (response, Some(lease))
        }),
        Request::Side {
            data,
            entries,
            evidence,
        } => open_side(&data, entries.as_deref(), evidence.as_deref())
            .map(|pid| (json!({"pid": pid}), None)),
    });
    match result {
        Ok((mut response, lease)) => {
            response["ok"] = json!(true);
            response["elapsedMs"] = json!(started.elapsed().as_millis());
            if reply(response).is_err() {
                return 70;
            }
            if let Some(_lease) = lease {
                // Stdout stays silent. EOF or a broken pipe releases the pins and scratch.
                let _ = io::copy(&mut stdin, &mut io::sink());
            }
            0
        }
        Err(error) => {
            // Report an error kind without exposing profile paths.
            let _ = reply(json!({
                "ok": false,
                "error": error.kind().to_string(),
                "elapsedMs": started.elapsed().as_millis(),
            }));
            70
        }
    }
}

fn receive(stdin: &mut impl BufRead) -> io::Result<Request> {
    // Read one capped record without consuming the following EOF that owns the Rust lease.
    let mut request = Vec::new();
    stdin.take(256 * 1024).read_until(b'\n', &mut request)?;
    if request.last() != Some(&b'\n') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "missing helper request",
        ));
    }
    serde_json::from_slice(&request)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

fn reply(value: Value) -> io::Result<()> {
    let mut stdout = io::stdout().lock();
    serde_json::to_writer(&mut stdout, &value)?;
    writeln!(stdout)?;
    stdout.flush()
}

struct RustLease {
    // Rust drops fields in declaration order, so release file pins before removing scratch.
    _copies: Vec<PinnedPath>,
    _proxy: PinnedPath,
    home: PinnedPath,
    bin: PinnedPath,
    _scratch: Scratch,
}

fn prepare_rust() -> io::Result<RustLease> {
    let scratch = Scratch::new()?;
    // Preserve refusal of a pre-created proxy location from the original bootstrap.
    let old_bin = env::temp_dir().join("rust-bin");
    match old_bin.symlink_metadata() {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
        Ok(_) => return Err(io::ErrorKind::AlreadyExists.into()),
    }
    let profile = user_profile()?;
    let proxy = PinnedPath::executable(&profile.join(".cargo/bin/rustup.exe"))?;
    let home = PinnedPath::directory(&profile.join(".rustup"))?;
    let bin = scratch.path().join("rust-bin");
    if bin.as_os_str().to_string_lossy().contains(';') {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    std::fs::create_dir(&bin)?;
    let bin = PinnedPath::directory(&bin)?;

    let mut source = proxy.file().try_clone()?;
    let mut copies = Vec::new();
    for name in ["cargo.exe", "rustc.exe", "rustup.exe"] {
        let destination = bin.path().join(name);
        let mut output = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .share_mode(FILE_SHARE_READ)
            .open(&destination)?;
        source.rewind()?;
        io::copy(&mut source, &mut output)?;
        drop(output);
        copies.push(PinnedPath::executable(&destination)?);
    }
    Ok(RustLease {
        _copies: copies,
        _proxy: proxy,
        home,
        bin,
        _scratch: scratch,
    })
}

fn open_side(data: &str, entries: Option<&str>, evidence: Option<&str>) -> io::Result<u32> {
    let desktop = PinnedPath::executable(&env::current_exe()?)?;
    let cli = PinnedPath::executable(&desktop.path().with_file_name("aide-cli.exe"))?;
    let workspace = PinnedPath::directory(&env::current_dir()?)?;
    let mut args = vec!["aide-cli.exe", "--workbench", "--data", data];
    for (flag, value) in [("--entries", entries), ("--evidence", evidence)] {
        if let Some(value) = value {
            args.extend([flag, value]);
        }
    }
    let (pid, _child) =
        process::start_side_console(cli.path(), workspace.path(), &args, Default::default())?;
    Ok(pid)
}
