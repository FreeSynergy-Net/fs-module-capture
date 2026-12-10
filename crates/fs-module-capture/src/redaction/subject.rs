//! A node as a redaction sees it.
//!
//! Pattern: Adapter - the node of `fs-lib-a11y` (which cannot be built outside that crate) behind a small
//! read-only trait, so every redaction is testable and no redaction reaches for more than it needs.

use fs_lib_a11y::{Branch, Kind, Rect, Snapshot, UiNode};

/// What a redaction may know about a node: what it is, its structure name (if the profile read one) and its place.
pub trait RedactionSubject {
    /// What the node is.
    fn kind(&self) -> Kind;
    /// The role word of the platform.
    fn role(&self) -> &str;
    /// The structure name, where one was read.
    fn name(&self) -> Option<&str>;
    /// The place inside the window; `None` when the platform gave none.
    fn bounds(&self) -> Option<Rect>;
}

impl RedactionSubject for UiNode<'_> {
    fn kind(&self) -> Kind {
        UiNode::kind(self)
    }
    fn role(&self) -> &str {
        UiNode::role(self)
    }
    fn name(&self) -> Option<&str> {
        UiNode::name(self)
    }
    fn bounds(&self) -> Option<Rect> {
        UiNode::bounds(self)
    }
}

/// A node with what is below it, as the redactor walks it.
///
/// Pattern: Composite (read side) - the tree of `fs-lib-a11y` behind a trait, so the redactor owns the whole walk.
pub trait RedactionBranch {
    /// The node.
    fn subject(&self) -> &dyn RedactionSubject;
    /// Its children.
    fn below(&self) -> Vec<&dyn RedactionBranch>;
}

impl RedactionBranch for Branch<'_> {
    fn subject(&self) -> &dyn RedactionSubject {
        &self.node
    }
    fn below(&self) -> Vec<&dyn RedactionBranch> {
        self.children
            .iter()
            .map(|c| c as &dyn RedactionBranch)
            .collect()
    }
}

/// A whole walk of a foreign window: its root and whether every node was read.
///
/// Pattern: Adapter - the `Snapshot` of `fs-lib-a11y` behind a trait. A tree that was cut short (limits reached, a
/// child that could not be read) may hide a password field that was never seen, so the redactor refuses it.
pub trait RedactionTree {
    /// The root of the walk.
    fn root(&self) -> &dyn RedactionBranch;
    /// Whether every node was read; `false` when the walk was cut short.
    fn complete(&self) -> bool;
}

impl RedactionTree for Snapshot<'_> {
    fn root(&self) -> &dyn RedactionBranch {
        &self.root
    }
    fn complete(&self) -> bool {
        !self.incomplete
    }
}
