//! Who may: only the owner as a person, and only to read.
//!
//! Pattern: Specification test over `CaptureRules`.

use fs_kernel_interfaces::decision::Decide as _;
use fs_kernel_interfaces::module::{
    Actor, Ask, Caller, Context, ModuleSeat, ProviderName, READ_COMMAND, RightsRules,
};
use fs_kernel_interfaces::object::{CheckedName as _, ProfileRef};
use fs_kernel_types::Utc;
use fs_module_capture_service::{COMMAND_LIST, CaptureRules, device_owner};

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
            .decide(&Ask::new(cx, command, None, Utc::from_millis(0)))
            .granted()
            .is_some()
    };
    let (person, bot) = (who(Actor::Person), who(Actor::Bot));
    assert!(may(&person, READ_COMMAND) && may(&person, COMMAND_LIST));
    assert!(!may(&bot, READ_COMMAND) && !may(&bot, COMMAND_LIST));
    assert!(rules.hidden(&bot, "", "").is_some());
    for command in ["capture.shot", "capture.delete", "change.revert"] {
        assert!(!may(&person, command), "{command}");
    }
}

/// Stricter than the old `actor == Person`: a person's connection that carries a RUN, or that is the SEAT of a module, is not "a person in
/// person" (`Context::in_person`) and reads nothing, though it is the owner's own connection.
#[test]
fn a_run_and_a_module_seat_on_the_owners_connection_read_nothing() {
    let rules = CaptureRules::new(device_owner());
    let may = |cx: &Context| {
        rules
            .decide(&Ask::new(cx, READ_COMMAND, None, Utc::from_millis(0)))
            .granted()
            .is_some()
    };
    assert!(may(&who(Actor::Person)), "the person in person reads");
    let run = who(Actor::Person).in_run(ProfileRef::named("test").expect("a name"));
    assert!(!may(&run), "a run on the owner's seat reads nothing");
    assert!(rules.hidden(&run, "", "").is_some());
    let seat = ModuleSeat::verified_by_door(ProviderName::parse("other").expect("a name"))
        .expect("a seat");
    let module = who(Actor::Person).as_module_seat(seat);
    assert!(!may(&module), "a module seat reads nothing");
    assert!(rules.hidden(&module, "", "").is_some());
}
