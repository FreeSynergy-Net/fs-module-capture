//! `fs-capture-service serve`: the options, the capture folder, the serving.
//!
//! Pattern: Template method over fs-rpc `run_until_signal_serving` (as the other module services): bind the socket (one service
//! per person), start the heartbeat, prepare the folder (0700), serve until a signal or `Control.stop`.

use std::ffi::OsString;

use fs_kernel_service_shell::edge_way;
use fs_kernel_types::{CheckedName as _, ProviderName};
use fs_rpc::{PrivateDataDir, ServerIdentity, ServerOptions, Serving, run_until_signal_serving};

use crate::service::CaptureService;

/// The name of the module for the socket (`capture.sock`), for `Control.version` and for the folder `modules/capture`.
pub const PROGRAM: &str = crate::core::PROVIDER;

const NAME: &str = "fs-capture-service";
const USAGE: &str = "fs-capture-service [serve] [--socket PATH] [--data DIR]\nDefaults: $XDG_RUNTIME_DIR/freesynergy/capture.sock, $XDG_DATA_HOME/freesynergy/modules/capture (the capture folder)\nServes the screenshots of that folder (form tiles, command capture.list). Read only: it takes no pictures.";

/// The words of `serve` with the folder of this module where none was given; a leading `serve` is dropped.
fn words(args: impl IntoIterator<Item = OsString>) -> Vec<OsString> {
    let mut args: Vec<OsString> = args.into_iter().collect();
    if args.first().is_some_and(|a| a == "serve") {
        args.remove(0);
    }
    if !args.iter().any(|a| a == "--data")
        && let Some(dir) = fs_module_capture::default_folder()
    {
        args.push("--data".into());
        args.push(dir.into_os_string());
    }
    args
}

/// Run the server with `args`; the exit code: 0 after a signal or `--help`, 2 for a mistake in the words, 1 when serving failed.
///
/// # Panics
/// Never: `PROGRAM` is a fixed provider name (a test of the crate holds it).
#[must_use]
pub fn serve_command(args: impl IntoIterator<Item = OsString>) -> i32 {
    let options = match ServerOptions::parse(
        edge_way(),
        &ProviderName::parse(PROGRAM).expect("the socket name of this module is a provider name"),
        words(args),
    ) {
        Ok(Some(options)) => options,
        Ok(None) => {
            println!("{USAGE}");
            return 0;
        }
        Err(problem) => {
            eprintln!("{NAME}: {problem}");
            return 2;
        }
    };
    let (socket, data) = (options.socket, options.data);
    let serving =
        Serving::new(ServerIdentity::new(NAME, env!("CARGO_PKG_VERSION"))).with_heartbeat();
    let served = run_until_signal_serving(&socket, serving, || async move {
        Ok(CaptureService::new(
            PrivateDataDir::prepare(&data)?.path().to_path_buf(),
        ))
    });
    match served {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("{NAME}: {e}");
            i32::from(e.kind() != std::io::ErrorKind::Interrupted)
        }
    }
}
