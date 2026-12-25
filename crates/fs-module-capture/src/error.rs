//! Error type with stable codes.
//!
//! Pattern: Value Object – an error is an immutable stable code plus a message.

use std::fmt;

/// Stable error codes. `as_str` gives the code printed by tools.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorCode {
    /// The backend (screen source) failed or is not available here.
    Backend,
    /// No screen with that id.
    UnknownScreen,
    /// No window with that id or title.
    UnknownWindow,
    /// More than one window matches the title.
    AmbiguousWindow,
    /// No primary screen reported by the source.
    NoPrimaryScreen,
    /// The window is minimized and cannot be captured.
    WindowMinimized,
    /// No capture with that number in the session.
    UnknownCapture,
    /// The folder or file could not be read or written.
    Io,
    /// The target file already exists; nothing is overwritten.
    AlreadyExists,
    /// The image data is inconsistent (size does not match pixels).
    BadImage,
    /// PNG encoding failed.
    Png,
    /// ZIP writing failed.
    Zip,
    /// The capture list (`index.tsv`) is damaged.
    BadIndex,
    /// No way to take a picture works here, or the way cannot take this kind of thing.
    NoShotWay,
    /// A whole screen was requested without explicit consent (see `FullScreenConsent`).
    FullScreenNotConfirmed,
    /// The written screen path is empty or broken (see `ScreenPath`).
    BadScreenPath,
    /// A redaction name is not in the catalog (the picture is not taken without it).
    UnknownRedaction,
    /// The shipped redaction data is damaged.
    BadRedactionData,
    /// The setting `refuse-takes-without-os-consent` is on and the way has no consent of the operating system.
    NoOsConsent,
}

impl ErrorCode {
    /// Stable text code, for example `E_UNKNOWN_SCREEN`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            ErrorCode::Backend => "E_BACKEND",
            ErrorCode::UnknownScreen => "E_UNKNOWN_SCREEN",
            ErrorCode::UnknownWindow => "E_UNKNOWN_WINDOW",
            ErrorCode::AmbiguousWindow => "E_AMBIGUOUS_WINDOW",
            ErrorCode::NoPrimaryScreen => "E_NO_PRIMARY_SCREEN",
            ErrorCode::WindowMinimized => "E_WINDOW_MINIMIZED",
            ErrorCode::UnknownCapture => "E_UNKNOWN_CAPTURE",
            ErrorCode::Io => "E_IO",
            ErrorCode::AlreadyExists => "E_ALREADY_EXISTS",
            ErrorCode::BadImage => "E_BAD_IMAGE",
            ErrorCode::Png => "E_PNG",
            ErrorCode::Zip => "E_ZIP",
            ErrorCode::BadIndex => "E_BAD_INDEX",
            ErrorCode::NoShotWay => "E_NO_SHOT_WAY",
            ErrorCode::FullScreenNotConfirmed => "E_FULL_SCREEN_NOT_CONFIRMED",
            ErrorCode::BadScreenPath => "E_BAD_SCREEN_PATH",
            ErrorCode::UnknownRedaction => "E_UNKNOWN_REDACTION",
            ErrorCode::BadRedactionData => "E_BAD_REDACTION_DATA",
            ErrorCode::NoOsConsent => "E_NO_OS_CONSENT",
        }
    }
}

/// The one error type of this crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureError {
    code: ErrorCode,
    message: String,
}

impl CaptureError {
    /// Creates an error with a code and a human readable message.
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        CaptureError {
            code,
            message: message.into(),
        }
    }

    /// The stable code.
    #[must_use]
    pub fn code(&self) -> ErrorCode {
        self.code
    }

    /// The message (English, for people).
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for CaptureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code.as_str(), self.message)
    }
}

impl std::error::Error for CaptureError {}

impl From<std::io::Error> for CaptureError {
    fn from(e: std::io::Error) -> Self {
        let code = if e.kind() == std::io::ErrorKind::AlreadyExists {
            ErrorCode::AlreadyExists
        } else {
            ErrorCode::Io
        };
        CaptureError::new(code, e.to_string())
    }
}

/// Result alias of this crate.
pub type Result<T> = std::result::Result<T, CaptureError>;

/// Backend error of the window list. On Linux the usual cause is a session without an EWMH window
/// manager or a pure Wayland session (windows are listed through X11); the message says so.
#[cfg_attr(not(feature = "xcap"), allow(dead_code))]
pub(crate) fn window_list_error(message: String) -> CaptureError {
    let message = if message.contains("_NET_CLIENT_LIST") {
        format!("{message} (no window manager that lists windows, or a pure Wayland session without X11)")
    } else {
        message
    };
    CaptureError::new(ErrorCode::Backend, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_list_hint_only_for_missing_window_manager() {
        let e = window_list_error("_NET_CLIENT_LIST_STACKING not supported".into());
        assert_eq!(e.code(), ErrorCode::Backend);
        assert!(e.message().contains("no window manager"));
        let e = window_list_error("connection refused".into());
        assert_eq!(e.message(), "connection refused");
    }
}
