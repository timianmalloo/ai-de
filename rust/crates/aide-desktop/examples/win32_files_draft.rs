//! Opt-in, offline Win32 illustration of the Files/Draft shell model.
//! The list is synthetic: this example never enumerates or opens real files.
#![cfg(windows)]
#![windows_subsystem = "windows"]

mod files_draft_geometry;
mod first_key_echo;

use aide_desktop::{ShellState, Surface};
use first_key_echo::{FirstKey, Outcome, SmokeMode, SpawnPlan, Transcript};
use std::env;
use std::ffi::c_void;
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::ptr::{null, null_mut};
use std::thread;
use std::time::{Duration, Instant};

type Handle = *mut c_void;
const FILES_ID: usize = 101;
const DRAFT_ID: usize = 102;
const FIRST_KEY_INPUT_ID: usize = 201;
const FIRST_KEY_STATUS_ID: usize = 202;
const DRAFT_EDIT_ID: usize = 203;
const GWLP_USERDATA: i32 = -21;
const WM_COMMAND: u32 = 0x0111;
const WM_CHAR: u32 = 0x0102;
const WM_SIZE: u32 = 0x0005;
const WM_DESTROY: u32 = 0x0002;
const WM_NCDESTROY: u32 = 0x0082;
const WS_CAPTION: u32 = 0x00c0_0000;
const WS_SYSMENU: u32 = 0x0008_0000;
const WS_MINIMIZEBOX: u32 = 0x0002_0000;
const WS_THICKFRAME: u32 = 0x0004_0000;
const WS_CHILD: u32 = 0x4000_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_TABSTOP: u32 = 0x0001_0000;
const WS_BORDER: u32 = 0x0080_0000;
const WS_VSCROLL: u32 = 0x0020_0000;
const ES_MULTILINE: u32 = 0x0004;
const ES_WANTRETURN: u32 = 0x1000;
const ES_AUTOVSCROLL: u32 = 0x0040;
const EM_SETLIMITTEXT: u32 = 0x00c5;
const LB_ADDSTRING: u32 = 0x0180;
const SW_HIDE: i32 = 0;
const SW_SHOW: i32 = 5;
const MAX_DRAFT_UTF16: usize = 65_535;
const CHILD_BOUND: Duration = Duration::from_secs(2);

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

// These layouts and signatures follow Windows SDK 10.0.26100.0
// (winuser.h, libloaderapi.h, errhandlingapi.h), x86_64-pc-windows-msvc.
#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
struct Msg {
    hwnd: Handle,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    pt: Point,
    // Reserved tail: documented MSG.lPrivate; the Windows SDK gates this
    // field under _MAC, leaving the same four bytes as x64 tail padding.
    l_private: u32,
}

#[cfg(target_arch = "x86_64")]
const _: () = {
    assert!(std::mem::size_of::<Msg>() == 48);
    assert!(std::mem::align_of::<Msg>() == 8);
    assert!(std::mem::offset_of!(Msg, hwnd) == 0);
    assert!(std::mem::offset_of!(Msg, message) == 8);
    assert!(std::mem::offset_of!(Msg, wparam) == 16);
    assert!(std::mem::offset_of!(Msg, lparam) == 24);
    assert!(std::mem::offset_of!(Msg, time) == 32);
    assert!(std::mem::offset_of!(Msg, pt) == 36);
    assert!(std::mem::offset_of!(Msg, l_private) == 44);
};

#[repr(C)]
struct WindowClass {
    size: u32,
    style: u32,
    procedure: Option<unsafe extern "system" fn(Handle, u32, usize, isize) -> isize>,
    class_extra: i32,
    window_extra: i32,
    instance: Handle,
    icon: Handle,
    cursor: Handle,
    background: Handle,
    menu_name: *const u16,
    class_name: *const u16,
    small_icon: Handle,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> Handle;
    fn GetLastError() -> u32;
    fn SetLastError(code: u32);
}

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassExW(class: *const WindowClass) -> u16;
    fn CreateWindowExW(
        ex_style: u32,
        class: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Handle,
        menu: Handle,
        instance: Handle,
        param: *mut c_void,
    ) -> Handle;
    fn DefWindowProcW(hwnd: Handle, message: u32, wparam: usize, lparam: isize) -> isize;
    fn GetMessageW(message: *mut Msg, hwnd: Handle, min: u32, max: u32) -> i32;
    fn IsDialogMessageW(hwnd: Handle, message: *mut Msg) -> i32;
    fn TranslateMessage(message: *const Msg) -> i32;
    fn DispatchMessageW(message: *const Msg) -> isize;
    fn PostQuitMessage(code: i32);
    fn ShowWindow(hwnd: Handle, command: i32) -> i32;
    fn SetFocus(hwnd: Handle) -> Handle;
    fn SetForegroundWindow(hwnd: Handle) -> i32;
    fn SendMessageW(hwnd: Handle, message: u32, wparam: usize, lparam: isize) -> isize;
    fn GetWindowTextW(hwnd: Handle, buffer: *mut u16, capacity: i32) -> i32;
    fn SetWindowTextW(hwnd: Handle, text: *const u16) -> i32;
    fn SetWindowLongPtrW(hwnd: Handle, offset: i32, value: isize) -> isize;
    fn GetWindowLongPtrW(hwnd: Handle, offset: i32) -> isize;
    fn MoveWindow(hwnd: Handle, x: i32, y: i32, width: i32, height: i32, repaint: i32) -> i32;
    fn DestroyWindow(hwnd: Handle) -> i32;
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

struct App {
    shell: ShellState,
    files_button: Handle,
    draft_button: Handle,
    caption: Handle,
    files: Handle,
    draft: Handle,
    status: Handle,
    smoke: Option<SmokeState>,
}

struct SmokeState {
    mode: SmokeMode,
    receipt_dir: PathBuf,
    input: Handle,
    children: Children,
    first: FirstKey,
    draft_before: String,
}

struct Children {
    selected: Option<Child>,
    selected_launch_failed: bool,
    decoy: Child,
}

struct ChildOutput {
    bytes: Vec<u8>,
    exited: bool,
}

fn observed_echo(output: &ChildOutput) -> Option<u8> {
    (output.exited && output.bytes.len() == 1).then(|| output.bytes[0])
}

enum RunKind {
    Normal,
    Smoke(SmokeMode, PathBuf),
    Child,
}

unsafe extern "system" fn window_proc(
    hwnd: Handle,
    message: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    match message {
        WM_COMMAND if (wparam >> 16) == 0 => {
            let app = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut App;
            if !app.is_null() {
                match wparam & 0xffff {
                    FILES_ID => unsafe { select_files(app) },
                    DRAFT_ID => unsafe { open_draft(app) },
                    _ => {}
                }
            }
            0
        }
        WM_SIZE if wparam != 1 => {
            let app = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut App;
            if !app.is_null() {
                let dimensions = lparam as u32;
                let width = (dimensions & 0xffff) as i32;
                let height = ((dimensions >> 16) & 0xffff) as i32;
                resize_normal(unsafe { &*app }, width, height);
            }
            0
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            0
        }
        WM_NCDESTROY => {
            let app = unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) } as *mut App;
            if !app.is_null() {
                // SAFETY: this exact Box was installed once, and userdata is
                // cleared before dropping it, including under reentrancy.
                drop(unsafe { Box::from_raw(app) });
            }
            unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
        }
        _ => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
}

fn set_status(hwnd: Handle, message: &str) {
    // Only fixed application messages are passed here, never draft contents.
    unsafe { SetWindowTextW(hwnd, wide(message).as_ptr()) };
}

fn read_draft(hwnd: Handle) -> Result<String, &'static str> {
    // Include a terminator *and* one over-limit code unit, so a saturated
    // read cannot be mistaken for an exact-length successful capture.
    const CAPACITY: usize = MAX_DRAFT_UTF16 + 2;
    let mut buffer = vec![0_u16; CAPACITY];
    unsafe { SetLastError(0) };
    let copied = unsafe { GetWindowTextW(hwnd, buffer.as_mut_ptr(), CAPACITY as i32) };
    if copied < 0 || (copied == 0 && unsafe { GetLastError() } != 0) {
        return Err("Draft could not be read; still in Draft.");
    }
    if copied as usize > MAX_DRAFT_UTF16 {
        return Err("Draft exceeds the 65535-unit limit; still in Draft.");
    }
    let text = String::from_utf16(&buffer[..copied as usize])
        .map_err(|_| "Draft contains invalid UTF-16; still in Draft.")?;
    if text.contains('\0') {
        return Err("Draft contains an embedded NUL; still in Draft.");
    }
    Ok(text)
}

unsafe fn select_files(app: *mut App) {
    if unsafe { (*app).shell.surface() } == Surface::Files {
        return;
    }
    let (draft, files, status) = unsafe { ((*app).draft, (*app).files, (*app).status) };
    let text = match read_draft(draft) {
        Ok(text) => text,
        Err(message) => {
            set_status(status, message);
            return;
        }
    };
    if unsafe { (*app).shell.edit_draft(&text) }.is_err() {
        set_status(status, "Draft is not open; still in Draft.");
        return;
    }
    unsafe { (*app).shell.select_files() };
    unsafe { ShowWindow(draft, SW_HIDE) };
    unsafe { ShowWindow(files, SW_SHOW) };
    set_status(status, "Files: synthetic rows; no disk access.");
}

unsafe fn open_draft(app: *mut App) {
    if unsafe { (*app).shell.surface() } == Surface::Draft {
        return;
    }
    let (draft, files, status, text) = unsafe {
        (
            (*app).draft,
            (*app).files,
            (*app).status,
            (*app).shell.draft().unwrap_or("").to_owned(),
        )
    };
    if unsafe { SetWindowTextW(draft, wide(&text).as_ptr()) } == 0
        || read_draft(draft).as_deref() != Ok(text.as_str())
    {
        set_status(status, "Draft restore failed; still in Files.");
        return;
    }
    unsafe { (*app).shell.open_draft() };
    unsafe { ShowWindow(files, SW_HIDE) };
    unsafe { ShowWindow(draft, SW_SHOW) };
    unsafe { SetLastError(0) };
    let previous_focus = unsafe { SetFocus(draft) };
    if previous_focus.is_null() && unsafe { GetLastError() } != 0 {
        set_status(status, "Draft visible; keyboard focus unavailable.");
    } else {
        set_status(status, "Draft: transient in-memory text.");
    }
}

fn child(
    parent: Handle,
    instance: Handle,
    class: &str,
    title: &str,
    style: u32,
    rect: (i32, i32, i32, i32),
    id: usize,
) -> Result<Handle, &'static str> {
    let (x, y, width, height) = rect;
    let class = wide(class);
    let title = wide(title);
    let hwnd = unsafe {
        CreateWindowExW(
            0,
            class.as_ptr(),
            title.as_ptr(),
            style,
            x,
            y,
            width,
            height,
            parent,
            id as Handle,
            instance,
            null_mut(),
        )
    };
    if hwnd.is_null() {
        Err("Could not create an offline shell control.")
    } else {
        Ok(hwnd)
    }
}

fn resize_normal(app: &App, client_width: i32, client_height: i32) {
    if app.smoke.is_some() || client_width <= 0 || client_height <= 0 {
        return;
    }

    let layout = files_draft_geometry::layout(client_width, client_height);
    for (handle, rect) in [
        (app.files_button, layout.files_button),
        (app.draft_button, layout.draft_button),
        (app.caption, layout.caption),
        (app.files, layout.files_content),
        (app.draft, layout.draft_content),
        (app.status, layout.status),
    ] {
        unsafe {
            MoveWindow(handle, rect.x, rect.y, rect.width, rect.height, 1);
        }
    }
}

fn validate_receipt_dir(path: &Path) -> Result<(), &'static str> {
    if !path.is_dir() {
        return Err("Receipt directory must already exist.");
    }
    let mut entries = fs::read_dir(path).map_err(|_| "Receipt directory cannot be read.")?;
    if entries
        .next()
        .transpose()
        .map_err(|_| "Receipt directory cannot be read.")?
        .is_some()
    {
        return Err("Receipt directory must be empty.");
    }
    Ok(())
}

fn atomic_receipt(dir: &Path, name: &str, body: &str) -> Result<(), &'static str> {
    let target = dir.join(name);
    if target.exists() {
        return Err("Receipt would overwrite a finalized file.");
    }
    let temporary = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    let mut file = options
        .open(&temporary)
        .map_err(|_| "Could not create the scratch-local receipt temporary.")?;
    if file.write_all(body.as_bytes()).is_err()
        || file.sync_all().is_err()
        || fs::rename(&temporary, &target).is_err()
    {
        let _ = fs::remove_file(&temporary);
        return Err("Receipt I/O refusal; no receipt was finalized.");
    }
    Ok(())
}

fn spawn_role(role: &str, current_dir: Option<&Path>) -> std::io::Result<Child> {
    let executable = env::current_exe()?;
    let mut command = Command::new(executable);
    command
        .arg("--first-key-child")
        .arg(role)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    if let Some(current_dir) = current_dir {
        command.current_dir(current_dir);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command.spawn()
}

fn is_confirmed_missing_current_dir(error: &std::io::Error) -> bool {
    matches!(
        error.kind(),
        std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
    )
}

fn start_children(mode: SmokeMode, receipt_dir: &Path) -> Result<Children, &'static str> {
    let decoy = spawn_role("decoy", None).map_err(|_| "Owned fixed decoy could not be started.")?;
    let (selected, selected_launch_failed) = match mode.spawn_plan() {
        SpawnPlan::SelectedAndDecoy => match spawn_role("selected", None) {
            Ok(child) => (Some(child), false),
            Err(error) => {
                let mut decoy = decoy;
                let _ = finish_child(&mut decoy, None);
                return Err(if error.kind() == std::io::ErrorKind::NotFound {
                    "Owned fixed selected child is unavailable."
                } else {
                    "Owned fixed selected child could not be started."
                });
            }
        },
        SpawnPlan::ConfirmedFailureAndDecoy => {
            let absent_current_dir = receipt_dir.join("selected-child-current-dir-missing");
            if absent_current_dir
                .try_exists()
                .map_err(|_| "Could not confirm the selected child directory is absent.")?
            {
                let mut decoy = decoy;
                let _ = finish_child(&mut decoy, None);
                return Err("Refusal child directory was unexpectedly present.");
            }
            match spawn_role("selected", Some(&absent_current_dir)) {
                Err(error) if is_confirmed_missing_current_dir(&error) => (None, true),
                Err(_) => {
                    let mut decoy = decoy;
                    let _ = finish_child(&mut decoy, None);
                    return Err("Selected child launch refusal could not be confirmed.");
                }
                Ok(mut child) => {
                    let mut decoy = decoy;
                    let _ = finish_child(&mut child, None);
                    let _ = finish_child(&mut decoy, None);
                    return Err("Selected child unexpectedly started for refusal mode.");
                }
            }
        }
    };
    Ok(Children {
        selected,
        selected_launch_failed,
        decoy,
    })
}

fn finish_child(child: &mut Child, input: Option<u8>) -> ChildOutput {
    let mut written = 0;
    if let Some(mut stdin) = child.stdin.take() {
        if let Some(byte) = input {
            if stdin.write_all(&[byte]).is_ok() {
                written = 1;
            } else {
                let _ = child.kill();
            }
        }
    }
    let deadline = Instant::now() + CHILD_BOUND;
    let exit_ok = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status.success(),
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(5)),
            Ok(None) | Err(_) => {
                let _ = child.kill();
                let cleanup_deadline = Instant::now() + CHILD_BOUND;
                loop {
                    if matches!(child.try_wait(), Ok(Some(_))) {
                        break;
                    }
                    if Instant::now() >= cleanup_deadline {
                        return ChildOutput {
                            bytes: Vec::new(),
                            exited: false,
                        };
                    };
                    thread::sleep(Duration::from_millis(5));
                }
                return ChildOutput {
                    bytes: Vec::new(),
                    exited: false,
                };
            }
        }
    };
    let mut bytes = Vec::new();
    let read_ok = child
        .stdout
        .take()
        .map(|mut stdout| stdout.read_to_end(&mut bytes).is_ok())
        .unwrap_or(false);
    if written != input.map_or(0, |_| 1) || !exit_ok || !read_ok {
        ChildOutput {
            bytes: Vec::new(),
            exited: false,
        }
    } else {
        ChildOutput {
            bytes,
            exited: true,
        }
    }
}

impl SmokeState {
    fn new(
        mode: SmokeMode,
        receipt_dir: PathBuf,
        input: Handle,
        draft: Handle,
    ) -> Result<Self, &'static str> {
        validate_receipt_dir(&receipt_dir)?;
        let draft_before = read_draft(draft)?;
        let children = start_children(mode, &receipt_dir)?;
        Ok(Self {
            mode,
            receipt_dir,
            input,
            children,
            first: FirstKey::default(),
            draft_before,
        })
    }

    fn ready_receipt(&self) -> Result<(), &'static str> {
        let selected_pid = self
            .children
            .selected
            .as_ref()
            .map_or_else(|| "null".to_owned(), |child| child.id().to_string());
        let body = format!(
            "{{\"mode\":\"{}\",\"input_ready\":true,\"readiness_pending\":true,\"window_title\":\"AI-DE First Key Echo (offline smoke)\",\"selected_pid\":{},\"decoy_pid\":{}}}\n",
            self.mode.receipt_name(),
            selected_pid,
            self.children.decoy.id()
        );
        atomic_receipt(&self.receipt_dir, "ready.json", &body)
    }

    fn handle(&mut self, byte: u8, draft: Handle, status: Handle) {
        let Some(first) = self.first.take(byte) else {
            return;
        };
        let selected = self
            .children
            .selected
            .as_mut()
            .map(|child| finish_child(child, Some(first)));
        let decoy = finish_child(&mut self.children.decoy, None);
        let draft_unchanged = read_draft(draft).ok().as_deref() == Some(&self.draft_before);
        let selected_result_ok = selected
            .as_ref()
            .map_or(self.mode == SmokeMode::Refuse, |output| output.exited);
        let selected_bytes = selected
            .as_ref()
            .filter(|output| output.exited)
            .map_or(0, |output| output.bytes.len());
        let echo_byte = selected.as_ref().and_then(observed_echo);
        let decoy_bytes = if decoy.exited { decoy.bytes.len() } else { 0 };
        let cleanup_complete =
            decoy.exited && selected.as_ref().map_or(true, |output| output.exited);
        let transcript = Transcript {
            selected_bytes,
            echo_byte,
            selected_result_ok,
            selected_launch_failed: self.children.selected_launch_failed,
            decoy_bytes,
            draft_unchanged,
            cleanup_complete,
        };
        let Some(outcome) = first_key_echo::terminal(self.mode, first, transcript) else {
            set_status(
                status,
                "First key failed closed; no valid terminal receipt.",
            );
            return;
        };
        match outcome {
            Outcome::Echoed => {
                set_status(status, &format!("First key echoed: {}.", char::from(first)));
            }
            Outcome::Refused => {
                let text = "First key refused: selected child unavailable";
                set_status(status, text);
            }
        }
        let echo_json = echo_byte
            .map(|byte| byte.to_string())
            .unwrap_or_else(|| "null".to_owned());
        let outcome_name = match outcome {
            Outcome::Echoed => "echoed",
            Outcome::Refused => "refused",
        };
        let body = format!(
            "{{\"mode\":\"{}\",\"outcome\":\"{}\",\"first_byte\":{},\"selected_bytes\":{},\"echo_byte\":{},\"selected_launch_failed\":{},\"decoy_bytes\":{},\"draft_unchanged\":{},\"readiness_pending\":true,\"cleanup_complete\":{}}}\n",
            self.mode.receipt_name(),
            outcome_name,
            first,
            transcript.selected_bytes,
            echo_json,
            transcript.selected_launch_failed,
            transcript.decoy_bytes,
            transcript.draft_unchanged,
            transcript.cleanup_complete
        );
        if atomic_receipt(&self.receipt_dir, "result.json", &body).is_err() {
            set_status(status, "First key failed: receipt I/O refusal.");
        }
    }
}

impl Drop for SmokeState {
    fn drop(&mut self) {
        if let Some(child) = self.children.selected.as_mut() {
            let _ = finish_child(child, None);
        }
        let _ = finish_child(&mut self.children.decoy, None);
    }
}

fn setup(
    parent: Handle,
    instance: Handle,
    smoke: Option<(SmokeMode, PathBuf)>,
) -> Result<App, &'static str> {
    let button = WS_CHILD | WS_VISIBLE | WS_TABSTOP;
    let files_button = child(
        parent,
        instance,
        "BUTTON",
        "Files",
        button,
        (12, 12, 90, 28),
        FILES_ID,
    )?;
    let draft_button = child(
        parent,
        instance,
        "BUTTON",
        "Draft",
        button,
        (108, 12, 90, 28),
        DRAFT_ID,
    )?;
    let caption = child(
        parent,
        instance,
        "STATIC",
        "Offline: synthetic Files / transient Draft",
        WS_CHILD | WS_VISIBLE,
        (12, 48, 390, 22),
        0,
    )?;
    let files = child(
        parent,
        instance,
        "LISTBOX",
        "",
        WS_CHILD | WS_VISIBLE | WS_BORDER | WS_TABSTOP | WS_VSCROLL,
        (12, 74, 390, 200),
        0,
    )?;
    for row in [
        "Synthetic: example-a.txt",
        "Synthetic: example-b.rs",
        "Synthetic: notes.md",
    ] {
        if unsafe { SendMessageW(files, LB_ADDSTRING, 0, wide(row).as_ptr() as isize) } < 0 {
            return Err("Could not populate the synthetic list.");
        }
    }
    let draft = child(
        parent,
        instance,
        "EDIT",
        "",
        WS_CHILD
            | WS_BORDER
            | WS_TABSTOP
            | WS_VSCROLL
            | ES_MULTILINE
            | ES_WANTRETURN
            | ES_AUTOVSCROLL,
        (12, 74, 390, 200),
        DRAFT_EDIT_ID,
    )?;
    unsafe { SendMessageW(draft, EM_SETLIMITTEXT, MAX_DRAFT_UTF16, 0) };
    let status = child(
        parent,
        instance,
        "STATIC",
        "Files: synthetic rows; no disk access.",
        WS_CHILD | WS_VISIBLE,
        (12, 288, 390, 24),
        FIRST_KEY_STATUS_ID,
    )?;
    let smoke = match smoke {
        Some((mode, receipt_dir)) => {
            let input = child(
                parent,
                instance,
                "EDIT",
                "First key input — press one printable ASCII character",
                WS_CHILD | WS_VISIBLE | WS_BORDER | WS_TABSTOP,
                (12, 318, 390, 24),
                FIRST_KEY_INPUT_ID,
            )?;
            set_status(
                status,
                "Waiting for first printable key while readiness is pending",
            );
            Some(SmokeState::new(mode, receipt_dir, input, draft)?)
        }
        None => None,
    };
    Ok(App {
        shell: ShellState::new(None),
        files_button,
        draft_button,
        caption,
        files,
        draft,
        status,
        smoke,
    })
}

fn handle_smoke_input(app: *mut App, message: &Msg) -> bool {
    let Some(smoke) = (unsafe { &mut (*app).smoke }).as_mut() else {
        return false;
    };
    if message.hwnd != smoke.input {
        return false;
    }
    let Ok(byte) = u8::try_from(message.wparam) else {
        return false;
    };
    if !(32..=126).contains(&byte) {
        return false;
    }
    let (draft, status) = unsafe { ((*app).draft, (*app).status) };
    smoke.handle(byte, draft, status);
    true
}

fn run(kind: RunKind) -> Result<(), &'static str> {
    let smoke = match kind {
        RunKind::Smoke(mode, receipt_dir) => Some((mode, receipt_dir)),
        RunKind::Normal => None,
        RunKind::Child => unreachable!("child mode branches before Win32 UI"),
    };
    let instance = unsafe { GetModuleHandleW(null()) };
    if instance.is_null() {
        return Err("Could not get the module handle.");
    }
    let class_name = wide("AiDeOfflineFilesDraftExample");
    let class = WindowClass {
        size: std::mem::size_of::<WindowClass>() as u32,
        style: 0,
        procedure: Some(window_proc),
        class_extra: 0,
        window_extra: 0,
        instance,
        icon: null_mut(),
        cursor: null_mut(),
        background: 6_usize as Handle,
        menu_name: null(),
        class_name: class_name.as_ptr(),
        small_icon: null_mut(),
    };
    if unsafe { RegisterClassExW(&class) } == 0 {
        return Err("Could not register the offline shell window class.");
    }
    let title = if smoke.is_some() {
        "AI-DE First Key Echo (offline smoke)"
    } else {
        "AI-DE Files / Draft (offline example)"
    };
    let height = if smoke.is_some() { 410 } else { 360 };
    let window = unsafe {
        CreateWindowExW(
            0,
            class_name.as_ptr(),
            wide(title).as_ptr(),
            WS_CAPTION
                | WS_SYSMENU
                | WS_MINIMIZEBOX
                | if smoke.is_some() { 0 } else { WS_THICKFRAME },
            120,
            120,
            430,
            height,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        )
    };
    if window.is_null() {
        return Err("Could not create the offline shell window.");
    }
    let app = match setup(window, instance, smoke) {
        Ok(app) => app,
        Err(message) => {
            unsafe { DestroyWindow(window) };
            return Err(message);
        }
    };
    let input = app.smoke.as_ref().map(|smoke| smoke.input);
    let app = Box::into_raw(Box::new(app));
    let initial_files = unsafe { (*app).files };
    let initial_status = unsafe { (*app).status };
    unsafe { SetLastError(0) };
    let previous = unsafe { SetWindowLongPtrW(window, GWLP_USERDATA, app as isize) };
    if previous != 0 || unsafe { GetLastError() } != 0 {
        unsafe { DestroyWindow(window) };
        if previous == 0 {
            drop(unsafe { Box::from_raw(app) });
        }
        return Err("Could not attach offline shell state.");
    }
    unsafe {
        ShowWindow(window, SW_SHOW);
        SetForegroundWindow(window);
    }
    let focus = input.unwrap_or(initial_files);
    unsafe { SetLastError(0) };
    let previous_focus = unsafe { SetFocus(focus) };
    if previous_focus.is_null() && unsafe { GetLastError() } != 0 {
        set_status(initial_status, "Files visible; keyboard focus unavailable.");
    }
    if let Some(smoke) = unsafe { (*app).smoke.as_ref() } {
        if smoke.ready_receipt().is_err() {
            unsafe { DestroyWindow(window) };
            return Err("Ready receipt I/O refusal.");
        }
    }
    let mut message = Msg {
        hwnd: null_mut(),
        message: 0,
        wparam: 0,
        lparam: 0,
        time: 0,
        pt: Point { x: 0, y: 0 },
        l_private: 0,
    };
    loop {
        let result = unsafe { GetMessageW(&mut message, null_mut(), 0, 0) };
        if result == -1 {
            unsafe { DestroyWindow(window) };
            return Err("Offline shell message loop failed.");
        }
        if result == 0 {
            break;
        }
        if message.message == WM_CHAR && handle_smoke_input(app, &message) {
            continue;
        }
        if unsafe { IsDialogMessageW(window, &mut message) } == 0 {
            unsafe { TranslateMessage(&message) };
            unsafe { DispatchMessageW(&message) };
        }
    }
    Ok(())
}

fn parse_run() -> Result<RunKind, &'static str> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.is_empty() {
        return Ok(RunKind::Normal);
    }
    if args.len() == 2 && args[0] == "--first-key-child" {
        let role = args[1].to_str().ok_or("Child role must be ASCII.")?;
        if role != "selected" && role != "decoy" {
            return Err("Unknown private child role.");
        }
        return Ok(RunKind::Child);
    }
    if args.len() == 4 && args[0] == "--smoke" && args[2] == "--receipt-dir" {
        let mode = args[1]
            .to_str()
            .and_then(SmokeMode::parse)
            .ok_or("Smoke mode must be exactly echo or refuse.")?;
        return Ok(RunKind::Smoke(mode, PathBuf::from(&args[3])));
    }
    Err("Usage: win32_files_draft.exe [--smoke echo|refuse --receipt-dir <empty dir>]")
}

fn run_child() -> Result<(), &'static str> {
    let mut bytes = Vec::new();
    std::io::stdin()
        .take(2)
        .read_to_end(&mut bytes)
        .map_err(|_| "Private child stdin failed.")?;
    if bytes.len() > 1 {
        return Err("Private child received more than one byte.");
    }
    let mut stdout = std::io::stdout().lock();
    stdout
        .write_all(&bytes)
        .map_err(|_| "Private child stdout failed.")?;
    stdout.flush().map_err(|_| "Private child flush failed.")
}

fn main() -> Result<(), &'static str> {
    let kind = parse_run()?;
    match kind {
        RunKind::Child => run_child(),
        other => run(other),
    }
}

#[cfg(test)]
mod process_tests {
    use super::{ChildOutput, is_confirmed_missing_current_dir, observed_echo, spawn_role};
    use std::env;
    use std::fs;
    use std::io;
    use std::path::PathBuf;
    use std::process;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct Scratch(PathBuf);

    static NEXT_SCRATCH: AtomicU64 = AtomicU64::new(0);

    impl Scratch {
        fn create(path: PathBuf) -> io::Result<Self> {
            fs::create_dir(&path)?;
            Ok(Self(path))
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir(&self.0);
        }
    }

    fn exclusive_scratch(label: &str) -> io::Result<Scratch> {
        let sequence = NEXT_SCRATCH.fetch_add(1, Ordering::Relaxed);
        Scratch::create(
            env::temp_dir().join(format!("first-key-{label}-{}-{sequence}", process::id())),
        )
    }

    #[test]
    fn observed_echo_empty_output_declines_without_panic() {
        let output = ChildOutput {
            bytes: Vec::new(),
            exited: true,
        };
        assert_eq!(observed_echo(&output), None);
    }

    #[test]
    fn selected_launch_missing_current_directory_is_confirmed() {
        let executable = env::current_exe().expect("test executable");
        assert!(executable.is_file());
        let scratch = exclusive_scratch("selected-launch").expect("exclusive scratch directory");
        let missing = scratch.0.join("selected-child-current-dir-missing");
        assert!(!missing.try_exists().expect("missing directory check"));
        let error = match spawn_role("selected", Some(&missing)) {
            Ok(_) => panic!("selected child unexpectedly started"),
            Err(error) => error,
        };
        assert!(is_confirmed_missing_current_dir(&error));
    }

    #[test]
    fn exclusive_scratch_creation_refuses_an_existing_directory_without_cleanup() {
        let owner = exclusive_scratch("collision-owner").expect("exclusive owner directory");
        let occupied = owner.0.join("occupied");
        fs::create_dir(&occupied).expect("pre-existing collision directory");
        let sentinel = occupied.join("foreign-object");
        fs::write(&sentinel, b"foreign").expect("collision sentinel");

        let error = match Scratch::create(occupied.clone()) {
            Ok(_) => panic!("second create unexpectedly succeeded"),
            Err(error) => error,
        };
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(
            fs::read(&sentinel).expect("collision sentinel remains"),
            b"foreign"
        );
        assert!(occupied.is_dir());

        fs::remove_file(sentinel).expect("test sentinel cleanup");
        fs::remove_dir(occupied).expect("collision directory cleanup");
    }
}
