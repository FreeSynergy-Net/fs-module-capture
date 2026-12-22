//! The rights of the capture service, for `fs_rpc::Guarded`.
//!
//! Pattern: Strategy – the `RightsRules` of the captures: only the owner of the device, on a living connection, as a person, and
//! only to READ. Every other command key is refused (fail closed): a command that takes or removes a picture cannot reach the
//! core even if one were added there without a rule here.

use fs_kernel_interfaces::decision::{Decide, Ruling};
use fs_kernel_interfaces::module::{
    Allowed, Ask, Caller, Context, Denied, HiddenReason, READ_COMMAND, RightsRules, Verdict,
    WATCH_COMMAND,
};
use fs_kernel_types::PersonRef;

use crate::core::COMMAND_LIST;

/// The reason when the caller is not proven a person.
pub const NOT_A_PERSON: &str = "not-a-person";
/// The reason when there is no living connection behind the context.
pub const NO_CONNECTION: &str = "no-connection";
/// The reason when the context acts for another person than the owner of this device.
pub const NOT_THE_OWNER: &str = "not-the-owner";
/// The reason for every command that is not a read.
pub const READ_ONLY: &str = "read-only";

/// The command keys that only read.
const READS: [&str; 3] = [READ_COMMAND, WATCH_COMMAND, COMMAND_LIST];

/// The rules of the capture service: the owner reads, nobody writes.
#[derive(Clone, Debug)]
pub struct CaptureRules {
    owner: PersonRef,
}

impl CaptureRules {
    /// The rules for the device whose person is `owner`.
    #[must_use]
    pub fn new(owner: PersonRef) -> Self {
        Self { owner }
    }

    /// Why `who` may not, or `None` if `who` is the owner.
    fn refusal(&self, who: &Context) -> Option<&'static str> {
        if !who.in_person() {
            return Some(NOT_A_PERSON);
        }
        if !matches!(who.caller(), Caller::Connection { .. }) {
            return Some(NO_CONNECTION);
        }
        (who.person() != &self.owner).then_some(NOT_THE_OWNER)
    }
}

impl Decide<Ask<'_>> for CaptureRules {
    type Yes = Allowed;
    type No = Denied;

    fn decide(&self, ask: &Ask<'_>) -> Verdict {
        let why = self
            .refusal(ask.who)
            .or_else(|| (!READS.contains(&ask.command)).then_some(READ_ONLY));
        why.map_or(Ruling::Yes(Allowed::new()), |reason| {
            Ruling::No(Denied::fixed(reason))
        })
    }
}

impl RightsRules for CaptureRules {
    fn hidden(&self, who: &Context, _record: &str, _field: &str) -> Option<HiddenReason> {
        self.refusal(who).map(|_| HiddenReason::NoRight)
    }
}
