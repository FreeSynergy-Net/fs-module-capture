//! Pattern: Contract test – the capture folder of this library is the data folder that the service stack (`fs_rpc`) gives for the same program.

use fs_module_capture::{default_folder, folder_from};

#[test]
fn the_default_folder_is_the_data_folder_of_the_service_stack() {
    assert_eq!(
        default_folder(),
        fs_rpc::default_data_dir("modules/capture")
    );
}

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
