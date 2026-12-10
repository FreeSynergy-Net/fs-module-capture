//! The extra border around a blackened place.
//!
//! Pattern: Value Object - pixels, never negative; the value is data (`redaction.toml`), not code.

use fs_lib_a11y::Rect;

/// Pixels added on every side of a blackened place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Margin(u32);

impl Margin {
    /// A margin of this many pixels (edge of data: the shipped file or a profile).
    #[must_use]
    pub const fn pixels(pixels: u32) -> Self {
        Margin(pixels)
    }

    /// The floor stays: the larger of this margin and the one a profile asks for (a profile may raise, never lower).
    #[must_use]
    pub fn raised_to(self, asked: Margin) -> Margin {
        Margin(self.0.max(asked.0))
    }

    /// The place grown on every side, in 64 bit so no edge overflows. `None` for a place without area.
    #[must_use]
    pub(crate) fn grow(self, place: Rect) -> Option<GrownPlace> {
        if place.width <= 0 || place.height <= 0 {
            return None;
        }
        let m = i64::from(self.0);
        Some(GrownPlace {
            left: i64::from(place.x) - m,
            top: i64::from(place.y) - m,
            right: i64::from(place.x) + i64::from(place.width) + m,
            bottom: i64::from(place.y) + i64::from(place.height) + m,
        })
    }
}

/// A place with its margin, edges in window pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct GrownPlace {
    pub(crate) left: i64,
    pub(crate) top: i64,
    pub(crate) right: i64,
    pub(crate) bottom: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grows_on_every_side_and_refuses_an_empty_place() {
        let g = Margin::pixels(2)
            .grow(Rect {
                x: 10,
                y: 20,
                width: 5,
                height: 6,
            })
            .unwrap();
        assert_eq!((g.left, g.top, g.right, g.bottom), (8, 18, 17, 28));
        assert!(Margin::pixels(2)
            .grow(Rect {
                x: 0,
                y: 0,
                width: 0,
                height: 4
            })
            .is_none());
    }
}
