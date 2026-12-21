//! Where the pictures of a person live when nobody says otherwise: the ONE definition for the tool and the service.
//!
//! Pattern: Value Object – a path worked out once at the outer edge from the environment, the same rule that `fs_rpc::default_data_dir`
//! gives for the program `modules/capture` (a test with `fs-rpc` as a dev-dependency keeps the two equal on every platform).

use std::path::PathBuf;

/// The program name the folder is made for, below the data folder of the person.
const PROGRAM: &str = "modules/capture";

/// The capture folder of this person: `$XDG_DATA_HOME/freesynergy/modules/capture`, else `$HOME/.local/share/freesynergy/modules/capture`
/// (Unix); `%LOCALAPPDATA%\FreeSynergy\modules\capture` (Windows). `None` when the environment names no data folder.
#[must_use]
pub fn default_folder() -> Option<PathBuf> {
    folder_from(|name| std::env::var_os(name).filter(|v| !v.is_empty()))
}

/// [`default_folder`] over the caller's look-up of environment variables (tests).
#[must_use]
pub fn folder_from(var: impl Fn(&str) -> Option<std::ffi::OsString>) -> Option<PathBuf> {
    #[cfg(windows)]
    {
        Some(
            PathBuf::from(var("LOCALAPPDATA")?)
                .join("FreeSynergy")
                .join(PROGRAM),
        )
    }
    #[cfg(not(windows))]
    {
        let base = var("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| var("HOME").map(|h| PathBuf::from(h).join(".local/share")))?;
        Some(base.join("freesynergy").join(PROGRAM))
    }
}
