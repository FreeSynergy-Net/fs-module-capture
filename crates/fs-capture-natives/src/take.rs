//! The take: ask, grab, redact, encode, store.
//!
//! Pattern: Template Method - the order is fixed here and nowhere else; each step can only refuse, and a refusal stops the take before the next step runs.

use fs_os_contract::{ConsentKind, ConsentRequest, ScreenPart, ask_consent, grab};

use crate::fault::TakeFault;
use crate::ports::{BlobSink, Encoder, Redactor};

/// What a take answers: the blob reference and the claim values (never pixels).
#[derive(Debug)]
pub struct Taken<R> {
    /// The stored blob.
    pub blob: R,
    /// Who allowed the take.
    pub consent: ConsentKind,
    /// How many places were redacted.
    pub redactions: u32,
}

/// Takes one picture of the one target of `request`.
///
/// # Errors
/// [`TakeFault`] of the first failing step; nothing is stored unless the answer is `Ok`.
pub fn take<S, E, K>(
    part: &(impl ScreenPart + ?Sized),
    request: &ConsentRequest,
    redactor: &S,
    encoder: &E,
    sink: &K,
) -> Result<Taken<K::Reference>, TakeFault>
where
    S: Redactor,
    E: Encoder,
    K: BlobSink,
{
    let proof = ask_consent(part, request)?;
    let picture = grab(part, proof, &request.take)?;
    let redacted = redactor
        .redact(picture.target(), picture.pixels())
        .map_err(|_| TakeFault::Dropped)?;
    let bytes = encoder
        .encode(&redacted.pixels)
        .map_err(|()| TakeFault::Encode)?;
    let blob = sink
        .store(&bytes, encoder.media_type())
        .map_err(|()| TakeFault::Store)?;
    Ok(Taken {
        blob,
        consent: picture.consent(),
        redactions: redacted.count,
    })
}
