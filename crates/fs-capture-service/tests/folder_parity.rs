//! Pattern: Contract test – the capture folder of the library is the data folder that the service stack (`fs_rpc`) gives for the same program.

use fs_module_capture::default_folder;

#[test]
fn the_default_folder_is_the_data_folder_of_the_service_stack() {
    assert_eq!(
        default_folder(),
        fs_rpc::default_data_dir("modules/capture")
    );
}
