//! Pattern: Contract test – the rule of the capture folder (the parity with the service stack is tested in the service crate, which carries `fs_rpc`).

use fs_module_capture::folder_from;

#[test]
fn a_look_up_without_a_data_folder_gives_none() {
    assert_eq!(folder_from(|_| None), None);
}

#[cfg(not(windows))]
#[test]
fn the_data_home_wins_over_the_home_folder() {
    let var = |name: &str| match name {
        "XDG_DATA_HOME" => Some("/data".into()),
        "HOME" => Some("/home/x".into()),
        _ => None,
    };
    assert_eq!(
        folder_from(var).as_deref(),
        Some(std::path::Path::new("/data/freesynergy/modules/capture"))
    );
}
