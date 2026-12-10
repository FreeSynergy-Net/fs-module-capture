//! The shipped default data of the redactions.
//!
//! Pattern: Value Object read once at the edge - the file `data/redaction.toml` is parsed here and turned into objects
//! (parse, do not validate); nothing else in the crate holds these facts.

use crate::error::{CaptureError, ErrorCode, Result};

use super::judgement::DropReason;
use super::margin::Margin;
use super::name_list::NameList;

const SHIPPED: &str = include_str!("../../data/redaction.toml");

/// Margin, drop reason and content role words.
#[derive(Debug, Clone)]
pub struct RedactionData {
    margin: Margin,
    dropped: DropReason,
    content_roles: NameList,
}

fn bad(what: &str) -> CaptureError {
    CaptureError::new(ErrorCode::BadRedactionData, what.to_string())
}

impl RedactionData {
    /// The data this package ships.
    ///
    /// # Errors
    ///
    /// `BadRedactionData` when the shipped file is damaged.
    pub fn shipped() -> Result<Self> {
        Self::parse(SHIPPED)
    }

    /// Reads data in the shape of the shipped file.
    ///
    /// # Errors
    ///
    /// `BadRedactionData` when it is not TOML or a field is missing or of the wrong kind.
    pub fn parse(text: &str) -> Result<Self> {
        let table: toml::Table = text
            .parse()
            .map_err(|e: toml::de::Error| bad(&e.to_string()))?;
        let margin = table
            .get("margin")
            .and_then(toml::Value::as_integer)
            .and_then(|m| u32::try_from(m).ok())
            .ok_or_else(|| bad("margin must be a whole number of pixels, not negative"))?;
        let dropped = table
            .get("dropped_reason")
            .and_then(toml::Value::as_str)
            .filter(|t| !t.trim().is_empty())
            .ok_or_else(|| bad("dropped_reason must be a text"))?;
        let roles = table
            .get("content_roles")
            .and_then(toml::Value::as_array)
            .ok_or_else(|| bad("content_roles must be a list of role words"))?
            .iter()
            .map(|v| {
                v.as_str()
                    .ok_or_else(|| bad("a content role must be a text"))
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(RedactionData {
            margin: Margin::pixels(margin),
            dropped: DropReason::new(dropped),
            content_roles: NameList::of(roles),
        })
    }

    /// The margin around every blackened place.
    #[must_use]
    pub fn margin(&self) -> Margin {
        self.margin
    }

    /// The reason of a dropped picture.
    #[must_use]
    pub fn dropped(&self) -> &DropReason {
        &self.dropped
    }

    /// The role words of the content roles.
    #[must_use]
    pub fn content_roles(&self) -> &NameList {
        &self.content_roles
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_file_reads() {
        let d = RedactionData::shipped().unwrap();
        assert!(d.content_roles().lists("Terminal"));
        assert_eq!(d.dropped().text(), "dropped: redaction not placeable");
    }

    #[test]
    fn a_damaged_file_is_refused() {
        for text in [
            "margin = -1\ndropped_reason = \"x\"\ncontent_roles = []",
            "nonsense",
            "margin = 1",
        ] {
            assert_eq!(
                RedactionData::parse(text).unwrap_err().code(),
                ErrorCode::BadRedactionData
            );
        }
    }
}
