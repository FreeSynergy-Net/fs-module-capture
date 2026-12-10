//! Nodes whose structure name is on a list: blackened, and not walked below.
//!
//! Pattern: Strategy - ONE object (a name plus a list); the deny list and the personal submenus are two entries
//! of the catalog over the same code. The lists are data (profile `capture.deny`, card PS-5).

use super::name_list::NameList;
use super::redaction::{Redaction, RedactionName, Wish};
use super::subject::RedactionSubject;

/// Blackens a node named on its list and skips what is below it.
#[derive(Debug, Clone)]
pub struct NamedNodes {
    name: RedactionName,
    names: NameList,
}

impl NamedNodes {
    /// Name in the profiles of the deny list.
    pub const DENY: RedactionName = RedactionName::new("DenyNames");
    /// Name in the profiles of the personal submenus (recent files, accounts ...).
    pub const PERSONAL: RedactionName = RedactionName::new("PersonalSubmenus");

    /// The redaction of this name over a list.
    #[must_use]
    pub fn new(name: RedactionName, names: NameList) -> Self {
        NamedNodes { name, names }
    }
}

impl Redaction for NamedNodes {
    fn name(&self) -> RedactionName {
        self.name
    }

    fn wish(&self, subject: &dyn RedactionSubject) -> Wish {
        match subject.name() {
            Some(name) if self.names.lists(name) => Wish::BlackenAndSkipBelow,
            _ => Wish::Leave,
        }
    }
}
