//! The floor: a password field is always blackened.
//!
//! Pattern: Strategy - the redaction that no profile can leave out (the catalog always adds it).

use fs_lib_a11y::Kind;

use super::redaction::{Redaction, RedactionName, Wish};
use super::subject::RedactionSubject;

/// Blackens every password field. Whether a node is one is what `fs-lib-a11y` says (its own floor), not a list here.
#[derive(Debug, Clone, Copy, Default)]
pub struct PasswordRole;

impl PasswordRole {
    /// Its name in the profiles.
    pub const NAME: RedactionName = RedactionName::new("PasswordRole");
}

impl Redaction for PasswordRole {
    fn name(&self) -> RedactionName {
        Self::NAME
    }

    fn wish(&self, subject: &dyn RedactionSubject) -> Wish {
        if subject.kind() == Kind::Password {
            Wish::BlackenAndSkipBelow
        } else {
            Wish::Leave
        }
    }
}
