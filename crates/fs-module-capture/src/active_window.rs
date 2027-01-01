//! The active-window way: after a delay the window that has the focus is taken; the person opens the menu or dialog in that time.
//!
//! Pattern: Strategy – [`ActiveWindowWay`] is a [`ShotWay`] over the seam [`ActiveWindowRun`] (Adapter: the one call to the desktop's own
//! screenshot program; a fake in tests, `SpectacleRun` in feature `spectacle`). Deviation from the listed ways: a program cannot list the native
//! windows of Wayland, so the window list is ONE row "the active window after the delay" (like the portal way's row). Nothing is taken behind
//! a person's back: the caller starts the way after the person's own act, and the countdown is the caller's to show.

use crate::choice::{ChoiceKey, ShotChoice};
use crate::consent::FullScreenConsent;
use crate::env::ShotEnv;
use crate::error::{CaptureError, ErrorCode, Result};
use crate::facts::{ShotFacts, WindowTitle};
use crate::image::Image;
use crate::source::WindowId;
use crate::way::{ShotWay, WayName};

/// How long to wait before the picture, in milliseconds: 0 to [`Delay::MAX_MILLIS`], never clamped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Delay(u32);

impl Delay {
    /// The longest delay (one minute).
    pub const MAX_MILLIS: u32 = 60_000;

    /// A delay in milliseconds.
    ///
    /// # Errors
    /// `BadDelay` above [`Delay::MAX_MILLIS`].
    pub fn from_millis(millis: u32) -> Result<Self> {
        if millis > Self::MAX_MILLIS {
            return Err(CaptureError::new(
                ErrorCode::BadDelay,
                format!(
                    "the delay {millis} ms is longer than {} ms",
                    Self::MAX_MILLIS
                ),
            ));
        }
        Ok(Delay(millis))
    }

    /// The delay in milliseconds.
    #[must_use]
    pub fn millis(self) -> u32 {
        self.0
    }
}

impl Default for Delay {
    /// Eight seconds: time to click into the program and open a menu.
    fn default() -> Self {
        Delay(8_000)
    }
}

/// Pattern: Adapter seam – the one call that takes the active window after the delay.
pub trait ActiveWindowRun: Send + Sync {
    /// Is the desktop's screenshot program there?
    fn available(&self) -> bool;

    /// Waits `delay`, then takes the window that has the focus.
    ///
    /// # Errors
    /// `Backend` when the program is not there, fails, takes too long or writes no picture.
    fn take(&self, delay: Delay) -> Result<Image>;
}

/// The one row of the window list: the active window after the delay.
#[derive(Debug, Clone, Copy)]
struct ActiveRow;

impl ShotChoice for ActiveRow {
    fn key(&self) -> ChoiceKey {
        ChoiceKey::active_ask()
    }

    fn facts(&self) -> ShotFacts {
        // the NAME of the text object that says "the active window after the delay" (the shower fills the row from it)
        ShotFacts {
            window_title: WindowTitle::new("capture.active.ask"),
            ..ShotFacts::default()
        }
    }

    fn take(&self, way: &dyn ShotWay, _consent: FullScreenConsent) -> Result<Image> {
        way.take_window(ACTIVE_ROW)
    }
}

const ACTIVE_ROW: WindowId = WindowId(0);

/// Pattern: Strategy – the way for a Wayland session with a screenshot program that takes the active window.
pub struct ActiveWindowWay<R> {
    run: R,
    delay: Delay,
}

impl<R> std::fmt::Debug for ActiveWindowWay<R> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ActiveWindowWay")
    }
}

impl<R: ActiveWindowRun> ActiveWindowWay<R> {
    /// A way over `run` with this delay.
    #[must_use]
    pub fn new(run: R, delay: Delay) -> Self {
        ActiveWindowWay { run, delay }
    }
}

impl<R: ActiveWindowRun> ShotWay for ActiveWindowWay<R> {
    fn name(&self) -> WayName {
        WayName::new("active-window")
    }

    fn offered(&self, env: &ShotEnv) -> bool {
        env.is_wayland() && self.run.available()
    }

    fn windows(&self) -> Result<Vec<Box<dyn ShotChoice>>> {
        Ok(vec![Box::new(ActiveRow)])
    }

    fn screens(&self) -> Result<Vec<Box<dyn ShotChoice>>> {
        // no whole-screen row: a whole screen is the portal way's (the system's dialog) or the tool's `--full-screen`
        Ok(Vec::new())
    }

    fn take_window(&self, _id: WindowId) -> Result<Image> {
        self.run.take(self.delay)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    struct Fake {
        there: bool,
        last: AtomicU32,
        fail: bool,
    }

    impl ActiveWindowRun for Fake {
        fn available(&self) -> bool {
            self.there
        }
        fn take(&self, delay: Delay) -> Result<Image> {
            self.last.store(delay.millis(), Ordering::SeqCst);
            if self.fail {
                return Err(CaptureError::new(ErrorCode::Backend, "no picture"));
            }
            Image::solid(2, 2, [1, 2, 3, 255])
        }
    }

    fn fake(there: bool, fail: bool) -> Fake {
        Fake {
            there,
            last: AtomicU32::new(0),
            fail,
        }
    }

    fn wayland() -> ShotEnv {
        ShotEnv::from_vars(|n| (n == "WAYLAND_DISPLAY").then(|| "wayland-0".to_owned()))
    }

    #[test]
    fn the_delay_is_bounded_and_never_clamped() {
        assert_eq!(Delay::default().millis(), 8_000);
        assert_eq!(Delay::from_millis(0).unwrap().millis(), 0);
        assert_eq!(Delay::from_millis(60_000).unwrap().millis(), 60_000);
        let err = Delay::from_millis(60_001).unwrap_err();
        assert_eq!(err.code(), ErrorCode::BadDelay);
    }

    #[test]
    fn offered_only_on_wayland_and_with_the_program() {
        let way = ActiveWindowWay::new(fake(true, false), Delay::default());
        assert!(way.offered(&wayland()));
        assert!(!way.offered(&ShotEnv::default()));
        let missing = ActiveWindowWay::new(fake(false, false), Delay::default());
        assert!(!missing.offered(&wayland()));
    }

    #[test]
    fn the_window_list_is_one_row_and_there_is_no_screen() {
        let way = ActiveWindowWay::new(fake(true, false), Delay::default());
        let rows = way.windows().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].key(), ChoiceKey::active_ask());
        assert!(way.screens().unwrap().is_empty());
    }

    #[test]
    fn taking_the_row_runs_with_the_delay_and_returns_the_picture() {
        let run = fake(true, false);
        let way = ActiveWindowWay::new(run, Delay::from_millis(1234).unwrap());
        let rows = way.windows().unwrap();
        let image = rows[0].take(&way, FullScreenConsent::Denied).unwrap();
        assert_eq!((image.width(), image.height()), (2, 2));
    }

    #[test]
    fn a_failing_run_is_an_error() {
        let way = ActiveWindowWay::new(fake(true, true), Delay::default());
        let rows = way.windows().unwrap();
        let err = rows[0].take(&way, FullScreenConsent::Denied).unwrap_err();
        assert_eq!(err.code(), ErrorCode::Backend);
    }

    struct NoPortal;

    impl crate::portal::PortalAsk for NoPortal {
        fn ask(&self, _request: &crate::portal::PortalRequest) -> Result<Image> {
            Image::solid(1, 1, [0, 0, 0, 255])
        }
    }

    #[test]
    fn the_order_of_the_ways_is_the_order_the_program_adds_them() {
        use crate::way::ShotWays;
        let active_first = ShotWays::new()
            .with(ActiveWindowWay::new(fake(true, false), Delay::default()))
            .with(crate::portal::PortalWay::new(NoPortal));
        assert_eq!(
            active_first.pick(&wayland()).unwrap().name().as_str(),
            "active-window"
        );
        let portal_only = ShotWays::new()
            .with(ActiveWindowWay::new(fake(false, false), Delay::default()))
            .with(crate::portal::PortalWay::new(NoPortal));
        assert_eq!(
            portal_only.pick(&wayland()).unwrap().name().as_str(),
            "portal"
        );
    }
}
