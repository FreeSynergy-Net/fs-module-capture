//! The ways: which one is picked, and that a choice keeps its rule. Fake sources only.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use fs_module_capture::{
    CaptureSource, ConsentKind, ErrorCode, FakeSource, FullScreenConsent, Image, ListedWay, Result,
    ScreenId, ScreenInfo, ScreenPermit, ShotChoice, ShotEnv, ShotWay, ShotWays, TakeRules, WayName,
    WindowId, WindowInfo,
};

#[derive(Default)]
struct Taken {
    screens: AtomicU32,
    windows: AtomicU32,
}

/// Spy: forwards to a `FakeSource` and counts the calls that take a picture.
struct Spy(Arc<Taken>);

impl CaptureSource for Spy {
    fn consent_kind(&self) -> ConsentKind {
        ConsentKind::Fake
    }
    fn screens(&self) -> Result<Vec<ScreenInfo>> {
        FakeSource::standard().screens()
    }
    fn windows(&self) -> Result<Vec<WindowInfo>> {
        FakeSource::standard().windows()
    }
    fn capture_screen(&self, id: ScreenId, permit: &ScreenPermit) -> Result<Image> {
        self.0.screens.fetch_add(1, Ordering::SeqCst);
        FakeSource::standard().capture_screen(id, permit)
    }
    fn capture_window(&self, id: WindowId) -> Result<Image> {
        self.0.windows.fetch_add(1, Ordering::SeqCst);
        FakeSource::standard().capture_window(id)
    }
}

fn spy() -> (ListedWay<Spy>, Arc<Taken>) {
    let taken = Arc::new(Taken::default());
    let way = ListedWay::new(WayName::new("spy"), Spy(taken.clone()));
    (way, taken)
}

fn counts(t: &Taken) -> (u32, u32) {
    (
        t.screens.load(Ordering::SeqCst),
        t.windows.load(Ordering::SeqCst),
    )
}

fn env(vars: &'static [(&str, &str)]) -> ShotEnv {
    ShotEnv::from_vars(|name| {
        vars.iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| (*v).to_string())
    })
}

fn named(name: &'static str) -> ListedWay<FakeSource> {
    ListedWay::new(WayName::new(name), FakeSource::standard())
}

fn picked(ways: &ShotWays, env: ShotEnv) -> &'static str {
    ways.pick(&env).unwrap().name().as_str()
}

#[test]
fn wayland_is_read_from_either_variable() {
    assert!(!env(&[]).is_wayland());
    assert!(!env(&[("XDG_SESSION_TYPE", "x11")]).is_wayland());
    assert!(!env(&[("WAYLAND_DISPLAY", "")]).is_wayland());
    assert!(env(&[("WAYLAND_DISPLAY", "wayland-0")]).is_wayland());
    assert!(env(&[("XDG_SESSION_TYPE", "wayland")]).is_wayland());
}

#[test]
fn the_first_offered_way_wins() {
    let ways = ShotWays::new()
        .with(named("x11-only").not_on_wayland())
        .with(named("second"))
        .with(named("third"));
    assert_eq!(picked(&ways, env(&[])), "x11-only");
    assert_eq!(
        picked(&ways, env(&[("XDG_SESSION_TYPE", "wayland")])),
        "second"
    );
}

#[test]
fn no_offered_way_is_a_clear_error() {
    let wayland = env(&[("XDG_SESSION_TYPE", "wayland")]);
    for ways in [
        ShotWays::new(),
        ShotWays::new().with(named("x11-only").not_on_wayland()),
    ] {
        let err = ways.pick(&wayland).unwrap_err();
        assert_eq!(err.code(), ErrorCode::NoShotWay);
        assert_eq!(err.code().as_str(), "E_NO_SHOT_WAY");
    }
}

#[cfg(feature = "xcap")]
#[test]
fn the_xcap_way_is_not_offered_on_wayland() {
    // Only the offer is asked: nothing of the real desktop is listed or taken.
    let way = ListedWay::xcap();
    assert_eq!(way.name().as_str(), "xcap");
    assert!(way.offered(&env(&[])));
    assert!(!way.offered(&env(&[("WAYLAND_DISPLAY", "wayland-0")])));
}

#[test]
fn rows_carry_key_and_facts() {
    let way = named("fake");
    let windows = way.windows().unwrap();
    assert_eq!(windows.len(), 3);
    assert_eq!(windows[0].key().as_str(), "window:1");
    let f = windows[0].facts();
    assert_eq!(f.window_title.as_str(), "Notepad - notes.txt");
    assert_eq!(f.app_name.as_str(), "notepad.exe");
    assert_eq!(f.screen_name.as_str(), "");
    assert_eq!((f.size.width, f.size.height), (5, 4));
    let screens = way.screens().unwrap();
    assert_eq!(screens.len(), 2);
    assert_eq!(screens[1].key().as_str(), "screen:2");
    let f = screens[1].facts();
    assert_eq!(f.screen_name.as_str(), "FAKE-2");
    assert_eq!(f.window_title.as_str(), "");
    assert_eq!(f.app_name.as_str(), "");
    assert_eq!((f.size.width, f.size.height), (8, 6));
}

fn take(way: &dyn ShotWay, row: &dyn ShotChoice, consent: FullScreenConsent) -> Result<Image> {
    row.take(way, consent, TakeRules::default())
        .map(|t| t.image)
}

#[test]
fn a_window_needs_no_consent() {
    let (way, taken) = spy();
    let rows = way.windows().unwrap();
    let image = take(&way, rows[1].as_ref(), FullScreenConsent::Denied).unwrap();
    assert_eq!(
        image,
        FakeSource::standard().capture_window(WindowId(2)).unwrap()
    );
    assert_eq!(counts(&taken), (0, 1));
}

#[test]
fn a_minimized_window_is_refused_and_never_captured() {
    let (way, taken) = spy();
    let rows = way.windows().unwrap();
    let err = take(&way, rows[2].as_ref(), FullScreenConsent::Confirmed).unwrap_err();
    assert_eq!(err.code(), ErrorCode::WindowMinimized);
    assert_eq!(counts(&taken), (0, 0));
}

#[test]
fn a_screen_without_consent_is_refused_and_never_captured() {
    let (way, taken) = spy();
    let rows = way.screens().unwrap();
    let err = take(&way, rows[0].as_ref(), FullScreenConsent::Denied).unwrap_err();
    assert_eq!(err.code(), ErrorCode::FullScreenNotConfirmed);
    assert_eq!(counts(&taken), (0, 0));
}

#[test]
fn a_screen_with_consent_is_captured() {
    let (way, taken) = spy();
    let rows = way.screens().unwrap();
    let image = take(&way, rows[1].as_ref(), FullScreenConsent::Confirmed).unwrap();
    assert_eq!((image.width(), image.height()), (8, 6));
    assert_eq!(image.rgba()[1], 2, "the picture of screen 2");
    assert_eq!(counts(&taken), (1, 0));
}

/// A way that names neither windows nor screens keeps the refusals of the port.
#[derive(Debug)]
struct Bare;

impl ShotWay for Bare {
    fn consent_kind(&self) -> ConsentKind {
        ConsentKind::None
    }
    fn name(&self) -> WayName {
        WayName::new("bare")
    }
    fn offered(&self, _env: &ShotEnv) -> bool {
        true
    }
    fn windows(&self) -> Result<Vec<Box<dyn ShotChoice>>> {
        Ok(Vec::new())
    }
    fn screens(&self) -> Result<Vec<Box<dyn ShotChoice>>> {
        Ok(Vec::new())
    }
}

#[test]
fn the_port_refuses_what_a_way_cannot_take() {
    let (listed, _) = spy();
    let window = listed.windows().unwrap();
    let screen = listed.screens().unwrap();
    for row in [&window[0], &screen[0]] {
        let err = row
            .take(&Bare, FullScreenConsent::Confirmed, TakeRules::default())
            .unwrap_err();
        assert_eq!(err.code(), ErrorCode::NoShotWay);
        assert!(err.message().contains("bare"));
        assert!(!err.message().contains("Notepad"), "no title in a refusal");
    }
}
