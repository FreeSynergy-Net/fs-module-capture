//! The words a shot is described with.
//!
//! Pattern: Value Object – a name with a meaning instead of a bare string.

macro_rules! name {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq, Default)]
        pub struct $name(String);

        impl $name {
            /// Wraps the text the system reported (empty = none).
            #[must_use]
            pub fn new(text: impl Into<String>) -> Self {
                $name(text.into())
            }

            /// The text, for a column or a label.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }
    };
}

name!(
    /// Title of a window.
    WindowTitle
);
name!(
    /// Name of the program that owns a window.
    AppName
);
name!(
    /// Name the system gives a screen.
    ScreenName
);

/// Size in pixels as reported by the backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PixelSize {
    /// Width.
    pub width: u32,
    /// Height.
    pub height: u32,
}

/// What one choice shows about itself and what a record of its shot keeps.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ShotFacts {
    /// Empty for a screen.
    pub window_title: WindowTitle,
    /// Empty for a screen.
    pub app_name: AppName,
    /// Empty for a window.
    pub screen_name: ScreenName,
    /// Size of what would be photographed.
    pub size: PixelSize,
}
