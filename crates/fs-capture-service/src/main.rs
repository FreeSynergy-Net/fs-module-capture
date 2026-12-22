//! The program `fs-capture-service`: the service of the capture module. All of it is in the library.
//!
//! Pattern: Facade – one call.

fn main() {
    std::process::exit(fs_module_capture_service::serve_command(
        std::env::args_os().skip(1),
    ));
}
