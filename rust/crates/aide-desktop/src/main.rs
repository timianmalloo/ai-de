mod product_startup;

use std::env;
use std::process::ExitCode;

use product_startup::{
    EXIT_NATIVE_WORKBENCH_UNAVAILABLE, EXIT_UNSUPPORTED_ARGUMENTS, NativeWorkbenchOutcome,
    StartupDecision, decide_startup, handoff_native_workbench,
};

fn main() -> ExitCode {
    match decide_startup(env::args_os().skip(1)) {
        StartupDecision::InvokeNativeWorkbench => match handoff_native_workbench() {
            NativeWorkbenchOutcome::Unavailable => {
                eprintln!("aide-desktop: native workbench unavailable");
                ExitCode::from(EXIT_NATIVE_WORKBENCH_UNAVAILABLE)
            }
        },
        StartupDecision::RejectUnsupportedArguments => {
            eprintln!("aide-desktop: unsupported arguments");
            ExitCode::from(EXIT_UNSUPPORTED_ARGUMENTS)
        }
    }
}
