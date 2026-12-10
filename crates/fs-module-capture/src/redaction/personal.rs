//! Submenus that show personal names (recent files, accounts ...).
//!
//! Pattern: Strategy - same shape as `DenyNames` (a list of names, blacken and skip below), its own name and its own
//! list (card PS-5 ships the raw names; this crate only takes them).

use super::name_list::NameList;
use super::redaction::{Redaction, RedactionName, Wish};
use super::subject::RedactionSubject;

/// Blackens a personal submenu and does not walk it.
#[derive(Debug, Clone)]
pub struct PersonalSubmenus {
    names: NameList,
}

impl PersonalSubmenus {
    /// Its name in the profiles.
    pub const NAME: RedactionName = RedactionName::new("PersonalSubmenus");

    /// The redaction over a list.
    #[must_use]
    pub fn new(names: NameList) -> Self {
        PersonalSubmenus { names }
    }
}

impl Redaction for PersonalSubmenus {
    fn name(&self) -> RedactionName {
        Self::NAME
    }

    fn wish(&self, subject: &dyn RedactionSubject) -> Wish {
        match subject.name() {
            Some(name) if self.names.lists(name) => Wish::BlackenAndSkipBelow,
            _ => Wish::Leave,
        }
    }
}
