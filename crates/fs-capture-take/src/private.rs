//! Opening the session folder only when it is private to this person.
//!
//! Pattern: Guard (the pictures of other programs are sensitive; an existing folder that other users can reach is refused, a new one is made private by the library).

use std::path::Path;

use fs_module_capture::{CaptureError, Session};

/// Opens the session folder. Unix: an EXISTING folder with any right for group or others is refused (`chmod 700 <folder>` makes it private).
/// Windows: the folder of the person is the protection (card: a user-only access list like the service).
pub fn open(dir: &Path) -> Result<Session, CaptureError> {
    #[cfg(unix)]
    {
        use fs_module_capture::ErrorCode;
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = std::fs::metadata(dir) {
            let mode = meta.permissions().mode() & 0o777;
            if mode & 0o077 != 0 {
                return Err(CaptureError::new(
                    ErrorCode::Io,
                    format!(
                        "{}: the folder is open to other users (mode {mode:o}); make it private first: chmod 700",
                        dir.display()
                    ),
                ));
            }
        }
    }
    Session::open(dir)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn with_mode(mode: u32) -> tempfile::TempDir {
        let t = tempfile::tempdir().unwrap();
        std::fs::set_permissions(t.path(), std::fs::Permissions::from_mode(mode)).unwrap();
        t
    }

    #[test]
    fn a_folder_open_to_others_is_refused() {
        let t = with_mode(0o755);
        let e = open(t.path()).err().expect("refused");
        assert!(
            e.message().contains("open to other users"),
            "{}",
            e.message()
        );
    }

    #[test]
    fn a_private_folder_and_a_new_folder_open() {
        let t = with_mode(0o700);
        assert!(open(t.path()).is_ok());
        let new = t.path().join("fresh");
        assert!(open(&new).is_ok());
        let mode = std::fs::metadata(&new).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o700);
    }
}
