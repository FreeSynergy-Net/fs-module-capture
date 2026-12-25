//! Screenshots of screens and windows, collected in a session folder and
//! bundled as ZIP. Built with help from Claude (AI).
//!
//! The picture source is the trait [`CaptureSource`]. The `xcap` adapter
//! (feature `xcap`, opt-in) is one implementation; `FakeSource`
//! (feature `testing`, never a default, a compile error in a release build) delivers fixed pictures for tests. No type of the backend appears in this API.
//!
//! [`ShotWays`] picks, per session, the one [`ShotWay`] that gets the pixels; [`ListedWay`] is a
//! way over any [`CaptureSource`].
//!
//! ```
//! # #[cfg(feature = "testing")] {
//! use fs_module_capture::{FakeSource, CaptureSource, FullScreenConsent, Session};
//! # let dir = std::env::temp_dir().join(format!("fs-module-capture-doc-{}", std::process::id()));
//! let source = FakeSource::standard();
//! let mut session = Session::open(&dir).unwrap();
//! let primary = source.primary_screen().unwrap();
//! let entry = session.add_screen(&source, primary.id, FullScreenConsent::Confirmed).unwrap();
//! assert_eq!(entry.nr, 1);
//! # std::fs::remove_dir_all(&dir).unwrap();
//! # }
//! ```

#![forbid(unsafe_code)]

// The fixed-picture source must never reach a shipped build: a release build with `testing` does not compile.
#[cfg(all(feature = "testing", not(debug_assertions)))]
compile_error!(
    "the feature `testing` (the fake picture source) must not be enabled in a release build"
);

mod choice;
mod consent;
mod env;
mod error;
mod facts;
#[cfg(feature = "testing")]
mod fake;
mod folder;
mod image;
mod index;
mod listed;
mod naming;
mod no_follow;
mod png_io;
mod portal;
#[cfg(all(feature = "portal", unix))]
mod portal_ashpd;
mod private;
#[cfg(feature = "session")]
mod redaction;
mod screen_path;
mod session;
mod source;
mod way;
#[cfg(feature = "xcap")]
mod xcap_source;
mod zipper;

pub use choice::{ChoiceKey, ScreenChoice, ShotChoice, WindowChoice};
pub use consent::{
    ConsentKind, FullScreenConsent, ScreenPermit, TakeRules, Taken, FULL_SCREEN_WARNING,
};
pub use env::ShotEnv;
pub use error::{CaptureError, ErrorCode, Result};
pub use facts::{AppName, PixelSize, ScreenName, ShotFacts, WindowTitle};
#[cfg(feature = "testing")]
pub use fake::FakeSource;
pub use folder::{default_folder, folder_from};
pub use image::Image;
pub use index::{format_index, parse_index, Entry, Kind, INDEX_FILE, INDEX_MAX_BYTES};
pub use listed::ListedWay;
pub use naming::{capture_file_name, compact_stamp, slug, MAX_SLUG_LEN};
pub use png_io::encode_png;
pub use portal::{PortalAsk, PortalRequest, PortalWay};
#[cfg(all(feature = "portal", unix))]
pub use portal_ashpd::AshpdPortal;
#[cfg(feature = "session")]
pub use redaction::{
    Blackened, ContentRoles, Cover, DropReason, Identity, Judgement, Margin, NameList, NamedNodes,
    PasswordRole, Placement, Redaction, RedactionBranch, RedactionCatalog, RedactionData,
    RedactionName, RedactionSubject, RedactionTree, Redactor, Scale, ScaledAndShifted, Subtree,
    WholeWindow, Wish,
};
pub use screen_path::ScreenPath;
pub use session::{Session, MAX_PICTURE_BYTES};
pub use source::{CaptureSource, ScreenId, ScreenInfo, WindowId, WindowInfo};
pub use way::{ShotWay, ShotWays, WayName};
#[cfg(feature = "xcap")]
pub use xcap_source::XcapSource;
