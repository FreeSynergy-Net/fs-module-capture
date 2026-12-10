//! The trait of every redaction.
//!
//! Pattern: Strategy - one object per kind of thing to blacken; the registry is the [`crate::RedactionCatalog`].

use std::fmt;

use super::subject::RedactionSubject;

/// The name of a redaction as a profile lists it (`PasswordRole`, `DenyNames` ...).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RedactionName(&'static str);

impl RedactionName {
    /// A name known at compile time.
    #[must_use]
    pub const fn new(name: &'static str) -> Self {
        RedactionName(name)
    }

    /// The name as text.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        self.0
    }
}

impl fmt::Display for RedactionName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

/// What a redaction wants for one node. Closed set of two: a node is blackened together with everything below it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wish {
    /// Not this redaction's business.
    Leave,
    /// Blacken the node and everything below it.
    BlackenAndSkipBelow,
}

/// One kind of thing that is blackened before a picture is written.
pub trait Redaction: fmt::Debug + Send + Sync {
    /// Its name in the profiles.
    fn name(&self) -> RedactionName;

    /// Tell the redaction about a node; it answers what it wants done with it.
    fn wish(&self, subject: &dyn RedactionSubject) -> Wish;
}
