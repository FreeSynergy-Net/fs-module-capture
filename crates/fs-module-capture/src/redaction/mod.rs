//! Redaction of a picture before it is encoded (photo session, card PS-3).
//!
//! Pattern: Strategy in a Registry - every [`Redaction`] says which nodes of a foreign window it wants
//! blackened; the [`RedactionCatalog`] turns the names a profile lists into the objects, the [`Redactor`]
//! places them (with a margin) and paints. Deviation: placing and painting are common to all, so they
//! sit once in the [`Redactor`]; a strategy only answers yes or no. Reason: a new kind of redaction is a new
//! object, and the fail-closed rule (a node that must be blackened but has no place drops the whole
//! picture) can never be forgotten by one of them.
//!
//! The place of a node is the `Rect` of `fs-lib-a11y` (window-relative); nothing here copies it.

mod catalog;
mod content_roles;
mod data;
mod judgement;
mod margin;
mod name_list;
mod named_nodes;
mod password;
mod placement;
mod redactor;
mod strategy;
mod subject;
mod whole_window;

pub use catalog::RedactionCatalog;
pub use content_roles::ContentRoles;
pub use data::RedactionData;
pub use judgement::{Cover, DropReason, Judgement, Subtree};
pub(crate) use margin::GrownPlace;
pub use margin::Margin;
pub use name_list::NameList;
pub use named_nodes::NamedNodes;
pub use password::PasswordRole;
pub use placement::{Identity, Placement, Scale, ScaledAndShifted};
pub use redactor::{Blackened, Redactor};
pub use strategy::{Redaction, RedactionName, Wish};
pub use subject::{RedactionBranch, RedactionSubject, RedactionTree};
pub use whole_window::WholeWindow;
