//! The fail-closed answer: the whole picture is dropped.
//!
//! Pattern: Null Object turned around (the safe answer) - used by the `Redactor` when a node that must be blackened has
//! no usable place; it carries the name of the reason text (data).

use super::judgement::DropReason;
use super::strategy::RedactionName;

/// The picture is not written at all; the index says why.
#[derive(Debug, Clone)]
pub struct WholeWindow {
    reason: DropReason,
}

impl WholeWindow {
    /// Its name in the profiles.
    pub const NAME: RedactionName = RedactionName::new("WholeWindow");

    /// With the reason text of the shipped data.
    #[must_use]
    pub fn new(reason: DropReason) -> Self {
        WholeWindow { reason }
    }

    /// The reason for the index line.
    #[must_use]
    pub fn reason(&self) -> &DropReason {
        &self.reason
    }
}
