//! `fs-capture-service`: the screenshots of one folder as a service (one process per person) over fs-rpc. It serves the form
//! `tiles@1.1.0` with the picture bytes of every tile, and the read command `capture.list`. It is read only: nothing here takes,
//! changes or deletes a picture, and it is built without a screen source (no `xcap`).
//!
//! Pattern: Facade – this file only declares modules and re-exports.

#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![warn(clippy::pedantic)]
// The generated `Server` trait is async for every method, also those that never wait.
#![allow(clippy::unused_async_trait_impl)]

mod core;
mod rows;
mod rules;
mod serve;
mod service;

pub use core::{COMMAND_LIST, CaptureCore, FORM_TILES, PAGE_MAX, PROVIDER, SCOPE_ALL};
pub use rows::{PICTURE_FIELD, tile};
pub use rules::{CaptureRules, NO_CONNECTION, NOT_A_PERSON, NOT_THE_OWNER, READ_ONLY};
pub use serve::{PROGRAM, serve_command};
pub use service::{CaptureService, device_owner};
