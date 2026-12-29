//! The rows of the take native over the fake screen: the order is fixed and a refusal stops it before the next step.
//!
//! Pattern: Table of rows; the cfg `fs_os_fake` is needed to build this file (the OS kit is behind it).

#![cfg(fs_os_fake)]

use std::cell::RefCell;

use fs_capture_natives::{
    take, BlobSink, Dropped, EncodeFailed, Encoder, Redacted, Redactor, StoreFailed, TakeFault,
};
use fs_os_contract::kit::{FakeScreen, Window};
use fs_os_contract::{
    ConsentRequest, Pixels, Refusal, ScreenTarget, ScreenWays, TakeId, WindowFacts, WindowGrab,
    WindowId, WindowOwner, WindowView,
};

struct Cover(u32);

impl Redactor for Cover {
    fn redact(&self, _target: ScreenTarget, pixels: &Pixels) -> Result<Redacted, Dropped> {
        let black = Pixels::new(
            pixels.width(),
            pixels.height(),
            vec![0; pixels.rgba().len()],
        )
        .expect("same size");
        Ok(Redacted {
            pixels: black,
            count: self.0,
        })
    }
}

struct CannotCover;

impl Redactor for CannotCover {
    fn redact(&self, _target: ScreenTarget, _pixels: &Pixels) -> Result<Redacted, Dropped> {
        Err(Dropped)
    }
}

struct Plain;

impl Encoder for Plain {
    fn media_type(&self) -> &'static str {
        "image/x-test"
    }
    fn encode(&self, pixels: &Pixels) -> Result<Vec<u8>, EncodeFailed> {
        Ok(pixels.rgba().to_vec())
    }
}

#[derive(Default)]
struct Sink(RefCell<Vec<Vec<u8>>>);

impl BlobSink for Sink {
    type Reference = usize;
    fn store(&self, bytes: &[u8], _media_type: &str) -> Result<usize, StoreFailed> {
        self.0.borrow_mut().push(bytes.to_vec());
        Ok(self.0.borrow().len())
    }
}

fn screen() -> FakeScreen {
    FakeScreen::new(Ok(ScreenWays::new(true, true))).with_window(
        1,
        Window {
            facts: WindowFacts {
                owner: WindowOwner::Ours,
                view: WindowView::Clear,
                grab: WindowGrab::OwnBuffer,
            },
            grey: 200,
        },
    )
}

fn request() -> ConsentRequest {
    ConsentRequest {
        target: ScreenTarget::Window(WindowId(1)),
        take: TakeId([7; 16]),
    }
}

#[test]
fn a_take_stores_only_the_redacted_bytes_and_answers_the_reference_and_claims() {
    let sink = Sink::default();
    let taken = take(&screen(), &request(), &Cover(3), &Plain, &sink).expect("taken");
    assert_eq!(taken.blob, 1);
    assert_eq!(taken.redactions, 3);
    let stored = sink.0.borrow();
    assert_eq!(stored.len(), 1);
    assert!(
        stored[0].iter().all(|byte| *byte == 0),
        "the grey 200 never reaches the sink"
    );
}

#[test]
fn a_person_saying_no_stores_nothing() {
    let sink = Sink::default();
    let answer = take(
        &screen().person_refuses(),
        &request(),
        &Cover(0),
        &Plain,
        &sink,
    );
    assert_eq!(answer.expect_err("refused").code(), "screen-not-trusted");
    assert!(sink.0.borrow().is_empty());
}

#[test]
fn a_redaction_that_cannot_cover_drops_the_take() {
    let sink = Sink::default();
    let answer = take(&screen(), &request(), &CannotCover, &Plain, &sink);
    assert_eq!(answer.expect_err("dropped"), TakeFault::Dropped);
    assert!(sink.0.borrow().is_empty());
}

#[test]
fn a_family_without_a_screen_way_is_away_before_anything_runs() {
    let sink = Sink::default();
    let none = FakeScreen::new(Err(Refusal::Away(fs_os_contract::AwayReason::NoScreen)));
    let answer = take(&none, &request(), &Cover(0), &Plain, &sink);
    assert_eq!(answer.expect_err("away").code(), "screen-no-screen");
    assert!(sink.0.borrow().is_empty());
}

#[test]
fn the_png_encoder_round_trips_and_carries_no_text_chunk() {
    use fs_capture_natives::PngEncoder;
    let pixels = Pixels::new(2, 1, vec![1, 2, 3, 255, 4, 5, 6, 255]).expect("pixels");
    let bytes = PngEncoder.encode(&pixels).expect("png");
    assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
    for chunk in [&b"tEXt"[..], b"zTXt", b"iTXt"] {
        assert!(
            !bytes.windows(4).any(|window| window == chunk),
            "no text chunk"
        );
    }
    let back = fs_format_png::read(&bytes).expect("read").raster;
    assert_eq!(back.bytes(), pixels.rgba());
    assert_eq!(PngEncoder.media_type(), "image/png");
}
