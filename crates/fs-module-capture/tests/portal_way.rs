//! The portal way (Wayland): the system's own dialog picks the window or screen and counts as the person's act.
//! A fake portal stands in for the system; what is asserted is the way, never a real dialog.
//!
//! Pattern: Arrange-Act-Assert (conformance rows of `PortalWay`: offered only on Wayland, always interactive, one row "ask the system", no
//! permit needed, nothing taken without the person's dialog, a refused dialog is a clear error).

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use fs_module_capture::{
    CaptureSource, ErrorCode, FakeSource, FullScreenConsent, Image, ListedWay, PortalAsk,
    PortalRequest, PortalWay, Result, ShotEnv, ShotWay, ShotWays, TakeRules, WayName,
};

#[derive(Default)]
struct Asked {
    calls: AtomicU32,
    interactive: AtomicU32,
}

/// The fake system: answers a solid picture and records what it was asked.
struct FakePortal {
    asked: Arc<Asked>,
    refuse: bool,
}

impl PortalAsk for FakePortal {
    fn ask(&self, request: &PortalRequest) -> Result<Image> {
        self.asked.calls.fetch_add(1, Ordering::SeqCst);
        if request.is_interactive() {
            self.asked.interactive.fetch_add(1, Ordering::SeqCst);
        }
        if self.refuse {
            return Err(fs_module_capture::CaptureError::new(
                ErrorCode::Backend,
                "the person closed the dialog",
            ));
        }
        Image::solid(4, 3, [9, 8, 7, 255])
    }
}

fn portal(refuse: bool) -> (PortalWay<FakePortal>, Arc<Asked>) {
    let asked = Arc::new(Asked::default());
    (
        PortalWay::new(FakePortal {
            asked: asked.clone(),
            refuse,
        }),
        asked,
    )
}

fn wayland() -> ShotEnv {
    ShotEnv::from_vars(|k| (k == "XDG_SESSION_TYPE").then(|| "wayland".to_owned()))
}

#[test]
fn the_portal_is_offered_on_wayland_only() {
    let (way, _) = portal(false);
    assert!(way.offered(&wayland()));
    assert!(!way.offered(&ShotEnv::default()));
}

#[test]
fn on_wayland_the_portal_is_picked_before_the_listed_way_and_elsewhere_the_listed_way() {
    let ways = |portal_way: PortalWay<FakePortal>| {
        ShotWays::new().with(portal_way).with(ListedWay::new(
            WayName::new("listed"),
            FakeSource::standard(),
        ))
    };
    let (p, _) = portal(false);
    assert_eq!(ways(p).pick(&wayland()).unwrap().name().as_str(), "portal");
    let (p, _) = portal(false);
    assert_eq!(
        ways(p).pick(&ShotEnv::default()).unwrap().name().as_str(),
        "listed"
    );
}

#[test]
fn the_window_list_is_one_row_that_asks_the_system_and_there_is_no_screen_row() {
    let (way, asked) = portal(false);
    let rows = way.windows().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].key().as_str(), "portal:ask");
    assert!(way.screens().unwrap().is_empty());
    assert_eq!(
        asked.calls.load(Ordering::SeqCst),
        0,
        "listing never opens a dialog"
    );
}

#[test]
fn taking_the_row_opens_one_interactive_dialog_and_needs_no_whole_screen_consent() {
    let (way, asked) = portal(false);
    let row = way.windows().unwrap().remove(0);
    let image = row
        .take(&way, FullScreenConsent::Denied, TakeRules::default())
        .unwrap()
        .image;
    assert_eq!((image.width(), image.height()), (4, 3));
    assert_eq!(asked.calls.load(Ordering::SeqCst), 1);
    assert_eq!(
        asked.interactive.load(Ordering::SeqCst),
        1,
        "the dialog is always interactive"
    );
}

#[test]
fn a_request_cannot_be_made_non_interactive() {
    assert!(PortalRequest::interactive().is_interactive());
}

#[test]
fn a_dialog_the_person_closes_is_a_clear_error_and_no_picture() {
    let (way, asked) = portal(true);
    let row = way.windows().unwrap().remove(0);
    let err = row
        .take(&way, FullScreenConsent::Denied, TakeRules::default())
        .unwrap_err();
    assert_eq!(err.code(), ErrorCode::Backend);
    assert_eq!(asked.calls.load(Ordering::SeqCst), 1);
}

#[test]
fn the_portal_does_not_take_a_whole_screen_by_id() {
    let (way, asked) = portal(false);
    let permit = FullScreenConsent::Confirmed.require().unwrap();
    let err = way
        .take_screen(fs_module_capture::ScreenId(1), &permit)
        .unwrap_err();
    assert_eq!(err.code(), ErrorCode::NoShotWay);
    assert_eq!(asked.calls.load(Ordering::SeqCst), 0);
}

#[test]
fn the_fake_source_is_still_a_capture_source() {
    // the portal does not replace the source port: the listed way keeps working beside it
    assert!(FakeSource::standard().screens().is_ok());
}
