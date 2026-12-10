//! Content of a live window (text, entries, documents, terminals, cells, file chooser).
//!
//! Pattern: Strategy - the role words are data (`redaction.toml`).

use super::name_list::NameList;
use super::redaction::{Redaction, RedactionName, Wish};
use super::subject::RedactionSubject;

/// Blackens a node whose role word is on the list. The role word is read, never the content.
#[derive(Debug, Clone)]
pub struct ContentRoles {
    roles: NameList,
}

impl ContentRoles {
    /// Its name in the profiles.
    pub const NAME: RedactionName = RedactionName::new("ContentRoles");

    /// The redaction over a list of role words.
    #[must_use]
    pub fn new(roles: NameList) -> Self {
        ContentRoles { roles }
    }
}

impl Redaction for ContentRoles {
    fn name(&self) -> RedactionName {
        Self::NAME
    }

    fn wish(&self, subject: &dyn RedactionSubject) -> Wish {
        if self.roles.lists(subject.role()) {
            Wish::BlackenAndSkipBelow
        } else {
            Wish::Leave
        }
    }
}
