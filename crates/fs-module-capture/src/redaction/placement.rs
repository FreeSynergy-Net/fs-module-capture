//! From the window-relative place of a node to the pixels of the picture.
//!
//! Pattern: Strategy - the seam for `HiDPI` scale, client-side decorations and popup origins. Identity by default; the
//! values of a toolkit are found by the alignment test (card PS-7b) and then live in a strategy, not in the redactor.

use std::fmt;

use fs_lib_a11y::Rect;

use super::subject::RedactionSubject;

/// Maps the place of a node into the picture. `None`: it cannot be mapped (the redactor then fails closed).
pub trait Placement: fmt::Debug + Send + Sync {
    /// The place in picture pixels.
    fn map(&self, subject: &dyn RedactionSubject, place: Rect) -> Option<Rect>;
}

/// The place is already in picture pixels (the default).
#[derive(Debug, Clone, Copy, Default)]
pub struct Identity;

impl Placement for Identity {
    fn map(&self, _subject: &dyn RedactionSubject, place: Rect) -> Option<Rect> {
        Some(place)
    }
}

/// A scale factor as a fraction, so 1.5 is 3 / 2 and nothing is rounded early.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scale {
    numerator: u32,
    denominator: u32,
}

impl Scale {
    /// `numerator / denominator`; zero on either side is no scale.
    #[must_use]
    pub fn new(numerator: u32, denominator: u32) -> Option<Self> {
        (numerator > 0 && denominator > 0).then_some(Scale {
            numerator,
            denominator,
        })
    }

    fn apply(self, v: i32) -> Option<i32> {
        let scaled = i64::from(v) * i64::from(self.numerator) / i64::from(self.denominator);
        i32::try_from(scaled).ok()
    }
}

/// Scale first, then shift by the origin of the frame (decoration, shadow, popup origin).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScaledAndShifted {
    scale: Scale,
    shift_x: i32,
    shift_y: i32,
}

impl ScaledAndShifted {
    /// The seam with these values (edge of data: a toolkit's measured values).
    #[must_use]
    pub fn new(scale: Scale, shift_x: i32, shift_y: i32) -> Self {
        ScaledAndShifted {
            scale,
            shift_x,
            shift_y,
        }
    }
}

impl Placement for ScaledAndShifted {
    fn map(&self, _subject: &dyn RedactionSubject, place: Rect) -> Option<Rect> {
        Some(Rect {
            x: self.scale.apply(place.x)?.checked_add(self.shift_x)?,
            y: self.scale.apply(place.y)?.checked_add(self.shift_y)?,
            width: self.scale.apply(place.width)?,
            height: self.scale.apply(place.height)?,
        })
    }
}
