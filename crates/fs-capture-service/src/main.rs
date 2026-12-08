//! The program `fs-capture-service`: the composition root of the capture module as a process of its own. Everything taken from
//! the process (the words, the environment, the exit) is here and in `serve.rs`; the library takes a start value.
//!
//! Pattern: Composition Root – one call.

mod serve;

fn main() {
    std::process::exit(serve::serve_command(std::env::args_os().skip(1)));
}
