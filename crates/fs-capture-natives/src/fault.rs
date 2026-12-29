//! Why a take did not happen.
//!
//! Pattern: Value Object with a stable code - the word answers the code, never a path or a title.

use fs_os_contract::Refusal;

/// Why a take did not happen.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TakeFault {
    /// The OS part is away or refused (no way, the person said no, a window that cannot be grabbed, an expired proof).
    Screen(Refusal),
    /// The redaction could not cover the window: it is dropped, never half redacted.
    Dropped,
    /// The picture could not be encoded.
    Encode,
    /// The blob could not be stored.
    Store,
}

impl TakeFault {
    /// The stable code of the fault.
    #[must_use]
    pub fn code(&self) -> String {
        match self {
            Self::Screen(refusal) => format!("screen-{}", refusal.code()),
            Self::Dropped => "redaction-dropped".to_owned(),
            Self::Encode => "encode-failed".to_owned(),
            Self::Store => "store-failed".to_owned(),
        }
    }
}

impl From<Refusal> for TakeFault {
    fn from(refusal: Refusal) -> Self {
        Self::Screen(refusal)
    }
}
