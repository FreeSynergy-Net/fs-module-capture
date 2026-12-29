//! The three ports of the take: redaction, encoder, blob sink.
//!
//! Pattern: Strategy - the module wires the real ones (accessibility redaction, the image format package, the host's content store); rows wire fakes.

use fs_os_contract::{Pixels, ScreenTarget};

/// A redaction could not cover the target: nothing may be taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dropped;

/// The pixels after redaction and how many places were covered.
#[derive(Debug)]
pub struct Redacted {
    /// The pixels to encode.
    pub pixels: Pixels,
    /// How many places were covered (stored on the Screenshot).
    pub count: u32,
}

/// The pixels cannot be encoded (size or format).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EncodeFailed;

/// The store refused (ceiling, no seam).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StoreFailed;

/// Covers password fields and secret-marked nodes of the target.
pub trait Redactor {
    /// The redacted pixels, or `Dropped` when a place cannot be covered.
    ///
    /// # Errors
    /// [`Dropped`] when the redaction cannot cover the target completely.
    fn redact(&self, target: ScreenTarget, pixels: &Pixels) -> Result<Redacted, Dropped>;
}

/// Turns pixels into an image file (PNG now, JPEG XL later).
pub trait Encoder {
    /// The media type of what `encode` returns.
    fn media_type(&self) -> &'static str;

    /// The encoded bytes.
    ///
    /// # Errors
    /// [`EncodeFailed`] when the pixels cannot be encoded.
    fn encode(&self, pixels: &Pixels) -> Result<Vec<u8>, EncodeFailed>;
}

/// The host's content store: the only place bytes go.
pub trait BlobSink {
    /// What names a stored blob.
    type Reference;

    /// Stores the bytes and answers their reference.
    ///
    /// # Errors
    /// [`StoreFailed`] when the store refuses.
    fn store(&self, bytes: &[u8], media_type: &str) -> Result<Self::Reference, StoreFailed>;
}
