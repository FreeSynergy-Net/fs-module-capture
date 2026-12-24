//! The factory of the capability of one connection.
//!
//! Pattern: Factory – `CaptureService` hands every connection fs-rpc accepts the `FormSource` of the one `Guarded<CaptureCore>`.
//! The caller is read by the system (`SO_PEERCRED` on Unix); a connection whose caller the system does not tell is dropped by
//! fs-rpc. Every admitted connection acts for the owner of the device.

use std::path::PathBuf;

use fs_kernel_types::{BasicValue as _, PersonArt, PersonRef, Reference};
use fs_kernel_way::{Caller, CallerError};
use fs_rpc::{
    ActorOfConnection, FixedPerson, Guarded, LOCAL_OWNER, OsUserIsPerson, PerConnection, Ports,
};

use crate::core::CaptureCore;
use crate::rules::CaptureRules;

/// The owner of this device (`fs_rpc::LOCAL_OWNER`): the captures carry no person, so the module `person` is not needed.
///
/// # Panics
/// Never: the constant of fs-rpc is an IRI.
#[must_use]
pub fn device_owner() -> PersonRef {
    PersonRef {
        id: Reference::parse(LOCAL_OWNER).expect("LOCAL_OWNER is an IRI"),
        art: PersonArt::Person,
        abzug: None,
    }
}

/// The service: one guarded core, one `FormSource` per connection.
pub struct CaptureService {
    guarded: Guarded<CaptureCore>,
}

impl CaptureService {
    /// Serve the captures of `folder`.
    ///
    /// # Panics
    /// Outside a `LocalSet` (as `Guarded::new`).
    #[must_use]
    pub fn new(folder: PathBuf) -> Self {
        Self::with_actor(folder, OsUserIsPerson)
    }

    /// [`new`](Self::new) with another source of "person or bot" (a test that shows a bot is refused).
    ///
    /// # Panics
    /// As [`new`](Self::new).
    #[must_use]
    pub fn with_actor(folder: PathBuf, actor: impl ActorOfConnection + 'static) -> Self {
        let owner = device_owner();
        let core = CaptureCore::new(folder, Box::new(CaptureRules::new(owner.clone())));
        Self {
            guarded: Guarded::new(core, Ports::new(actor, FixedPerson(owner))),
        }
    }
}

impl PerConnection for CaptureService {
    fn bootstrap(&mut self, caller: &Caller) -> capnp::capability::Client {
        self.guarded.connect(caller).client
    }

    fn refused(&mut self, why: &CallerError) {
        eprintln!(
            "fs-capture-service: connection dropped, the system did not say who it is: {why:?}"
        );
    }
}
