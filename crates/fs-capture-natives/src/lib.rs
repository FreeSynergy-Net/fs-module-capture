//! `capture.take`, the native step: one function from a consent request to a stored blob reference.
//!
//! Pattern: Template Method with three ports (Strategy) - `take` is the fixed order ask, grab, redact, encode, store; the redaction, the encoder and the
//! blob sink are traits the module wires (accessibility redaction, the image format package, the host's `store_content`). Pixels live only inside
//! this function: the answer is a [`Taken`] with the blob reference and the claim values, never bytes. A redaction that cannot cover the window drops the
//! take (nothing is encoded, nothing is stored).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod fault;
mod png;
mod ports;
mod take;

pub use fault::TakeFault;
pub use png::PngEncoder;
pub use ports::{BlobSink, Dropped, EncodeFailed, Encoder, Redacted, Redactor, StoreFailed};
pub use take::{take, Taken};
