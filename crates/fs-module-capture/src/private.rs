//! Creating the files and folders of a session so that only the owner can read them (review K1).
//!
//! Pattern: Adapter – one signature over the creation flags of each system; on Windows the folder of the person is the protection.

use std::fs::{File, OpenOptions};
use std::io;
use std::path::Path;

/// Creates `path` and the folders above it that do not exist yet. Unix: new folders get mode 0700.
pub(crate) fn create_private_dir_all(path: &Path) -> io::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(path)
}

/// Creates a NEW file to write (an existing name is an error). Unix: mode 0600.
pub(crate) fn create_private_file(path: &Path) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)
}
