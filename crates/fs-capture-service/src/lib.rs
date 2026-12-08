//! `fs-capture-service`: the screenshots of one folder as a service (one process per person) over fs-rpc. It serves the form
//! `tiles@1.1.0` with the picture bytes of every tile, and the read command `capture.list`. It is read only: nothing here takes,
//! changes or deletes a picture, and it is built without a screen source (no `xcap`).
//!
//! The library takes NOTHING from its process: the composition root (the binary of this crate, or a program that links the module
//! in through [`maker()`], feature `maker`) hands it one start value, and [`build`] makes the module of it.
//!
//! Pattern: Facade – this file only declares modules and re-exports.

#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![warn(clippy::pedantic)]
// The generated `Server` trait is async for every method, also those that never wait.
#![allow(clippy::unused_async_trait_impl)]

mod build;
mod core;
#[cfg(feature = "maker")]
mod maker;
mod rows;
mod rules;
mod service;

pub use build::build;
pub use core::{COMMAND_LIST, CaptureCore, FORM_TILES, PAGE_MAX, PROVIDER, SCOPE_ALL};
#[cfg(feature = "maker")]
pub use maker::{CaptureMaker, maker};
pub use rows::{PICTURE_FIELD, tile};
pub use rules::{CaptureRules, NO_CONNECTION, NOT_A_PERSON, NOT_THE_OWNER, READ_ONLY};
pub use service::{CaptureService, device_owner};

/// The name of the module for the socket (`capture.sock`), for `Control.version` and for the folder `modules/capture`.
pub const PROGRAM: &str = PROVIDER;
