//! Reading a capture folder (`Session::open_read`) leaves nothing behind.

use fs_module_capture::{FakeSource, Session, WindowId};

#[test]
fn reading_a_missing_folder_creates_nothing_and_lists_nothing() {
    let base = tempfile::tempdir().unwrap();
    let missing = base.path().join("not-there");
    let read = Session::open_read(&missing).unwrap();
    assert_eq!(read.entries().len(), 0);
    assert!(!missing.exists(), "a read must not create the folder");
}

#[test]
fn reading_an_existing_folder_lists_what_a_session_wrote() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = Session::open(dir.path()).unwrap();
    s.add_window(&FakeSource::standard(), WindowId(1)).unwrap();
    assert_eq!(s.entries().len(), 1);
    let read = Session::open_read(dir.path()).unwrap();
    assert_eq!(read.entries().len(), 1);
}

#[test]
fn a_list_larger_than_the_bound_is_refused_in_both_opens() {
    let dir = tempfile::tempdir().unwrap();
    let big = vec![b'a'; usize::try_from(fs_module_capture::INDEX_MAX_BYTES).unwrap() + 1];
    std::fs::write(dir.path().join(fs_module_capture::INDEX_FILE), big).unwrap();
    for opened in [Session::open_read(dir.path()), Session::open(dir.path())] {
        let error = opened.err().expect("an oversized list is refused");
        assert_eq!(error.code(), fs_module_capture::ErrorCode::BadIndex);
    }
}
