//! Reading a PNG a way has written (the portal, the active-window run) as an [`Image`].
//!
//! Pattern: Adapter – the `png` crate behind our own image type; the file is opened without following a link and bounded.

use std::io::Read;

use crate::error::{CaptureError, ErrorCode, Result};
use crate::image::Image;
use crate::session::MAX_PICTURE_BYTES;

fn backend(why: impl std::fmt::Display) -> CaptureError {
    CaptureError::new(ErrorCode::Backend, why.to_string())
}

/// A PNG file of a way (the portal, the active-window run) as an [`Image`]. The file is opened without following a link and must be a plain file (a pipe under that name never blocks the open),
/// at most [`MAX_PICTURE_BYTES`] long; the decoder is limited to the same number of bytes of pixels.
pub(crate) fn read_png(path: &std::path::Path) -> Result<Image> {
    let file = crate::no_follow::open_no_follow(path).map_err(backend)?;
    if !file.metadata().map_err(backend)?.is_file() {
        return Err(backend("the answer is not a plain file"));
    }
    let mut bytes = Vec::new();
    file.take(MAX_PICTURE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(backend)?;
    if bytes.len() as u64 > MAX_PICTURE_BYTES {
        return Err(backend("the picture is larger than the limit"));
    }
    decode_png(bytes)
}

/// The pixels of a PNG as RGBA: palette, grayscale, 16 bit and transparency are all brought to 8 bit; decoded size bounded by [`MAX_PICTURE_BYTES`].
pub(crate) fn decode_png(bytes: Vec<u8>) -> Result<Image> {
    let mut decoder = png::Decoder::new_with_limits(
        std::io::Cursor::new(bytes),
        png::Limits {
            bytes: usize::try_from(MAX_PICTURE_BYTES).map_err(backend)?,
        },
    );
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(backend)?;
    let mut buffer = vec![
        0;
        reader
            .output_buffer_size()
            .ok_or_else(|| backend("size overflow"))?
    ];
    let info = reader.next_frame(&mut buffer).map_err(backend)?;
    buffer.truncate(info.buffer_size());
    let rgba: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => buffer,
        png::ColorType::Rgb => buffer
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        png::ColorType::Grayscale => buffer.iter().flat_map(|g| [*g, *g, *g, 255]).collect(),
        png::ColorType::GrayscaleAlpha => buffer
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[0], p[0], p[1]])
            .collect(),
        png::ColorType::Indexed => {
            return Err(backend("the picture stayed indexed after expansion"));
        }
    };
    Image::new(info.width, info.height, rgba)
}
