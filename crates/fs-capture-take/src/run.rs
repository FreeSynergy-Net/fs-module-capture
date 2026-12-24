//! Executes a command against a source; writes to the given output (testable).
//!
//! Pattern: Command – executes one parsed command against a source.

use std::io::Write;

use fs_module_capture::{
    CaptureError, CaptureSource, ErrorCode, ScreenId, ScreenPath, WindowId, FULL_SCREEN_WARNING,
};

use crate::args::{Command, Invocation, Target};

#[allow(clippy::needless_pass_by_value)] // used as a `map_err` function
fn io(e: std::io::Error) -> CaptureError {
    CaptureError::new(ErrorCode::Io, e.to_string())
}

fn whole_screen(command: &Command) -> bool {
    matches!(command, Command::Shot(Target::Primary | Target::Screen(_)))
}

/// Refuses a whole screen without consent. Asked before a backend, a folder or a screen is touched.
pub fn consent(inv: &Invocation) -> Result<(), CaptureError> {
    if whole_screen(&inv.command) {
        inv.full_screen.require()?;
    }
    Ok(())
}

/// Runs one command. Output goes to `out`, warnings to `warn`; errors are returned.
pub fn run(
    inv: &Invocation,
    source: &dyn CaptureSource,
    out: &mut dyn Write,
    warn: &mut dyn Write,
) -> Result<(), CaptureError> {
    match &inv.command {
        Command::Help => out.write_all(crate::args::HELP.as_bytes()).map_err(io),
        Command::Version => {
            writeln!(out, "fs-tool-capture {}", env!("CARGO_PKG_VERSION")).map_err(io)
        }
        Command::Screens => {
            for s in source.screens()? {
                let p = if s.primary { "primary" } else { "-" };
                writeln!(
                    out,
                    "{}\t{}\t{}x{}\tscale {:.2}\t{}",
                    s.id.0, s.name, s.width, s.height, s.scale, p
                )
                .map_err(io)?;
            }
            Ok(())
        }
        Command::Windows => {
            for w in source.windows()? {
                let m = if w.minimized { "minimized" } else { "-" };
                writeln!(
                    out,
                    "{}\t{}\t{}\t{}x{}\t{}",
                    w.id.0, w.title, w.app_name, w.width, w.height, m
                )
                .map_err(io)?;
            }
            Ok(())
        }
        Command::Shot(target) => {
            // Refuse before anything else is looked up or opened.
            consent(inv)?;
            if whole_screen(&inv.command) {
                writeln!(warn, "warning: {FULL_SCREEN_WARNING}").map_err(io)?;
            }
            let mut session = crate::private::open(&inv.dir)?;
            let consent = inv.full_screen;
            let entry = match target {
                Target::Primary => {
                    session.add_screen(source, source.primary_screen()?.id, consent)?
                }
                Target::Screen(id) => session.add_screen(source, ScreenId(*id), consent)?,
                Target::Window(id) => session.add_window(source, WindowId(*id))?,
                Target::Title(t) => session.add_window(source, source.window_by_title(t)?.id)?,
            };
            let entry = match &inv.path {
                Some(path) => session.set_path(entry.nr, Some(path.clone()))?,
                None => entry,
            };
            writeln!(out, "{}\t{}", entry.nr, entry.file).map_err(io)
        }
        Command::List => {
            let session = crate::private::open(&inv.dir)?;
            for e in session.entries() {
                writeln!(
                    out,
                    "{}\t{}\t{}\t{}\t{}\t{}x{}\t{}",
                    e.nr,
                    e.time.to_rfc3339().unwrap_or_else(|| "-".to_owned()),
                    e.kind.as_str(),
                    e.title,
                    e.app_name,
                    e.width,
                    e.height,
                    e.path
                        .as_ref()
                        .map_or_else(|| "-".to_owned(), ScreenPath::written)
                )
                .map_err(io)?;
            }
            Ok(())
        }
        Command::Delete(nr) => {
            let mut session = crate::private::open(&inv.dir)?;
            let e = session.remove(*nr)?;
            writeln!(out, "deleted {}\t{}", e.nr, e.file).map_err(io)
        }
        Command::Zip(file) => {
            crate::private::open(&inv.dir)?.bundle(file)?;
            writeln!(out, "wrote {}", file.display()).map_err(io)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fs_module_capture::{FakeSource, FullScreenConsent};
    use std::path::PathBuf;

    fn go_with(
        command: Command,
        dir: &std::path::Path,
        full_screen: FullScreenConsent,
    ) -> Result<(String, String), CaptureError> {
        let inv = Invocation {
            command,
            dir: PathBuf::from(dir),
            full_screen,
            path: None,
        };
        let (mut out, mut warn) = (Vec::new(), Vec::new());
        run(&inv, &FakeSource::standard(), &mut out, &mut warn)?;
        Ok((
            String::from_utf8_lossy(&out).into_owned(),
            String::from_utf8_lossy(&warn).into_owned(),
        ))
    }

    /// With consent (the old tests are about the flow, not the guard).
    fn go(command: Command, dir: &std::path::Path) -> Result<String, CaptureError> {
        go_with(command, dir, FullScreenConsent::Confirmed).map(|(o, _)| o)
    }

    #[test]
    fn whole_screen_needs_the_flag() {
        let d = tempfile::tempdir().unwrap();
        let s = d.path().join("session");
        for t in [Target::Primary, Target::Screen(2)] {
            let e = go_with(Command::Shot(t), &s, FullScreenConsent::Denied).unwrap_err();
            assert_eq!(e.code(), ErrorCode::FullScreenNotConfirmed);
        }
        assert!(!s.exists(), "nothing is created when refused");
        let (out, warn) = go_with(
            Command::Shot(Target::Primary),
            &s,
            FullScreenConsent::Confirmed,
        )
        .unwrap();
        assert!(out.starts_with("1\t"));
        assert!(warn.contains("whole screen") && warn.contains("Bildschirm"));
    }

    #[test]
    fn window_needs_no_flag_and_gives_no_warning() {
        let d = tempfile::tempdir().unwrap();
        let s = d.path().join("session");
        let (out, warn) = go_with(
            Command::Shot(Target::Title("todo".into())),
            &s,
            FullScreenConsent::Denied,
        )
        .unwrap();
        assert!(out.starts_with("1\t"));
        assert_eq!(warn, "");
    }

    #[test]
    fn shot_list_delete_zip_flow() {
        let d = tempfile::tempdir().unwrap();
        let s = d.path().join("session");
        assert!(go(Command::Screens, &s).unwrap().contains("primary"));
        go(Command::Shot(Target::Primary), &s).unwrap();
        go(Command::Shot(Target::Title("todo".into())), &s).unwrap();
        assert_eq!(go(Command::List, &s).unwrap().lines().count(), 2);
        go(Command::Delete(1), &s).unwrap();
        let zip = d.path().join("out.zip");
        go(Command::Zip(zip.clone()), &s).unwrap();
        assert!(zip.is_file());
        let err = go(Command::Zip(zip), &s).unwrap_err();
        assert_eq!(err.code(), ErrorCode::AlreadyExists);
    }

    #[test]
    fn path_is_stored_and_listed() {
        let d = tempfile::tempdir().unwrap();
        let s = d.path().join("session");
        let inv = |path| Invocation {
            command: Command::Shot(Target::Title("todo".into())),
            dir: s.clone(),
            full_screen: FullScreenConsent::Denied,
            path,
        };
        let (mut out, mut warn) = (Vec::new(), Vec::new());
        let with = Some(ScreenPath::parse("Help > About").unwrap());
        run(&inv(with), &FakeSource::standard(), &mut out, &mut warn).unwrap();
        run(&inv(None), &FakeSource::standard(), &mut out, &mut warn).unwrap();
        let list = go(Command::List, &s).unwrap();
        let rows: Vec<&str> = list.lines().collect();
        assert!(rows[0].ends_with("\tHelp > About"), "{list}");
        assert!(rows[1].ends_with("\t-"), "{list}");
    }

    #[test]
    fn errors_carry_codes() {
        let d = tempfile::tempdir().unwrap();
        let s = d.path().join("session");
        let c = |t| go(Command::Shot(t), &s).unwrap_err().code();
        assert_eq!(c(Target::Screen(99)), ErrorCode::UnknownScreen);
        assert_eq!(c(Target::Window(99)), ErrorCode::UnknownWindow);
        assert_eq!(c(Target::Window(3)), ErrorCode::WindowMinimized);
        assert_eq!(
            c(Target::Title("notepad".into())),
            ErrorCode::AmbiguousWindow
        );
        assert_eq!(
            go(Command::Delete(5), &s).unwrap_err().code(),
            ErrorCode::UnknownCapture
        );
    }
}
