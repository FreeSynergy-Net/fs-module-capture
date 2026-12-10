//! Nodes whose structure name is on the deny list.
//!
//! Pattern: Strategy - the list is data of the profile `capture.deny`.

use super::name_list::NameList;
use super::redaction::{Redaction, RedactionName, Wish};
use super::subject::RedactionSubject;

/// Blackens a node named on the list and skips what is below it.
#[derive(Debug, Clone)]
pub struct DenyNames {
    names: NameList,
}

impl DenyNames {
    /// Its name in the profiles.
    pub const NAME: RedactionName = RedactionName::new("DenyNames");

    /// The redaction over a list.
    #[must_use]
    pub fn new(names: NameList) -> Self {
        DenyNames { names }
    }
}

impl Redaction for DenyNames {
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
