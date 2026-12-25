//! The ways to get pixels, and the one place that picks among them.
//!
//! Pattern: Strategy in a Registry – each platform is one [`ShotWay`] object, [`ShotWays`] takes the
//! first one that says it is offered here. Deviation from `take(target, permit)`: the target is a
//! [`ShotChoice`] that calls the matching `take_*` method, so no way matches over kinds of targets.

use std::fmt;

use crate::choice::ShotChoice;
use crate::consent::{ConsentKind, ScreenPermit};
use crate::env::ShotEnv;
use crate::error::{CaptureError, ErrorCode, Result};
use crate::image::Image;
use crate::source::{ScreenId, WindowId};

/// Name of a way, as a record of a shot keeps it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WayName(&'static str);

impl WayName {
    /// A name fixed in the code of the way.
    #[must_use]
    pub const fn new(name: &'static str) -> Self {
        WayName(name)
    }

    /// The text of the name.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        self.0
    }
}

/// Pattern: Strategy – one way to get pixels.
pub trait ShotWay: fmt::Debug + Send + Sync {
    /// Which way this is.
    fn name(&self) -> WayName;

    /// The kind of consent a picture of this way really has. No default: every way says it.
    fn consent_kind(&self) -> ConsentKind;

    /// Can this way work in this session?
    fn offered(&self, env: &ShotEnv) -> bool;

    /// The windows a person can choose from.
    ///
    /// # Errors
    ///
    /// When the way cannot list them.
    fn windows(&self) -> Result<Vec<Box<dyn ShotChoice>>>;

    /// The screens a person can choose from.
    ///
    /// # Errors
    ///
    /// When the way cannot list them.
    fn screens(&self) -> Result<Vec<Box<dyn ShotChoice>>>;

    /// Takes one window. A way that cannot name windows keeps this refusal.
    ///
    /// # Errors
    ///
    /// `NoShotWay` by default; else the error of the way.
    fn take_window(&self, _id: WindowId) -> Result<Image> {
        Err(not_this_way(self.name(), "one window"))
    }

    /// Takes one whole screen; the permit proves the consent. A way that cannot name screens keeps
    /// this refusal.
    ///
    /// # Errors
    ///
    /// `NoShotWay` by default; else the error of the way.
    fn take_screen(&self, _id: ScreenId, _permit: &ScreenPermit) -> Result<Image> {
        Err(not_this_way(self.name(), "one screen"))
    }
}

fn not_this_way(way: WayName, what: &str) -> CaptureError {
    CaptureError::new(
        ErrorCode::NoShotWay,
        format!("the way {} cannot take {what}", way.as_str()),
    )
}

/// The ways of a program, in order of preference.
#[derive(Debug, Default)]
pub struct ShotWays {
    ways: Vec<Box<dyn ShotWay>>,
}

impl ShotWays {
    /// No way yet.
    #[must_use]
    pub fn new() -> Self {
        ShotWays::default()
    }

    /// Adds a way behind the ones already there.
    #[must_use]
    pub fn with(mut self, way: impl ShotWay + 'static) -> Self {
        self.ways.push(Box::new(way));
        self
    }

    /// The first way offered in this session.
    ///
    /// # Errors
    ///
    /// `NoShotWay` when none is offered.
    pub fn pick(&self, env: &ShotEnv) -> Result<&dyn ShotWay> {
        self.ways
            .iter()
            .find(|way| way.offered(env))
            .map(AsRef::as_ref)
            .ok_or_else(|| {
                CaptureError::new(
                    ErrorCode::NoShotWay,
                    "no way to take a picture works in this session",
                )
            })
    }
}
