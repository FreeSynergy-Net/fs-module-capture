//! The port of a take hands out pixels and never writes: no path, no file, no stream.
//! One test in this file, so no other test of this process writes in the folders watched here.

use fs_module_capture::{
    CaptureSource, FakeSource, FullScreenConsent, Image, Result, ScreenId, ScreenPermit, WindowId,
};

// The signatures are the proof of "pixels, not a path": these lines stop compiling when a take returns anything else.
const _: fn(&FakeSource, ScreenId, &ScreenPermit) -> Result<Image> =
    <FakeSource as CaptureSource>::capture_screen;
const _: fn(&FakeSource, WindowId) -> Result<Image> = <FakeSource as CaptureSource>::capture_window;

fn names(dir: &std::path::Path) -> Vec<std::ffi::OsString> {
    let mut names: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    names.sort();
    names
}

#[test]
fn a_take_creates_no_file_in_the_working_directory_or_the_temp_directory() {
    let work = tempfile::tempdir().unwrap();
    let temp = tempfile::tempdir().unwrap();
    std::env::set_current_dir(work.path()).unwrap();
    for name in ["TMPDIR", "TMP", "TEMP"] {
        std::env::set_var(name, temp.path());
    }
    assert_eq!(std::env::temp_dir(), temp.path());

    let source = FakeSource::standard();
    let permit = FullScreenConsent::Confirmed.require().unwrap();
    let screen = source.capture_screen(ScreenId(1), &permit).unwrap();
    let window = source.capture_window(WindowId(1)).unwrap();
    assert_eq!((screen.width(), screen.height()), (8, 6));
    assert_eq!((window.width(), window.height()), (5, 4));

    assert!(
        names(work.path()).is_empty(),
        "the working directory stays empty"
    );
    assert!(
        names(temp.path()).is_empty(),
        "the temp directory stays empty"
    );
}
