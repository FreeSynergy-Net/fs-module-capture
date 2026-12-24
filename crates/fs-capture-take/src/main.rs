//! `fs-capture-take` command line. Built with help from Claude (AI).

mod args;
mod private;
mod run;

use std::process::ExitCode;

use fs_module_capture::{CaptureError, CaptureSource};

#[cfg(feature = "xcap")]
#[allow(clippy::unnecessary_wraps)] // same signature as the build without a backend
fn source() -> Result<Box<dyn CaptureSource>, CaptureError> {
    Ok(Box::new(fs_module_capture::XcapSource))
}

#[cfg(not(feature = "xcap"))]
fn source() -> Result<Box<dyn CaptureSource>, CaptureError> {
    Err(CaptureError::new(
        fs_module_capture::ErrorCode::Backend,
        "this build has no capture backend (built without feature `xcap`)",
    ))
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let inv = match args::parse(&argv) {
        Ok(i) => i,
        Err(msg) => {
            eprintln!("error[E_USAGE]: {msg}\n\n{}", args::HELP);
            return ExitCode::from(2);
        }
    };
    let mut out = std::io::stdout().lock();
    let mut warn = std::io::stderr().lock();
    // Consent first: the refusal is the same whatever backend is built in.
    let result = run::consent(&inv)
        .and_then(|()| source())
        .and_then(|s| run::run(&inv, s.as_ref(), &mut out, &mut warn));
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error[{}]: {}", e.code().as_str(), e.message());
            ExitCode::from(1)
        }
    }
}
