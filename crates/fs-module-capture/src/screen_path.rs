//! How a picture came to be on the screen: "Help > About", "Menu > File > Open".
//!
//! Pattern: Value Object – parse once at the edge (`parse`), then it is always valid.
//! The steps are free text in the language of the program that was photographed; the order
//! is the order of the clicks.

use crate::error::{CaptureError, ErrorCode, Result};

/// The separator in the written form of a path.
const SEPARATOR: &str = " > ";

/// The steps that led to a screen, in order. Never empty, no step is empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScreenPath {
    steps: Vec<String>,
}

impl ScreenPath {
    /// Reads the written form `Help > About`: steps divided by `>`, each trimmed.
    ///
    /// # Errors
    ///
    /// `BadScreenPath` when there is no step, a step is empty, or a step holds a control character or the separator `>`.
    pub fn parse(text: &str) -> Result<Self> {
        Self::from_steps(text.split('>').map(str::trim))
    }

    /// Builds a path from its steps.
    ///
    /// # Errors
    ///
    /// `BadScreenPath` when there is no step, a step is empty, or a step holds a control character or the separator `>`.
    pub fn from_steps<'a>(steps: impl IntoIterator<Item = &'a str>) -> Result<Self> {
        let steps: Vec<String> = steps.into_iter().map(|s| s.trim().to_owned()).collect();
        if steps.is_empty() {
            return Err(bad("a screen path needs at least one step"));
        }
        if steps.iter().any(String::is_empty) {
            return Err(bad("a step of the screen path is empty"));
        }
        if steps.iter().any(|s| s.chars().any(char::is_control)) {
            return Err(bad("a step of the screen path holds a control character"));
        }
        if steps.iter().any(|s| s.contains('>')) {
            return Err(bad("a step of the screen path holds the separator `>`"));
        }
        Ok(ScreenPath { steps })
    }

    /// The steps, in the order of the clicks.
    #[must_use]
    pub fn steps(&self) -> &[String] {
        &self.steps
    }

    /// The written form, `Help > About`; `parse` reads it back.
    #[must_use]
    pub fn written(&self) -> String {
        self.steps.join(SEPARATOR)
    }
}

fn bad(why: &str) -> CaptureError {
    CaptureError::new(ErrorCode::BadScreenPath, why.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_written_form_reads_back() {
        let p = ScreenPath::parse("Help > About").unwrap();
        assert_eq!(p.steps(), ["Help", "About"]);
        assert_eq!(p.written(), "Help > About");
        assert_eq!(ScreenPath::parse(&p.written()).unwrap(), p);
    }

    #[test]
    fn one_step_is_a_path() {
        assert_eq!(ScreenPath::parse(" Start ").unwrap().written(), "Start");
    }

    #[test]
    fn empty_or_broken_paths_are_refused() {
        for text in [
            "",
            "  ",
            "Help >",
            "> About",
            "Help >  > About",
            "Help > Ab\tout",
        ] {
            let e = ScreenPath::parse(text).unwrap_err();
            assert_eq!(e.code(), ErrorCode::BadScreenPath, "{text:?}");
        }
    }

    #[test]
    fn a_step_with_the_separator_is_refused_so_the_written_form_always_reads_back() {
        let e = ScreenPath::from_steps(["File", "Save > As"]).unwrap_err();
        assert_eq!(e.code(), ErrorCode::BadScreenPath);
        let ok = ScreenPath::from_steps(["File", "Save as"]).unwrap();
        assert_eq!(ScreenPath::parse(&ok.written()).unwrap(), ok);
    }
}
