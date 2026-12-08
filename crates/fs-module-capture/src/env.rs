//! What a way is told about the session it would run in.
//!
//! Pattern: Value Object – the facts of the session, read once at the outer edge.

/// The session a [`ShotWay`](crate::ShotWay) is asked about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ShotEnv {
    wayland: bool,
}

impl ShotEnv {
    /// Reads the environment variables of this process.
    #[must_use]
    pub fn from_system() -> Self {
        ShotEnv::from_vars(|name| std::env::var(name).ok())
    }

    /// Like [`ShotEnv::from_system`], with your own look-up (tests).
    #[must_use]
    pub fn from_vars(var: impl Fn(&str) -> Option<String>) -> Self {
        let set = |name| var(name).is_some_and(|v| !v.is_empty());
        let kind = var("XDG_SESSION_TYPE");
        ShotEnv {
            wayland: set("WAYLAND_DISPLAY") || kind.as_deref() == Some("wayland"),
        }
    }

    /// Is this a Wayland session?
    #[must_use]
    pub fn is_wayland(&self) -> bool {
        self.wayland
    }
}
