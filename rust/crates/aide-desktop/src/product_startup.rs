use std::ffi::OsString;

pub const EXIT_UNSUPPORTED_ARGUMENTS: u8 = 64;
pub const EXIT_NATIVE_WORKBENCH_UNAVAILABLE: u8 = 70;

#[derive(Debug, PartialEq, Eq)]
pub enum StartupDecision {
    InvokeNativeWorkbench,
    RejectUnsupportedArguments,
}

#[derive(Debug, PartialEq, Eq)]
pub enum NativeWorkbenchOutcome {
    Unavailable,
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

pub fn handoff_native_workbench() -> NativeWorkbenchOutcome {
    NativeWorkbenchOutcome::Unavailable
}
