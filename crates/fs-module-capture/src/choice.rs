//! What can be photographed: one row of a way.
//!
//! Pattern: Command – a choice carries what to do and is told to do it. Each choice holds its own
//! rule (a window must be visible, a screen needs consent), so no caller asks what kind it is.

use crate::consent::{FullScreenConsent, TakeRules, Taken};
use crate::error::Result;
use crate::facts::{AppName, PixelSize, ScreenName, ShotFacts, WindowTitle};
use crate::image::Image;
use crate::source::{ScreenId, ScreenInfo, WindowId, WindowInfo};
use crate::way::ShotWay;

/// Identity of a choice within one listing of one way (the id of a row).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ChoiceKey(String);

impl ChoiceKey {
    /// The key of a window.
    #[must_use]
    pub fn window(id: WindowId) -> Self {
        ChoiceKey(format!("window:{}", id.0))
    }

    /// The key of a screen.
    #[must_use]
    pub fn screen(id: ScreenId) -> Self {
        ChoiceKey(format!("screen:{}", id.0))
    }

    /// The key of the one row of the portal way ("ask the system").
    #[must_use]
    pub fn portal_ask() -> Self {
        ChoiceKey("portal:ask".to_owned())
    }

    /// The text of the key.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Pattern: Command – one thing that can be photographed.
pub trait ShotChoice {
    /// Identity of this row.
    fn key(&self) -> ChoiceKey;

    /// What the row shows.
    fn facts(&self) -> ShotFacts;

    /// Takes the picture through `way`. `consent` is the person's word on whole screens; a choice
    /// that shows no whole screen does not read it.
    ///
    /// # Errors
    ///
    /// The rule of the choice (minimized window, missing consent) or the error of the way.
    fn take_image(&self, way: &dyn ShotWay, consent: FullScreenConsent) -> Result<Image>;

    /// Takes the picture. The rules are asked BEFORE a pixel is read; the result carries the consent kind of the way.
    ///
    /// # Errors
    ///
    /// `E_NO_OS_CONSENT` by the rules, else the error of `take_image`.
    fn take(
        &self,
        way: &dyn ShotWay,
        consent: FullScreenConsent,
        rules: TakeRules,
    ) -> Result<Taken> {
        let consent_kind = way.consent_kind();
        rules.check(consent_kind)?;
        Ok(Taken {
            image: self.take_image(way, consent)?,
            consent_kind,
        })
    }
}

/// One window.
#[derive(Debug, Clone)]
pub struct WindowChoice(WindowInfo);

impl WindowChoice {
    /// The choice for a listed window.
    #[must_use]
    pub fn new(info: WindowInfo) -> Self {
        WindowChoice(info)
    }
}

impl ShotChoice for WindowChoice {
    fn key(&self) -> ChoiceKey {
        ChoiceKey::window(self.0.id)
    }

    fn facts(&self) -> ShotFacts {
        ShotFacts {
            window_title: WindowTitle::new(self.0.title.clone()),
            app_name: AppName::new(self.0.app_name.clone()),
            screen_name: ScreenName::default(),
            size: PixelSize {
                width: self.0.width,
                height: self.0.height,
            },
        }
    }

    fn take_image(&self, way: &dyn ShotWay, _consent: FullScreenConsent) -> Result<Image> {
        self.0.require_visible()?;
        way.take_window(self.0.id)
    }
}

/// One whole screen.
#[derive(Debug, Clone)]
pub struct ScreenChoice(ScreenInfo);

impl ScreenChoice {
    /// The choice for a listed screen.
    #[must_use]
    pub fn new(info: ScreenInfo) -> Self {
        ScreenChoice(info)
    }
}

impl ShotChoice for ScreenChoice {
    fn key(&self) -> ChoiceKey {
        ChoiceKey::screen(self.0.id)
    }

    fn facts(&self) -> ShotFacts {
        ShotFacts {
            screen_name: ScreenName::new(self.0.name.clone()),
            size: PixelSize {
                width: self.0.width,
                height: self.0.height,
            },
            ..ShotFacts::default()
        }
    }

    fn take_image(&self, way: &dyn ShotWay, consent: FullScreenConsent) -> Result<Image> {
        let permit = consent.require()?;
        way.take_screen(self.0.id, &permit)
    }
}
