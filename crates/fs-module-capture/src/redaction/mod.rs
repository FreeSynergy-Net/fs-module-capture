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
mod deny_names;
mod judgement;
mod margin;
mod name_list;
mod password;
mod personal;
mod redaction;
mod redactor;
mod subject;
mod whole_window;

pub use catalog::RedactionCatalog;
pub use content_roles::ContentRoles;
pub use data::RedactionData;
pub use deny_names::DenyNames;
pub use judgement::{Cover, DropReason, Judgement, Subtree};
pub(crate) use margin::GrownPlace;
pub use margin::Margin;
pub use name_list::NameList;
pub use password::PasswordRole;
pub use personal::PersonalSubmenus;
pub use redaction::{Redaction, RedactionName, Wish};
pub use redactor::{Blackened, Redactor};
pub use subject::RedactionSubject;
pub use whole_window::WholeWindow;
