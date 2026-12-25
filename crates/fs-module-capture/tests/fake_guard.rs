//! The fake source exists only behind the feature `testing`, and a release build with it does not compile.
//! The guard is read from the source files, because a test cannot compile a release build of its own crate.

use std::path::Path;

fn read(relative: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)).unwrap()
}

/// The line that stands directly above the first line that starts with `line`.
fn line_above<'a>(text: &'a str, line: &str) -> &'a str {
    let lines: Vec<&str> = text.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.starts_with(line))
        .unwrap_or_else(|| panic!("no line `{line}`"));
    lines[at - 1]
}

#[test]
fn a_release_build_with_the_testing_feature_is_a_compile_error() {
    let lib = read("src/lib.rs");
    let guard = "#[cfg(all(feature = \"testing\", not(debug_assertions)))]";
    assert_eq!(line_above(&lib, "compile_error!"), guard);
}

#[test]
fn the_fake_is_not_compiled_without_the_feature() {
    let lib = read("src/lib.rs");
    let gate = "#[cfg(feature = \"testing\")]";
    assert_eq!(line_above(&lib, "mod fake;"), gate);
    assert_eq!(line_above(&lib, "pub use fake::FakeSource;"), gate);
    let consent = read("src/consent.rs");
    assert_eq!(line_above(&consent, "    Fake,"), format!("    {gate}"));
}

#[test]
fn testing_is_a_feature_and_not_a_default() {
    let manifest = read("Cargo.toml");
    assert!(manifest.contains("\ntesting = []\n"));
    let default = manifest
        .lines()
        .find(|l| l.starts_with("default"))
        .expect("a default line");
    assert!(!default.contains("testing"), "{default}");
}
