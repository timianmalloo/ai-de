use std::ffi::OsString;

#[cfg(windows)]
#[path = "native_host/mod.rs"]
mod native_host;

#[derive(Debug, PartialEq, Eq)]
pub enum StartupDecision {
    InvokeNativeWorkbench,
    #[cfg(windows)]
    InvokeNativeHelper,
    RejectUnsupportedArguments,
}

pub fn decide_startup<I>(args: I) -> StartupDecision
where
    I: IntoIterator<Item = OsString>,
{
    let mut args = args.into_iter();
    let Some(first_arg) = args.next() else {
        return StartupDecision::InvokeNativeWorkbench;
    };
    #[cfg(windows)]
    if first_arg == "--native-host-helper"
        && args.next().is_none()
        && native_host::helper_requested()
    {
        return StartupDecision::InvokeNativeHelper;
    }
    #[cfg(not(windows))]
    let _ = first_arg;
    StartupDecision::RejectUnsupportedArguments
}

#[cfg(windows)]
pub use native_host::run as handoff_native_workbench;

#[cfg(windows)]
pub fn run_native_helper() -> u8 {
    native_host::run_helper()
}

#[cfg(not(windows))]
pub fn handoff_native_workbench() -> Result<u8, &'static str> {
    Err("NATIVE_WINDOWS_REQUIRED: Open aide-desktop from a Windows terminal.")
}
