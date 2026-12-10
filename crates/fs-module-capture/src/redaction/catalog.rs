//! The registry of redactions by name.
//!
//! Pattern: Registry - a profile lists names; the catalog builds the objects. A new kind of redaction is one more entry.
//! `PasswordRole` is added to every selection (the floor); an unknown name refuses the selection (fail closed).

use std::collections::BTreeMap;

use crate::error::{CaptureError, ErrorCode, Result};

use super::content_roles::ContentRoles;
use super::data::RedactionData;
use super::margin::Margin;
use super::name_list::NameList;
use super::named_nodes::NamedNodes;
use super::password::PasswordRole;
use super::redactor::Redactor;
use super::strategy::{Redaction, RedactionName};
use super::whole_window::WholeWindow;

type Make = Box<dyn Fn() -> Box<dyn Redaction> + Send + Sync>;

/// Redactions by name.
pub struct RedactionCatalog {
    makers: BTreeMap<&'static str, Make>,
    data: RedactionData,
}

impl std::fmt::Debug for RedactionCatalog {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RedactionCatalog")
            .field("names", &self.makers.keys().collect::<Vec<_>>())
            .finish_non_exhaustive()
    }
}

impl RedactionCatalog {
    /// The standard four, over the shipped data. The lists of deny names and personal submenus come from the
    /// profile (`capture.deny`) and from card PS-5; this crate takes them as given.
    #[must_use]
    pub fn standard(data: RedactionData, deny: NameList, personal: NameList) -> Self {
        let roles = data.content_roles().clone();
        let mut catalog = RedactionCatalog {
            makers: BTreeMap::new(),
            data,
        };
        catalog.register(PasswordRole::NAME, || Box::new(PasswordRole));
        catalog.register(NamedNodes::DENY, move || {
            Box::new(NamedNodes::new(NamedNodes::DENY, deny.clone()))
        });
        catalog.register(ContentRoles::NAME, move || {
            Box::new(ContentRoles::new(roles.clone()))
        });
        catalog.register(NamedNodes::PERSONAL, move || {
            Box::new(NamedNodes::new(NamedNodes::PERSONAL, personal.clone()))
        });
        catalog
    }

    /// Adds a redaction under its name (a replacement of the same name wins).
    pub(crate) fn register(
        &mut self,
        name: RedactionName,
        make: impl Fn() -> Box<dyn Redaction> + Send + Sync + 'static,
    ) {
        self.makers.insert(name.as_str(), Box::new(make));
    }

    /// The name a profile wrote, as the catalog's own name (edge: text from data becomes an object once).
    ///
    /// # Errors
    ///
    /// `UnknownRedaction` when no redaction has this name.
    pub fn name(&self, text: &str) -> Result<RedactionName> {
        self.makers
            .get_key_value(text)
            .map(|(known, _)| RedactionName::new(known))
            .ok_or_else(|| {
                CaptureError::new(
                    ErrorCode::UnknownRedaction,
                    format!("no redaction named {text}"),
                )
            })
    }

    /// The redactor for the names a profile lists. `PasswordRole` is always in it; `WholeWindow` is the fallback
    /// and is no entry of a list.
    ///
    /// # Errors
    ///
    /// `UnknownRedaction` when a name is not in the catalog.
    pub fn select(&self, names: &[RedactionName]) -> Result<Redactor> {
        self.select_with(names, Margin::pixels(0))
    }

    /// Like `select`, with the margin a profile asks for: the shipped margin is the floor, a profile may raise it, never lower it.
    ///
    /// # Errors
    ///
    /// `UnknownRedaction` when a name is not in the catalog.
    pub fn select_with(&self, names: &[RedactionName], asked: Margin) -> Result<Redactor> {
        let mut chosen: Vec<Box<dyn Redaction>> = vec![Box::new(PasswordRole)];
        for name in names {
            if *name == PasswordRole::NAME {
                continue;
            }
            let make = self.makers.get(name.as_str()).ok_or_else(|| {
                CaptureError::new(
                    ErrorCode::UnknownRedaction,
                    format!("no redaction named {name}"),
                )
            })?;
            if chosen.iter().all(|c| c.name() != *name) {
                chosen.push(make());
            }
        }
        Ok(Redactor::new(
            chosen,
            self.data.margin().raised_to(asked),
            WholeWindow::new(self.data.dropped().clone()),
        ))
    }
}
