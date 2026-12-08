//! `fs-capture-service serve`: the options, the capture folder, the start value, the serving.
//!
//! Pattern: Composition Root (way `process`) over fs-rpc `run_until_signal_serving` – bind the socket (one service per person),
//! start the heartbeat, make the start value ("the OS user is the person" and the owner of the device, chosen HERE), build the
//! module with the one `build` and serve until a signal or `Control.stop`.

use std::ffi::OsString;

use fs_capture_service::{PROGRAM, build, device_owner};
use fs_rpc::{
    OsUserIsPerson, ServerIdentity, ServerOptions, Serving, Start, default_data_dir,
    run_until_signal_serving,
};

const NAME: &str = "fs-capture-service";
const USAGE: &str = "fs-capture-service [serve] [--socket PATH] [--data DIR]\nDefaults: $XDG_RUNTIME_DIR/freesynergy/capture.sock, $XDG_DATA_HOME/freesynergy/modules/capture (the capture folder)\nServes the screenshots of that folder (form tiles, command capture.list). Read only: it takes no pictures.";

/// The words of `serve` with the folder of this module where none was given; a leading `serve` is dropped.
fn words(args: impl IntoIterator<Item = OsString>) -> Vec<OsString> {
    let mut args: Vec<OsString> = args.into_iter().collect();
    if args.first().is_some_and(|a| a == "serve") {
        args.remove(0);
    }
    if !args.iter().any(|a| a == "--data")
        && let Some(dir) = default_data_dir(&format!("modules/{PROGRAM}"))
    {
        args.push("--data".into());
        args.push(dir.into_os_string());
    }
    args
}

/// Run the server with `args`; the exit code: 0 after a signal or `--help`, 2 for a mistake in the words, 1 when serving failed.
pub fn serve_command(args: impl IntoIterator<Item = OsString>) -> i32 {
    let options = match ServerOptions::parse(PROGRAM, words(args)) {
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
    let start = Start::new(data, OsUserIsPerson)
        .with_owner(device_owner())
        .with_serving(&serving);
    let served = run_until_signal_serving(&socket, serving, || async move { build(&start) });
    match served {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("{NAME}: {e}");
            i32::from(e.kind() != std::io::ErrorKind::Interrupted)
        }
    }
}
