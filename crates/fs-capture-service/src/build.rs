//! The ONE way the capture module comes into being, for both composition roots: the service binary (`serve.rs`) and the maker of
//! a linked program (`maker.rs`).
//!
//! Pattern: Factory Method – everything comes from the start value [`Start`] of the composition root: the capture folder, the
//! owner (ready, never asked for here), who on a connection is a person and the clock. Nothing is read from the process and
//! nothing has a default: no owner or a folder that is not private make no module.
//! Deviation: the module writes nothing, so the work under way and the stop of the start value are not used.

use std::io;

use fs_rpc::{Start, prepare_data_dir};

use crate::service::CaptureService;

/// The module over the captures in [`Start::data`], for [`Start::owner`]. Call it inside the `LocalSet` of the program.
///
/// # Errors
/// The start value has no owner (nothing is made then), or the folder is not private to this user or cannot be made.
pub fn build(start: &Start) -> io::Result<CaptureService> {
    let owner = start
        .owner()
        .cloned()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "the start value has no owner"))?;
    let ports = start.ports()?;
    let folder = prepare_data_dir(start.data())?;
    Ok(CaptureService::over(folder, owner, ports))
}
