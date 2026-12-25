//! Consent for capturing a whole screen.
//!
//! Pattern: Capability object - only [`FullScreenConsent::require`] can hand out a [`ScreenPermit`],
//! and `CaptureSource::capture_screen` needs one, so a whole-screen picture cannot be taken without
//! passing the check. Deviation: the consent itself ([`FullScreenConsent`]) is a plain value object
//! (an enum anyone can write as `Confirmed`); it records the explicit act of the person (CLI:
//! `--full-screen`), it is not a secret. The guard stops accidents (a default, a forgotten flag),
//! not a caller that deliberately writes `Confirmed`.
//! Reason: a whole screen shows the contents of all programs, not only the one asked for.

use crate::error::{CaptureError, ErrorCode, Result};
use crate::image::Image;

/// The warning to show whenever a whole screen is captured with consent.
pub const FULL_SCREEN_WARNING: &str =
    "The whole screen is captured; contents of other programs may be in the picture. / Der ganze Bildschirm wird aufgenommen; Inhalte anderer Programme koennen im Bild sein.";

/// Explicit consent to capture a whole screen. Window captures need none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FullScreenConsent {
    /// No consent given (the default): whole-screen captures are refused.
    #[default]
    Denied,
    /// The person asked for a whole screen explicitly (CLI: `--full-screen`).
    Confirmed,
}

/// Proof that the consent was checked. It has a private field, so it cannot be built outside this
/// module; `CaptureSource::capture_screen` takes it.
///
/// ```compile_fail
/// // Cannot be built by hand: the field is private.
/// let _ = fs_module_capture::ScreenPermit { _private: () };
/// ```
#[derive(Debug)]
pub struct ScreenPermit {
    _private: (),
}

impl FullScreenConsent {
    /// The permit with consent, otherwise `E_FULL_SCREEN_NOT_CONFIRMED` saying why and how to avoid it.
    ///
    /// # Errors
    ///
    /// `E_FULL_SCREEN_NOT_CONFIRMED` when the consent is not `Confirmed`.
    pub fn require(self) -> Result<ScreenPermit> {
        match self {
            FullScreenConsent::Confirmed => Ok(ScreenPermit { _private: () }),
            FullScreenConsent::Denied => Err(CaptureError::new(
                ErrorCode::FullScreenNotConfirmed,
                "a whole screen shows the contents of all programs (your private data may be in \
                 the picture); capture one window instead (`shot --window <id>` or `shot --title \
                 <text>`) or confirm explicitly with `--full-screen`",
            )),
        }
    }
}

/// What kind of consent a take really had. Read from the way or source that took the picture, never from a claim.
///
/// Against the same operating-system user the consent of this module protects nothing; only the operating system's own
/// dialog is a real consent, and on X11 there is none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConsentKind {
    /// The operating system asked the person itself (the Wayland portal dialog).
    OsDialog,
    /// Nobody asked: the pixels were read straight from the screen (X11, or a plain screen reader).
    None,
    /// A fixed test picture; no screen was read. Only exists with the feature `testing`.
    #[cfg(feature = "testing")]
    Fake,
}

impl ConsentKind {
    /// The stable word of the kind, for records and texts.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            ConsentKind::OsDialog => "os-dialog",
            ConsentKind::None => "none",
            #[cfg(feature = "testing")]
            ConsentKind::Fake => "fake",
        }
    }
}

/// The settings that rule a take. The default is the module's own default of every key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TakeRules {
    /// Setting `refuse-takes-without-os-consent` (default off): a take whose consent kind is `None` is refused.
    pub refuse_takes_without_os_consent: bool,
}

impl TakeRules {
    /// Refuses a way or source whose consent kind is `None`, when the setting is on. Asked BEFORE any pixel is read.
    ///
    /// # Errors
    ///
    /// `E_NO_OS_CONSENT` when the setting is on and the kind is `ConsentKind::None`.
    pub fn check(self, kind: ConsentKind) -> Result<()> {
        if self.refuse_takes_without_os_consent && kind == ConsentKind::None {
            return Err(CaptureError::new(
                ErrorCode::NoOsConsent,
                "this way of taking a picture has no consent dialog of the operating system (X11), and the setting \
                 `refuse-takes-without-os-consent` is on",
            ));
        }
        Ok(())
    }
}

/// One finished take: the pixels and the kind of consent that was really given for them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Taken {
    /// The picture.
    pub image: Image,
    /// The consent kind of the way that took it.
    pub consent_kind: ConsentKind,
}
