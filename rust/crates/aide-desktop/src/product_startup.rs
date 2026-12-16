use std::ffi::OsString;

#[cfg(windows)]
#[path = "native_host/mod.rs"]
mod native_host;

#[derive(Debug, PartialEq, Eq)]
pub enum StartupDecision {
    InvokeNativeWorkbench,
    RejectUnsupportedArguments,
}

pub fn decide_startup<I>(args: I) -> StartupDecision
where
    I: IntoIterator<Item = OsString>,
{
    if args.into_iter().next().is_none() {
        StartupDecision::InvokeNativeWorkbench
    } else {
        StartupDecision::RejectUnsupportedArguments
    }
}

#[cfg(windows)]
pub use native_host::run as handoff_native_workbench;

#[cfg(not(windows))]
pub fn handoff_native_workbench() -> Result<u8, &'static str> {
    Err("NATIVE_WINDOWS_REQUIRED: Open aide-desktop from a Windows terminal.")
}
