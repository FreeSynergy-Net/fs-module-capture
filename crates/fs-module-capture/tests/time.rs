//! The one instant of the module: `fs_kernel_types::Utc` in the list, `compact_stamp` in file names.
//!
//! Pattern: Specification test over the text forms of an instant.

use fs_kernel_types::Utc;
use fs_module_capture::compact_stamp;

#[test]
fn time_formats() {
    let text = |ms: i64| Utc::from_millis(ms).to_rfc3339();
    assert_eq!(text(0).as_deref(), Some("1970-01-01T00:00:00.000Z"));
    assert_eq!(
        text(1_795_428_900_000).as_deref(),
        Some("2026-11-23T10:15:00.000Z")
    );
    assert_eq!(
        text(951_782_400_000).as_deref(),
        Some("2000-02-29T00:00:00.000Z")
    );
    assert_eq!(
        compact_stamp(&Utc::from_millis(1_795_428_900_000)).as_deref(),
        Some("20261123T101500Z")
    );
    // an index written before keeps whole seconds: the instant of a line is read from both texts
    assert_eq!(
        Utc::parse("2026-11-23T10:15:00Z")
            .expect("whole seconds")
            .millis(),
        1_795_428_900_000
    );
    assert_eq!(
        Utc::parse("2026-11-23T10:15:00.000Z")
            .expect("millis")
            .millis(),
        1_795_428_900_000
    );
}
