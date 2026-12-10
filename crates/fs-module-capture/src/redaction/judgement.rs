//! What the redactor decides for one node.
//!
//! Pattern: Value Object - the answer of "tell, don't ask": nothing, a place to paint, or a dropped picture.

use super::margin::GrownPlace;

/// Whether the walk may go below a blackened node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Subtree {
    /// Below it may be walked.
    Walk,
    /// Below it is not walked.
    Skip,
}

/// Why a picture is not written: the NAME of a text object (`texts/*.mf2`); the index writer resolves it in its language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropReason(String);

impl DropReason {
    /// The reason by the name of its text (edge of data).
    pub fn new(text_name: impl Into<String>) -> Self {
        DropReason(text_name.into())
    }

    /// The name of the text of the index line.
    #[must_use]
    pub fn text_name(&self) -> &str {
        &self.0
    }
}

/// The decision for one node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Judgement {
    /// Nothing to blacken.
    Leave,
    /// Paint this place (margin included); the walk goes on as `Subtree` says.
    Cover(Cover),
    /// A node must be blackened but cannot be placed: drop the picture.
    Unplaceable(DropReason),
}

/// A place to paint and what the walk does below it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cover {
    pub(crate) place: GrownPlace,
    pub(crate) subtree: Subtree,
}

impl Cover {
    pub(crate) fn new(place: GrownPlace, subtree: Subtree) -> Self {
        Cover { place, subtree }
    }

    /// What the walk does below the node.
    #[must_use]
    pub fn subtree(&self) -> Subtree {
        self.subtree
    }
}

impl Judgement {
    /// Whether the walk may go below the node.
    #[must_use]
    pub fn subtree(&self) -> Subtree {
        match self {
            Judgement::Cover(c) => c.subtree,
            Judgement::Leave => Subtree::Walk,
            Judgement::Unplaceable(_) => Subtree::Skip,
        }
    }
}
