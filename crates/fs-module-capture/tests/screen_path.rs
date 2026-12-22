//! The optional screen path of a picture: written to the list, read back, set afterwards,
//! and the older list (without the column) is still read.
use fs_module_capture::{
    format_index, parse_index, CaptureSource, Entry, ErrorCode, FakeSource, FullScreenConsent,
    Kind, ScreenPath, Session,
};

fn entry(path: Option<ScreenPath>) -> Entry {
    Entry {
        nr: 1,
        time: fs_kernel_types::Utc::from_millis(0),
        kind: Kind::Window,
        title: "About".into(),
        app_name: "app".into(),
        width: 2,
        height: 3,
        file: "0001.png".into(),
        path,
    }
}

#[test]
fn a_path_is_written_to_the_list_and_read_back() {
    let with = entry(Some(ScreenPath::parse("Help > About").unwrap()));
    let text = format_index(&[
        with.clone(),
        Entry {
            nr: 2,
            ..entry(None)
        },
    ])
    .unwrap();
    let back = parse_index(&text).unwrap();
    assert_eq!(back[0], with);
    assert_eq!(back[1].path, None);
}

#[test]
fn a_list_from_before_the_path_column_is_still_read() {
    let old = "nr\ttime_utc\tkind\ttitle\tapp\twidth\theight\tfile\n1\t1970-01-01T00:00:00Z\twindow\tAbout\tapp\t2\t3\t0001.png\n";
    let back = parse_index(old).unwrap();
    assert_eq!(back.len(), 1);
    assert_eq!(back[0].path, None);
}

#[test]
fn a_damaged_path_in_the_list_is_an_error() {
    let text = "nr\ttime_utc\tkind\ttitle\tapp\twidth\theight\tfile\tpath\n1\t1970-01-01T00:00:00Z\twindow\tAbout\tapp\t2\t3\t0001.png\tHelp >  > About\n";
    assert_eq!(parse_index(text).unwrap_err().code(), ErrorCode::BadIndex);
}

#[test]
fn the_path_can_be_set_and_taken_away_after_the_capture() {
    let dir = std::env::temp_dir().join(format!("fs-module-capture-path-{}", std::process::id()));
    let source = FakeSource::standard();
    let mut session = Session::open(&dir).unwrap();
    let screen = source.primary_screen().unwrap();
    let nr = session
        .add_screen(&source, screen.id, FullScreenConsent::Confirmed)
        .unwrap()
        .nr;
    assert_eq!(session.entries()[0].path, None);

    let set = session
        .set_path(nr, Some(ScreenPath::parse("Menu > File > Open").unwrap()))
        .unwrap();
    assert_eq!(set.path.unwrap().written(), "Menu > File > Open");
    // survives a reopen of the folder
    let again = Session::open(&dir).unwrap();
    assert_eq!(
        again.entries()[0].path.as_ref().unwrap().steps(),
        ["Menu", "File", "Open"]
    );

    session.set_path(nr, None).unwrap();
    assert_eq!(Session::open(&dir).unwrap().entries()[0].path, None);
    assert_eq!(
        session.set_path(99, None).unwrap_err().code(),
        ErrorCode::UnknownCapture
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_instant_a_list_cannot_hold_is_refused_at_the_write_and_the_list_on_disk_still_reads() {
    let good = entry(None);
    let on_disk = format_index(std::slice::from_ref(&good)).unwrap();
    let bad = Entry {
        nr: 2,
        // year 10000: no calendar year 0-9999 shows it
        time: fs_kernel_types::Utc::from_millis(253_402_300_800_000),
        ..entry(None)
    };
    let refused = format_index(&[good.clone(), bad]).unwrap_err();
    assert_eq!(refused.code(), ErrorCode::BadIndex);
    // nothing was written by the refusal: the text that was there reads as before
    assert_eq!(parse_index(&on_disk).unwrap(), vec![good]);
}
