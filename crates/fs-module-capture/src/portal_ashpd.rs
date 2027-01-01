//! The real call to the system's screenshot service (feature `portal`): the XDG desktop portal over D-Bus, always interactive.
//! No ashpd type leaves this file.
//!
//! Pattern: Adapter – the `ashpd` crate behind the [`PortalAsk`] seam. Local D-Bus only; no network.
//! The file the portal writes belongs to the system (the person's pictures folder or its own temp place): this code reads it once and never deletes or moves it.

use std::path::PathBuf;

use ashpd::desktop::screenshot::Screenshot;

use crate::error::{CaptureError, ErrorCode, Result};
use crate::image::Image;
use crate::png_read::read_png;
use crate::portal::{PortalAsk, PortalRequest};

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
    use crate::png_read::decode_png;

    fn png_of(color: png::ColorType, depth: png::BitDepth, data: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, 2, 1);
        encoder.set_color(color);
        encoder.set_depth(depth);
        encoder
            .write_header()
            .unwrap()
            .write_image_data(data)
            .unwrap();
        out
    }

    #[test]
    fn grayscale_gray_alpha_and_sixteen_bit_pictures_are_read_as_rgba() {
        let gray = decode_png(png_of(
            png::ColorType::Grayscale,
            png::BitDepth::Eight,
            &[10, 200],
        ))
        .unwrap();
        assert_eq!(gray.rgba(), [10, 10, 10, 255, 200, 200, 200, 255]);
        let ga = decode_png(png_of(
            png::ColorType::GrayscaleAlpha,
            png::BitDepth::Eight,
            &[10, 5, 200, 6],
        ))
        .unwrap();
        assert_eq!(ga.rgba(), [10, 10, 10, 5, 200, 200, 200, 6]);
        let deep = decode_png(png_of(
            png::ColorType::Rgb,
            png::BitDepth::Sixteen,
            &[1, 0, 2, 0, 3, 0, 4, 0, 5, 0, 6, 0],
        ))
        .unwrap();
        assert_eq!((deep.width(), deep.height()), (2, 1));
        assert_eq!(deep.rgba().len(), 8);
    }

    #[test]
    fn a_pipe_or_a_link_under_the_portal_path_is_refused_and_does_not_block() {
        use std::os::unix::fs::symlink;
        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().join("real.png");
        std::fs::write(
            &real,
            png_of(png::ColorType::Grayscale, png::BitDepth::Eight, &[1, 2]),
        )
        .unwrap();
        let link = dir.path().join("link.png");
        symlink(&real, &link).unwrap();
        assert!(super::read_png(&link).is_err());
        assert!(super::read_png(&real).is_ok());
        let pipe = dir.path().join("pipe.png");
        rustix::fs::mknodat(
            rustix::fs::CWD,
            &pipe,
            rustix::fs::FileType::Fifo,
            rustix::fs::Mode::from_bits_truncate(0o600),
            0,
        )
        .unwrap();
        assert!(super::read_png(&pipe).is_err());
    }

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
