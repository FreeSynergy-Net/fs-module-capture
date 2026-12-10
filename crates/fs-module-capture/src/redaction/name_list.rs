//! A list of structure names.
//!
//! Pattern: Value Object - names compared without case and surrounding blanks; the content is data of a profile.

use std::collections::BTreeSet;

/// Structure names (menus, buttons, dialogs, tabs) a redaction looks for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NameList(BTreeSet<String>);

fn fold(name: &str) -> String {
    name.trim().to_lowercase()
}

impl NameList {
    /// The list of these names (edge of data: a profile, the shipped file).
    pub fn of<I, S>(names: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        NameList(
            names
                .into_iter()
                .map(|n| fold(n.as_ref()))
                .filter(|n| !n.is_empty())
                .collect(),
        )
    }

    /// Whether the name is on the list.
    #[must_use]
    pub fn lists(&self, name: &str) -> bool {
        self.0.contains(&fold(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_without_case_and_blanks() {
        let list = NameList::of(["Recent Files", " "]);
        assert!(list.lists("  recent files"));
        assert!(!list.lists("Open"));
        assert!(!list.lists(""));
    }
}
