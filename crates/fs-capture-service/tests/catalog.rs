//! The files of `catalog/` agree with the contract and with the code.
//!
//! Pattern: Contract test – the files are the declaration, `fs_interfaces`/`fs_module` the contract.

use fs_capture_service::{COMMAND_LIST, FORM_TILES, tile};
use fs_interfaces::forms::find_key;
use fs_module::{Access, CommandKind, declaration, read_commands};
use fs_module_capture::{Entry, Kind, UtcTime};
use serde_json::Value;

const COMMANDS: &str = include_str!("../../../catalog/commands.json");
const FORMS: &str = include_str!("../../../catalog/forms.json");

#[test]
fn the_form_agrees_with_forms_txt_and_with_the_records() {
    let forms: Value = serde_json::from_str(FORMS).unwrap();
    let f = &forms[0];
    let key = format!(
        "{}@{}",
        f["name"].as_str().unwrap(),
        f["version"].as_str().unwrap()
    );
    assert_eq!(key, FORM_TILES);
    let form = find_key(&key).unwrap();
    for (channel, _) in f["map"].as_object().unwrap() {
        assert!(form.channel(channel).is_some(), "`{channel}` is no channel");
    }
    for c in form.required() {
        assert!(
            f["map"].get(&c.name).is_some(),
            "`{}` is not mapped",
            c.name
        );
    }
    // every declared field is a value of a record, and no record has an undeclared one
    let record = tile(&Entry {
        nr: 1,
        time: UtcTime::from_unix(0),
        kind: Kind::Window,
        title: "t".into(),
        app_name: "a".into(),
        width: 1,
        height: 1,
        file: "0001.png".into(),
    });
    let mut sent: Vec<&str> = record.values.iter().map(|v| v.path.as_str()).collect();
    sent.sort_unstable();
    let mut declared: Vec<&str> = f["fields"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    declared.sort_unstable();
    assert_eq!(sent, declared);
}

#[test]
fn the_host_set_offers_reading_only() {
    let set = read_commands(COMMANDS, |_| CommandKind::Record).unwrap();
    assert_eq!(
        set.len(),
        1,
        "a new command needs the consent question answered first"
    );
    let raw: Value = serde_json::from_str(COMMANDS).unwrap();
    assert_eq!(raw["commands"][0]["capability"], COMMAND_LIST);
    assert!(set.iter().all(|c| c.access == Some(Access::Read)));
}

#[test]
fn the_list_is_declared_for_people_only_and_reaches_apply() {
    let set = read_commands(COMMANDS, |_| CommandKind::Record).unwrap();
    let declared = declaration(&set).unwrap();
    let list = declared.get(COMMAND_LIST).unwrap();
    assert_eq!(
        (list.kind.as_str(), list.activity.as_str()),
        ("Capture", "View")
    );
    assert!(list.human_only);
    assert_eq!(list.reads, None, "a read word never reaches `apply`");
}
