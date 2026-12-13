use std::ffi::OsString;

#[path = "../src/product_startup.rs"]
mod product_startup;

use product_startup::{
    EXIT_NATIVE_WORKBENCH_UNAVAILABLE, EXIT_UNSUPPORTED_ARGUMENTS, NativeWorkbenchOutcome,
    StartupDecision, decide_startup, handoff_native_workbench,
};

fn args(values: &[&str]) -> impl IntoIterator<Item = OsString> {
    values.iter().map(OsString::from).collect::<Vec<_>>()
}

#[test]
fn empty_args_request_native_workbench_handoff() {
    assert_eq!(
        decide_startup(std::iter::empty()),
        StartupDecision::InvokeNativeWorkbench,
        "the product root must route an unqualified invocation to the native-workbench handoff",
    );
}

#[test]
fn unsupported_and_qualification_only_args_reject_without_handoff() {
    for value in [
        "--draft",
        "--qualification",
        "--smoke",
        "--debug",
        "--authority",
        "--authoritative",
        "--production",
        "unknown",
    ] {
        assert_eq!(
            decide_startup(args(&[value])),
            StartupDecision::RejectUnsupportedArguments,
            "{value} must be refused before any handoff",
        );
    }
    assert_eq!(
        decide_startup(args(&["--draft", "--smoke"])),
        StartupDecision::RejectUnsupportedArguments,
        "qualification combinations must be refused before any handoff",
    );
}

#[test]
fn native_workbench_boundary_reports_unavailable_with_distinct_non_success_outcome() {
    assert_eq!(handoff_native_workbench(), NativeWorkbenchOutcome::Unavailable);
    assert_ne!(EXIT_NATIVE_WORKBENCH_UNAVAILABLE, 0);
    assert_ne!(EXIT_UNSUPPORTED_ARGUMENTS, 0);
    assert_ne!(EXIT_NATIVE_WORKBENCH_UNAVAILABLE, EXIT_UNSUPPORTED_ARGUMENTS);
}
