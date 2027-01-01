//! The real call to the desktop's screenshot program `spectacle` (feature `spectacle`, Unix): the active window, in the background, after a delay.
//!
//! Pattern: Adapter – a child process behind the [`ActiveWindowRun`] seam. Arguments are separate strings (no shell) and are a fixed list plus the delay and
//! ONE output path: no label, title or screen path of the person reaches a command line. The output file is created by us first (new file, mode 0600) inside the folder
//! the caller names and removed after the read, also on a failure (a guard type). Local only; no network.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::active_window::{ActiveWindowRun, Delay};
use crate::error::{CaptureError, ErrorCode, Result};
use crate::image::Image;
use crate::png_read::read_png;

/// How long the program may take after the delay has passed.
const EXTRA_WAIT: Duration = Duration::from_secs(15);

/// `spectacle` as an [`ActiveWindowRun`].
#[derive(Debug, Clone)]
pub struct SpectacleRun {
    /// The absolute path of the program, found once when the run is made; `None` = not there, so the way is not offered.
    program: Option<PathBuf>,
    work: PathBuf,
}

fn backend(why: impl std::fmt::Display) -> CaptureError {
    CaptureError::new(ErrorCode::Backend, why.to_string())
}

impl SpectacleRun {
    /// The program `spectacle` found on `PATH`; its temporary folder is made inside `work` (the session folder).
    #[must_use]
    pub fn new(work: impl Into<PathBuf>) -> Self {
        Self::with_program("spectacle", work)
    }

    /// Another program name or path (a test stands in for the real program).
    #[must_use]
    pub fn with_program(program: impl Into<PathBuf>, work: impl Into<PathBuf>) -> Self {
        SpectacleRun {
            program: find(&program.into()),
            work: work.into(),
        }
    }
}

/// The absolute path of `program` (an executable file), given by path or found on `PATH`.
fn find(program: &Path) -> Option<PathBuf> {
    use std::os::unix::fs::PermissionsExt;
    let executable = |p: &Path| {
        p.metadata()
            .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    };
    if program.components().count() > 1 {
        return executable(program).then(|| program.to_path_buf());
    }
    std::env::var_os("PATH").and_then(|paths| {
        std::env::split_paths(&paths)
            .map(|d| d.join(program))
            .find(|p| p.is_absolute() && executable(p))
    })
}

/// The one output file of a run: created by us (new file, mode 0600, so the mode is ours and not the program's umask), removed on every exit path.
struct OutFile(PathBuf);

impl OutFile {
    fn create(work: &Path) -> Result<Self> {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(backend)?
            .as_nanos();
        let path = work.join(format!(".spectacle-{}-{nanos}.png", std::process::id()));
        crate::private::create_private_file(&path).map_err(backend)?;
        Ok(OutFile(path))
    }
}

impl Drop for OutFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

impl SpectacleRun {
    fn run_into(program: &Path, delay: Delay, file: &Path) -> Result<()> {
        let mut child = Command::new(program)
            .args(["-b", "-n", "-a", "-d"])
            .arg(delay.millis().to_string())
            .arg("-o")
            .arg(file)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| backend(format!("the screenshot program did not start: {e}")))?;
        let limit = Instant::now() + Duration::from_millis(u64::from(delay.millis())) + EXTRA_WAIT;
        loop {
            match child.try_wait().map_err(backend)? {
                Some(status) if status.success() => return Ok(()),
                Some(status) => {
                    return Err(backend(format!(
                        "the screenshot program ended with {status}"
                    )))
                }
                None if Instant::now() >= limit => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(backend("the screenshot program took too long"));
                }
                None => std::thread::sleep(Duration::from_millis(100)),
            }
        }
    }
}

impl ActiveWindowRun for SpectacleRun {
    fn available(&self) -> bool {
        self.program.is_some()
    }

    fn take(&self, delay: Delay) -> Result<Image> {
        let program = self
            .program
            .as_deref()
            .ok_or_else(|| backend("the screenshot program is not there"))?;
        let out = OutFile::create(&self.work)?;
        Self::run_into(program, delay, &out.0)?;
        read_png(&out.0).map_err(|e| backend(format!("no picture was written: {e}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encode_png;
    use std::fmt::Write;
    use std::os::unix::fs::PermissionsExt;

    /// A stand-in program: a shell script that writes the PNG `data` to the path after `-o` and records its arguments.
    fn stand_in(dir: &Path, png: Option<&[u8]>, exit: i32) -> PathBuf {
        let script = dir.join("fake-spectacle");
        let mut body = String::from("#!/bin/sh\nprintf '%s\\n' \"$@\" > \"$0.args\"\nout=\"\"\nwhile [ $# -gt 0 ]; do [ \"$1\" = -o ] && out=\"$2\"; shift; done\n");
        if let Some(data) = png {
            let copy = dir.join("fixture.png");
            std::fs::write(&copy, data).unwrap();
            let _ = writeln!(body, "cp '{}' \"$out\"", copy.display());
        }
        let _ = writeln!(body, "exit {exit}");
        std::fs::write(&script, body).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        script
    }

    /// A folder under the build's own target folder (the folder of the test program), never `/tmp`.
    fn temp() -> tempfile::TempDir {
        let exe = std::env::current_exe().unwrap();
        tempfile::tempdir_in(exe.parent().unwrap()).unwrap()
    }

    #[test]
    fn a_picture_is_read_the_command_line_is_fixed_and_nothing_is_left() {
        let t = temp();
        let d = t.path().to_path_buf();
        let png = encode_png(&Image::solid(3, 2, [9, 8, 7, 255]).unwrap()).unwrap();
        let program = stand_in(&d, Some(&png), 0);
        let work = d.join("session");
        std::fs::create_dir_all(&work).unwrap();
        let run = SpectacleRun::with_program(&program, &work);
        assert!(run.available());
        let image = run.take(Delay::from_millis(0).unwrap()).unwrap();
        assert_eq!((image.width(), image.height()), (3, 2));
        let args = std::fs::read_to_string(format!("{}.args", program.display())).unwrap();
        let lines: Vec<&str> = args.lines().collect();
        assert_eq!(&lines[..5], ["-b", "-n", "-a", "-d", "0"]);
        assert_eq!(lines[5], "-o");
        assert_eq!(lines.len(), 7, "fixed flags and ONE path, no person text");
        assert!(
            lines[6].starts_with(work.to_str().unwrap()),
            "the one path is inside the session folder"
        );
        assert_eq!(
            std::fs::read_dir(&work).unwrap().count(),
            0,
            "the temporary folder is gone"
        );
    }

    #[test]
    fn a_failed_program_or_no_picture_is_a_backend_error_and_nothing_is_left() {
        let t = temp();
        let d = t.path().to_path_buf();
        let work = d.join("session");
        std::fs::create_dir_all(&work).unwrap();
        for (png, exit) in [(None, 1), (None, 0)] {
            let program = stand_in(&d, png, exit);
            let err = SpectacleRun::with_program(&program, &work)
                .take(Delay::from_millis(0).unwrap())
                .unwrap_err();
            assert_eq!(err.code(), ErrorCode::Backend);
            assert_eq!(std::fs::read_dir(&work).unwrap().count(), 0);
        }
    }

    #[test]
    fn a_missing_program_is_not_available_and_does_not_start() {
        let t = temp();
        let d = t.path().to_path_buf();
        let run = SpectacleRun::with_program("/nonexistent/spectacle", &d);
        assert!(!run.available());
        assert_eq!(
            run.take(Delay::from_millis(0).unwrap()).unwrap_err().code(),
            ErrorCode::Backend
        );
    }
}
