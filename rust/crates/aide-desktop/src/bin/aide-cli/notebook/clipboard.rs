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
    use windows_sys::Win32::System::{
        DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard},
        Memory::{GlobalLock, GlobalSize, GlobalUnlock},
        Ole::CF_UNICODETEXT,
    };
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(input_error(
            "NOTEBOOK_INTERACTIVE_REQUIRED: paste needs an interactive terminal",
        ));
    }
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
