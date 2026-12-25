//! The portal way: on Wayland the system's own dialog lets the person pick a window or a screen, and that dialog is the person's act.
//!
//! Pattern: Adapter behind a seam – [`PortalAsk`] is the one call to the system (a fake in tests, the ashpd call in feature `portal`); [`PortalWay`] is a [`ShotWay`]
//! over it. Deviation from the listed ways: a program cannot list windows on Wayland, so the window list is a Null Object with ONE row "ask the system".

use crate::choice::{ChoiceKey, ShotChoice};
use crate::consent::{ConsentKind, FullScreenConsent};
use crate::env::ShotEnv;
use crate::error::Result;
use crate::facts::{ShotFacts, WindowTitle};
use crate::image::Image;
use crate::source::WindowId;
use crate::way::{ShotWay, WayName};

/// What is asked of the system. Only [`PortalRequest::interactive`] makes one: the system's dialog always opens, nothing is taken behind the person's back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PortalRequest {
    interactive: bool,
}

impl PortalRequest {
    /// The request that always shows the system's dialog (there is no other kind).
    #[must_use]
    pub fn interactive() -> Self {
        PortalRequest { interactive: true }
    }

    /// Does the system show its dialog? Always, by construction; the seam hands it on so a test can prove it.
    #[must_use]
    pub fn is_interactive(&self) -> bool {
        self.interactive
    }
}

/// Pattern: Adapter seam – the one call to the system's screenshot service.
pub trait PortalAsk: Send + Sync {
    /// Asks the system for a picture; the person answers in the system's dialog.
    ///
    /// # Errors
    ///
    /// `Backend` when the system is not there, the person closes the dialog, or the answer is no picture.
    fn ask(&self, request: &PortalRequest) -> Result<Image>;
}

/// The id of the one row of the window list.
const ASK_ROW: WindowId = WindowId(0);

/// The row "ask the system": taking it opens the system's dialog.
#[derive(Debug, Clone, Copy)]
struct AskSystem;

impl ShotChoice for AskSystem {
    fn key(&self) -> ChoiceKey {
        ChoiceKey::portal_ask()
    }

    fn facts(&self) -> ShotFacts {
        // the NAME of the text object that says "ask the system" (the shower fills the row from it)
        ShotFacts {
            window_title: WindowTitle::new("capture.portal.ask"),
            ..ShotFacts::default()
        }
    }

    fn take_image(&self, way: &dyn ShotWay, _consent: FullScreenConsent) -> Result<Image> {
        way.take_window(ASK_ROW)
    }
}

/// Pattern: Strategy – the way for a Wayland session.
pub struct PortalWay<A> {
    ask: A,
}

impl<A> std::fmt::Debug for PortalWay<A> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PortalWay")
    }
}

impl<A: PortalAsk> PortalWay<A> {
    /// A portal way over `ask`.
    #[must_use]
    pub fn new(ask: A) -> Self {
        PortalWay { ask }
    }
}

impl<A: PortalAsk> ShotWay for PortalWay<A> {
    fn name(&self) -> WayName {
        WayName::new("portal")
    }

    /// The system's own dialog asks the person each time.
    fn consent_kind(&self) -> ConsentKind {
        ConsentKind::OsDialog
    }

    fn offered(&self, env: &ShotEnv) -> bool {
        env.is_wayland()
    }

    fn windows(&self) -> Result<Vec<Box<dyn ShotChoice>>> {
        Ok(vec![Box::new(AskSystem)])
    }

    fn screens(&self) -> Result<Vec<Box<dyn ShotChoice>>> {
        // no whole-screen row: the system's dialog is where the person chooses, and it counts as the consent
        Ok(Vec::new())
    }

    fn take_window(&self, _id: WindowId) -> Result<Image> {
        self.ask.ask(&PortalRequest::interactive())
    }
}
