//! The module out of its start value (`build`, `CaptureMaker`): the owner comes ready, and what is missing makes no module.
//!
//! Pattern: Scenario test; counter-proof: no owner makes nothing on disk.

use fs_capture_service::{CaptureMaker, PROVIDER, build, device_owner, maker};
use fs_rpc::{Maker as _, OsUserIsPerson, Start};

#[tokio::test(flavor = "current_thread")]
async fn without_an_owner_nothing_is_made() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    let data = dir.path().join("capture");
    let made = CaptureMaker.make(Start::new(&data, OsUserIsPerson)).await;
    assert_eq!(made.err().unwrap().kind(), std::io::ErrorKind::NotFound);
    assert!(!data.exists());
}

#[test]
fn a_folder_that_cannot_be_made_makes_no_module() {
    let dir = tempfile::Builder::new().prefix("fs").tempdir().unwrap();
    let file = dir.path().join("file");
    std::fs::write(&file, b"x").unwrap();
    let start = Start::new(file.join("below"), OsUserIsPerson).with_owner(device_owner());
    assert!(build(&start).is_err());
}

#[test]
fn the_entry_point_names_the_module_and_what_it_needs() {
    let maker = maker();
    assert_eq!(maker.key(), PROVIDER);
    assert_eq!(maker.needs(), ["person"]);
}
