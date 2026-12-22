//! Who may: only the owner as a person, and only to read.
//!
//! Pattern: Specification test over `CaptureRules`.

use fs_interfaces::module::{Actor, Ask, Caller, Context, RightsRules};
use fs_module_capture_service::{COMMAND_LIST, CaptureRules, device_owner};
use fs_rpc::READ_COMMAND;
use fs_types::Utc;

fn who(actor: Actor) -> Context {
    let caller = Caller::Connection {
        system_id: "1000".into(),
        system_name: None,
    };
    Context::from_connection(caller, actor, device_owner())
}

#[test]
fn a_person_reads_a_bot_gets_nothing_and_nobody_writes() {
    let rules = CaptureRules::new(device_owner());
    let may = |cx: &Context, command: &str| {
        rules
            .may(&Ask::new(cx, command, None, Utc::from_millis(0)))
            .is_allowed()
    };
    let (person, bot) = (who(Actor::Person), who(Actor::Bot));
    assert!(may(&person, READ_COMMAND) && may(&person, COMMAND_LIST));
    assert!(!may(&bot, READ_COMMAND) && !may(&bot, COMMAND_LIST));
    assert!(rules.hidden(&bot, "", "").is_some());
    for command in ["capture.shot", "capture.delete", "change.revert"] {
        assert!(!may(&person, command), "{command}");
    }
}
