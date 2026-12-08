//! The factory of the capability of one connection.
//!
//! Pattern: Factory – `CaptureService` hands every connection fs-rpc accepts the `FormSource` of the one `Guarded<CaptureCore>`.
//! The caller is read by the system (`SO_PEERCRED` on Unix); a connection whose caller the system does not tell is dropped by
//! fs-rpc. Who the connection acts for and whether it is a person come from the ports of the composition root.

use std::path::PathBuf;

use fs_rpc::{Caller, CallerError, Guarded, LOCAL_OWNER, PerConnection, Ports};
use fs_types::{BasicValue as _, PersonArt, PersonRef, Reference};

use crate::core::CaptureCore;
use crate::rules::CaptureRules;

/// The owner of this device (`fs_rpc::LOCAL_OWNER`): what the service binary puts into its start value, because the captures
/// carry no person and so the service needs no module `person`. A linked program gives its own owner instead.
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

/// The service: one guarded core, one `FormSource` per connection. Made by [`build`](crate::build) only.
pub struct CaptureService {
    guarded: Guarded<CaptureCore>,
}

impl CaptureService {
    /// The captures of `folder`, which only `owner` may read. Outside a `LocalSet` this panics (as `Guarded::new`).
    pub(crate) fn over(folder: PathBuf, owner: PersonRef, ports: Ports) -> Self {
        let core = CaptureCore::new(folder, Box::new(CaptureRules::new(owner)));
        Self {
            guarded: Guarded::new(core, ports),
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
