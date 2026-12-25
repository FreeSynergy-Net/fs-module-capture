//! The kind of consent a take really had, and the setting that refuses a take without the operating system's consent.

use fs_module_capture::{
    CaptureSource, ConsentKind, ErrorCode, FakeSource, FullScreenConsent, Image, ListedWay,
    PortalAsk, PortalRequest, PortalWay, Result, ScreenId, ScreenInfo, ScreenPermit, ShotWay,
    TakeRules, WayName, WindowId, WindowInfo,
};

/// An X11-like source: real pixels with nobody asked (fixed pictures stand in for them).
struct X11Like;

impl CaptureSource for X11Like {
    fn consent_kind(&self) -> ConsentKind {
        ConsentKind::None
    }
    fn screens(&self) -> Result<Vec<ScreenInfo>> {
        FakeSource::standard().screens()
    }
    fn windows(&self) -> Result<Vec<WindowInfo>> {
        FakeSource::standard().windows()
    }
    fn capture_screen(&self, id: ScreenId, permit: &ScreenPermit) -> Result<Image> {
        FakeSource::standard().capture_screen(id, permit)
    }
    fn capture_window(&self, id: WindowId) -> Result<Image> {
        FakeSource::standard().capture_window(id)
    }
}

struct Dialog;

impl PortalAsk for Dialog {
    fn ask(&self, _request: &PortalRequest) -> Result<Image> {
        Image::solid(4, 3, [1, 2, 3, 255])
    }
}

const STRICT: TakeRules = TakeRules {
    refuse_takes_without_os_consent: true,
};

#[test]
fn each_source_reports_its_kind() {
    assert_eq!(X11Like.consent_kind(), ConsentKind::None);
    assert_eq!(FakeSource::standard().consent_kind(), ConsentKind::Fake);
    assert_eq!(PortalWay::new(Dialog).consent_kind(), ConsentKind::OsDialog);
    let way = ListedWay::new(WayName::new("x11"), X11Like);
    assert_eq!(way.consent_kind(), ConsentKind::None);
}

#[cfg(feature = "xcap")]
#[test]
fn the_xcap_source_has_no_consent() {
    assert_eq!(
        fs_module_capture::XcapSource.consent_kind(),
        ConsentKind::None
    );
}

#[test]
fn a_take_returns_the_kind_that_was_really_given() {
    let way = PortalWay::new(Dialog);
    let row = way.windows().unwrap().remove(0);
    let taken = row
        .take(&way, FullScreenConsent::Denied, TakeRules::default())
        .unwrap();
    assert_eq!(taken.consent_kind, ConsentKind::OsDialog);
    let way = ListedWay::new(WayName::new("x11"), X11Like);
    let row = way.windows().unwrap().remove(0);
    let taken = row
        .take(&way, FullScreenConsent::Denied, TakeRules::default())
        .unwrap();
    assert_eq!(taken.consent_kind, ConsentKind::None);
}

#[test]
fn the_setting_refuses_a_source_without_consent_and_the_default_does_not() {
    assert!(!TakeRules::default().refuse_takes_without_os_consent);
    let way = ListedWay::new(WayName::new("x11"), X11Like);
    let window = way.windows().unwrap().remove(0);
    let err = window
        .take(&way, FullScreenConsent::Denied, STRICT)
        .unwrap_err();
    assert_eq!(err.code(), ErrorCode::NoOsConsent);
    assert_eq!(err.code().as_str(), "E_NO_OS_CONSENT");
    let screen = way.screens().unwrap().remove(0);
    let err = screen
        .take(&way, FullScreenConsent::Confirmed, STRICT)
        .unwrap_err();
    assert_eq!(err.code(), ErrorCode::NoOsConsent);
    assert!(window
        .take(&way, FullScreenConsent::Denied, TakeRules::default())
        .is_ok());
}

#[test]
fn the_setting_lets_a_system_dialog_through() {
    let way = PortalWay::new(Dialog);
    let row = way.windows().unwrap().remove(0);
    let taken = row.take(&way, FullScreenConsent::Denied, STRICT).unwrap();
    assert_eq!(taken.consent_kind, ConsentKind::OsDialog);
}

#[test]
fn the_texts_and_the_setting_exist_in_both_languages() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let settings = std::fs::read_to_string(root.join("catalog/settings.toml")).unwrap();
    assert!(settings.contains("module.capture.refuse-takes-without-os-consent"));
    for lang in ["en", "de"] {
        let texts = std::fs::read_to_string(root.join(format!("texts/{lang}.mf2"))).unwrap();
        for key in [
            "capture.consent.x11-none",
            "setting-label-module.capture.refuse-takes-without-os-consent",
            "setting-about-module.capture.refuse-takes-without-os-consent",
        ] {
            assert!(texts.contains(&format!("{key} = ")), "{lang}: {key}");
        }
    }
}
