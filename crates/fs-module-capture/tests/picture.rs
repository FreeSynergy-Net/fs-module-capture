//! What `Session::picture` refuses although the list names the file: too large, a link, a pipe.
//!
//! Pattern: Specification test over `Session::picture`.

use std::fs;
use std::path::Path;

use fs_module_capture::{ErrorCode, Image, Kind, Session, MAX_PICTURE_BYTES};

fn one_capture(dir: &Path) -> (Session, String) {
    let mut session = Session::open(dir).unwrap();
    let image = Image::new(1, 1, vec![0, 0, 0, 255]).unwrap();
    let entry = session
        .add_image(Kind::Window, "Editor", "ed", &image)
        .unwrap();
    (session, entry.file)
}

fn refused(session: &Session, file: &str) -> bool {
    session
        .picture(file)
        .is_err_and(|e| e.code() == ErrorCode::UnknownCapture)
}

#[test]
fn a_picture_over_the_limit_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let (session, file) = one_capture(dir.path());
    let picture = fs::OpenOptions::new()
        .write(true)
        .open(dir.path().join(&file))
        .unwrap();
    picture.set_len(MAX_PICTURE_BYTES).unwrap();
    assert_eq!(
        session.picture(&file).unwrap().len() as u64,
        MAX_PICTURE_BYTES
    );
    picture.set_len(MAX_PICTURE_BYTES + 1).unwrap();
    assert!(refused(&session, &file));
}

#[cfg(unix)]
#[test]
fn a_link_or_a_pipe_under_a_listed_name_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let captures = dir.path().join("captures");
    let (session, file) = one_capture(&captures);
    let path = captures.join(&file);
    // the target is a good picture inside the same folder: only the link is wrong
    fs::rename(&path, captures.join("kept.png")).unwrap();
    std::os::unix::fs::symlink("kept.png", &path).unwrap();
    assert!(refused(&session, &file));
    // a pipe must be refused at once, not waited for
    fs::remove_file(&path).unwrap();
    let made = std::process::Command::new("mkfifo")
        .arg(&path)
        .status()
        .unwrap();
    assert!(made.success());
    assert!(refused(&session, &file));
}
