//! A way over a source that can list its screens and windows.
//!
//! Pattern: Adapter – any [`CaptureSource`] behind the [`ShotWay`] port; the source stays unchanged.

use std::fmt;

use crate::choice::{ScreenChoice, ShotChoice, WindowChoice};
use crate::consent::{ConsentKind, ScreenPermit};
use crate::env::ShotEnv;
use crate::error::Result;
use crate::image::Image;
use crate::source::{CaptureSource, ScreenId, WindowId};
use crate::way::{ShotWay, WayName};

/// A [`CaptureSource`] as a way.
pub struct ListedWay<S> {
    name: WayName,
    source: S,
    on_wayland: bool,
}

impl<S> fmt::Debug for ListedWay<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ListedWay({})", self.name.as_str())
    }
}

impl<S: CaptureSource + Send + Sync> ListedWay<S> {
    /// Offered in every session.
    #[must_use]
    pub fn new(name: WayName, source: S) -> Self {
        ListedWay {
            name,
            source,
            on_wayland: true,
        }
    }

    /// Not offered in a Wayland session, where a program cannot list the windows of others.
    #[must_use]
    pub fn not_on_wayland(mut self) -> Self {
        self.on_wayland = false;
        self
    }
}

#[cfg(feature = "xcap")]
impl ListedWay<crate::XcapSource> {
    /// The `xcap` backend (Windows, X11, macOS).
    #[must_use]
    pub fn xcap() -> Self {
        ListedWay::new(WayName::new("xcap"), crate::XcapSource).not_on_wayland()
    }
}

impl<S: CaptureSource + Send + Sync> ShotWay for ListedWay<S> {
    fn name(&self) -> WayName {
        self.name
    }

    fn consent_kind(&self) -> ConsentKind {
        self.source.consent_kind()
    }

    fn offered(&self, env: &ShotEnv) -> bool {
        self.on_wayland || !env.is_wayland()
    }

    fn windows(&self) -> Result<Vec<Box<dyn ShotChoice>>> {
        Ok(self
            .source
            .windows()?
            .into_iter()
            .map(|w| Box::new(WindowChoice::new(w)) as Box<dyn ShotChoice>)
            .collect())
    }

    fn screens(&self) -> Result<Vec<Box<dyn ShotChoice>>> {
        Ok(self
            .source
            .screens()?
            .into_iter()
            .map(|s| Box::new(ScreenChoice::new(s)) as Box<dyn ShotChoice>)
            .collect())
    }

    fn take_window(&self, id: WindowId) -> Result<Image> {
        self.source.capture_window(id)
    }

    fn take_screen(&self, id: ScreenId, permit: &ScreenPermit) -> Result<Image> {
        self.source.capture_screen(id, permit)
    }
}
