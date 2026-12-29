//! The PNG encoder of the take: the image format package behind the `Encoder` port.
//!
//! Pattern: Adapter - turns the OS contract's `Pixels` into the raster value of the object layer and asks the format package for the PNG bytes
//! (deterministic, no text chunks, so no window title, host name or path can ride along in a chunk).

use fs_format_png::write;
use fs_object_raster::{PixelFormat, Raster};
use fs_os_contract::Pixels;

use crate::ports::{EncodeFailed, Encoder};

/// Encodes the pixels of a take as an 8-bit RGBA PNG.
#[derive(Clone, Copy, Debug, Default)]
pub struct PngEncoder;

impl Encoder for PngEncoder {
    fn media_type(&self) -> &'static str {
        "image/png"
    }

    fn encode(&self, pixels: &Pixels) -> Result<Vec<u8>, EncodeFailed> {
        let raster = Raster::new(
            pixels.width(),
            pixels.height(),
            PixelFormat::Rgba8,
            pixels.rgba().to_vec(),
        )
        .map_err(|_| EncodeFailed)?;
        write(&raster).map_err(|_| EncodeFailed)
    }
}
