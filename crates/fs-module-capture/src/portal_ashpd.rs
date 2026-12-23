//! The real call to the system's screenshot service (feature `portal`): the XDG desktop portal over D-Bus, always interactive.
//! No ashpd type leaves this file.
//!
//! Pattern: Adapter – the `ashpd` crate behind the [`PortalAsk`] seam. Local D-Bus only; no network.
//! The file the portal writes belongs to the system (the person's pictures folder or its own temp place): this code reads it once and never deletes or moves it.

use std::io::Read;
use std::path::PathBuf;

use ashpd::desktop::screenshot::Screenshot;

use crate::error::{CaptureError, ErrorCode, Result};
use crate::image::Image;
use crate::portal::{PortalAsk, PortalRequest};
use crate::session::MAX_PICTURE_BYTES;

/// The system's screenshot dialog.
#[derive(Debug, Clone, Copy, Default)]
pub struct AshpdPortal;

fn backend(why: impl std::fmt::Display) -> CaptureError {
    CaptureError::new(ErrorCode::Backend, why.to_string())
}

/// `file:///a%20b.png` to the path `/a b.png`; any other scheme is refused (the portal answers a local file).
fn file_path(uri: &str) -> Result<PathBuf> {
    let rest = uri
        .strip_prefix("file://")
        .ok_or_else(|| backend("the portal answered something that is not a local file"))?;
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    let bytes = rest.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).map_err(backend)?;
            out.push(u8::from_str_radix(hex, 16).map_err(backend)?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).map(PathBuf::from).map_err(backend)
}

/// A PNG from the portal, at most [`MAX_PICTURE_BYTES`] of pixels, as an [`Image`].
fn read_png(path: &std::path::Path) -> Result<Image> {
    let file = std::fs::File::open(path).map_err(backend)?;
    let mut bytes = Vec::new();
    // the decoder limit counts pixels; the file itself is bounded too, so a huge file is refused before decoding
    file.take(MAX_PICTURE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(backend)?;
    if bytes.len() as u64 > MAX_PICTURE_BYTES {
        return Err(backend("the portal picture is larger than the limit"));
    }
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::ALPHA);
    let mut reader = decoder.read_info().map_err(backend)?;
    let mut buffer = vec![
        0;
        reader
            .output_buffer_size()
            .ok_or_else(|| backend("size overflow"))?
    ];
    let info = reader.next_frame(&mut buffer).map_err(backend)?;
    buffer.truncate(info.buffer_size());
    let rgba = match info.color_type {
        png::ColorType::Rgba => buffer,
        png::ColorType::Rgb => buffer
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        _ => {
            return Err(backend(
                "the portal picture has a colour type this way cannot read",
            ))
        }
    };
    Image::new(info.width, info.height, rgba)
}

impl PortalAsk for AshpdPortal {
    fn ask(&self, request: &PortalRequest) -> Result<Image> {
        let uri = futures_lite::future::block_on(async {
            Screenshot::request()
                .interactive(request.is_interactive())
                .modal(true)
                .send()
                .await?
                .response()
                .map(|answer| answer.uri().as_str().to_owned())
        })
        .map_err(backend)?;
        read_png(&file_path(&uri)?)
    }
}

#[cfg(test)]
mod tests {
    use super::file_path;

    #[test]
    fn a_file_uri_is_decoded_and_another_scheme_is_refused() {
        assert_eq!(
            file_path("file:///home/a/Pictures/Screenshot%20from%202026.png").unwrap(),
            std::path::PathBuf::from("/home/a/Pictures/Screenshot from 2026.png")
        );
        assert!(file_path("https://example.org/a.png").is_err());
        assert!(file_path("file:///a%2").is_ok());
    }
}
