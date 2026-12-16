//! Text only, on explicit request. Never replace or clear the system clipboard.
use super::input_error;
use std::io;

#[cfg(any(test, windows))]
fn decode(units: &[u16]) -> io::Result<String> {
    let invalid =
        || input_error("NOTEBOOK_PASTE: missing or invalid Unicode text. Original retained.");
    let end = units
        .iter()
        .position(|v| *v == 0)
        .filter(|n| *n > 0)
        .ok_or_else(invalid)?;
    let text = String::from_utf16(&units[..end]).map_err(|_| invalid())?;
    super::validate_body(&text)?;
    Ok(text)
}

#[cfg(windows)]
pub(super) fn read() -> io::Result<String> {
    use std::io::IsTerminal;
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(input_error(
            "NOTEBOOK_INTERACTIVE_REQUIRED: paste needs an interactive terminal",
        ));
    }
    read_native()
}

#[cfg(windows)]
fn read_native() -> io::Result<String> {
    use windows_sys::Win32::System::{
        DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard},
        Ole::CF_UNICODETEXT,
    };
    let unavailable =
        || input_error("NOTEBOOK_PASTE: Unicode text unavailable. Original retained.");
    struct Clipboard;
    impl Drop for Clipboard {
        fn drop(&mut self) {
            // SAFETY: created only by successful OpenClipboard on this thread.
            unsafe {
                CloseClipboard();
            }
        }
    }
    // SAFETY: no ownership transfer. Keep the clipboard open and the handle
    // locked until copying the bounded NUL-terminated UTF-16 text.
    unsafe {
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            return Err(unavailable());
        }
        let _open = Clipboard;
        let handle = GetClipboardData(CF_UNICODETEXT.into());
        if handle.is_null() {
            return Err(unavailable());
        }
        read_handle(handle)
    }
}

/// Safety: caller keeps the HGLOBAL alive and excludes competing writes.
#[cfg(windows)]
unsafe fn read_handle(handle: windows_sys::Win32::Foundation::HGLOBAL) -> io::Result<String> {
    use windows_sys::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
    let unavailable =
        || input_error("NOTEBOOK_PASTE: Unicode text unavailable. Original retained.");
    // SAFETY: the caller guarantees handle lifetime. The length comes from
    // GlobalSize and the locked storage remains pinned until copying ends.
    unsafe {
        let bytes = GlobalSize(handle);
        if bytes < 2 || bytes > 2 * (super::MAX_BODY_BYTES + 1) {
            return Err(super::body_limit());
        }
        let data = GlobalLock(handle).cast::<u16>();
        if data.is_null() {
            return Err(unavailable());
        }
        let result = decode(std::slice::from_raw_parts(data, bytes / 2));
        GlobalUnlock(handle);
        result
    }
}

#[cfg(not(windows))]
pub(super) fn read() -> io::Result<String> {
    Err(input_error(
        "Native clipboard requires Windows. Use notebook insert with a JSON string.",
    ))
}

#[test]
fn preserves_multiline_unicode_without_executing_or_converting_commands() {
    let text = "Δ雪🙂\r\nrun\r\nquit";
    let units = text.encode_utf16().chain([0]).collect::<Vec<_>>();
    assert_eq!(decode(&units).unwrap(), text);
    assert!(decode(&[0xd800, 0]).is_err());
    assert!(decode(&[65]).is_err());
    assert!(
        decode(
            &"aide-sentinel-credential-v1"
                .encode_utf16()
                .chain([0])
                .collect::<Vec<_>>()
        )
        .is_err()
    );
}

#[test]
#[cfg(windows)]
fn windows_text_handle_is_read_without_mutation() {
    use windows_sys::Win32::{
        Foundation::GlobalFree,
        System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock},
    };
    let text = "Synthetic Δ雪🙂\r\nquit";
    let value = text.encode_utf16().chain([0]).collect::<Vec<_>>();
    // SAFETY: the fixture owns this movable HGLOBAL until both reads complete.
    // No access to the user's clipboard or active window station.
    unsafe {
        let handle = GlobalAlloc(GMEM_MOVEABLE, value.len() * 2);
        assert!(!handle.is_null());
        let data = GlobalLock(handle).cast::<u16>();
        assert!(!data.is_null());
        std::ptr::copy_nonoverlapping(value.as_ptr(), data, value.len());
        GlobalUnlock(handle);
        let first = read_handle(handle);
        let second = read_handle(handle);
        assert!(GlobalFree(handle).is_null());
        assert_eq!(first.unwrap(), text);
        assert_eq!(second.unwrap(), text);
    }
}
