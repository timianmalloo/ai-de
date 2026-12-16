mod product_startup;

use std::env;
use std::process::ExitCode;

use product_startup::{StartupDecision, decide_startup};

fn main() -> ExitCode {
    match decide_startup(env::args_os().skip(1)) {
        StartupDecision::InvokeNativeWorkbench => {
            match product_startup::handoff_native_workbench() {
                Ok(code) => ExitCode::from(code),
                Err(error) => {
                    eprintln!("aide-desktop: {error}");
                    ExitCode::from(70)
                }
            }
        }
        #[cfg(windows)]
        StartupDecision::InvokeNativeHelper => ExitCode::from(product_startup::run_native_helper()),
        StartupDecision::RejectUnsupportedArguments => {
            eprintln!("aide-desktop: unsupported arguments. Run aide-desktop with no arguments.");
            ExitCode::from(64)
        }
    }
}
