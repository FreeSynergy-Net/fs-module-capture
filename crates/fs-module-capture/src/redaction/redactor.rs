//! Places the blackening and paints it.
//!
//! Pattern: Facade over a Strategy registry - the walker tells the redactor about every node (`judge`) and, with the
//! judgements, the picture (`blacken`). The fail-closed rule lives here, once.

use crate::image::Image;

use super::judgement::{Cover, Judgement, Subtree};
use super::margin::Margin;
use fs_lib_a11y::Rect;

use super::placement::{Identity, Placement};
use super::strategy::{Redaction, Wish};
use super::subject::{RedactionBranch, RedactionSubject, RedactionTree};
use super::whole_window::WholeWindow;

/// The redactions of one profile, the margin and the fallback.
#[derive(Debug)]
pub struct Redactor {
    redactions: Vec<Box<dyn Redaction>>,
    margin: Margin,
    fallback: WholeWindow,
    placement: Box<dyn Placement>,
}

/// What became of a picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Blackened {
    /// Painted; the picture may be encoded.
    Done,
    /// Do not write the picture; the index says why.
    Dropped(super::judgement::DropReason),
}

impl Redactor {
    pub(crate) fn new(
        redactions: Vec<Box<dyn Redaction>>,
        margin: Margin,
        fallback: WholeWindow,
    ) -> Self {
        Redactor {
            redactions,
            margin,
            fallback,
            placement: Box::new(Identity),
        }
    }

    /// The same redactor with another placement seam (scale, decoration and popup origin).
    #[must_use]
    pub fn with_placement(mut self, placement: Box<dyn Placement>) -> Self {
        self.placement = placement;
        self
    }

    /// The whole job on one picture: walks the tree from the root, judges every node, and paints before the picture
    /// is encoded. Nobody can skip a node or hand over a partial list.
    ///
    /// A node that a redaction wants blackened is covered together with everything below it: every descendant is
    /// covered at its own place too (a popup, a combo list or an overflow may lie outside the parent's box), and a
    /// descendant without a place drops the picture. Fail closed: no place, an empty place for the node itself, or a
    /// place wholly outside the picture also drop it.
    ///
    /// An incomplete walk (limits reached, a child that could not be read) drops the picture with the same reason
    /// from data: a node that was never read cannot be judged, and the unseen one may be a password field.
    pub fn redact(&self, image: &mut Image, tree: &dyn RedactionTree) -> Blackened {
        if !tree.complete() {
            return Blackened::Dropped(self.fallback.reason().clone());
        }
        let mut judgements = Vec::new();
        if let Err(reason) = self.gather(tree.root(), Subtree::Walk, &mut judgements) {
            return Blackened::Dropped(reason);
        }
        self.blacken(image, &judgements)
    }

    fn gather(
        &self,
        branch: &dyn RedactionBranch,
        under: Subtree,
        out: &mut Vec<Judgement>,
    ) -> Result<(), super::judgement::DropReason> {
        let subject = branch.subject();
        let judgement = match under {
            Subtree::Walk => self.judge(subject),
            Subtree::Skip => self.cover_below(subject),
        };
        if let Judgement::Unplaceable(reason) = judgement {
            return Err(reason);
        }
        let next = if judgement.subtree() == Subtree::Skip {
            Subtree::Skip
        } else {
            under
        };
        out.push(judgement);
        for child in branch.below() {
            self.gather(child, next, out)?;
        }
        Ok(())
    }

    /// A node below a blackened one: covered at its own place; an invisible one (no area) needs nothing; none known: unplaceable.
    fn cover_below(&self, subject: &dyn RedactionSubject) -> Judgement {
        let Some(place) = self.placed(subject) else {
            return Judgement::Unplaceable(self.fallback.reason().clone());
        };
        match self.margin.grow(place) {
            Some(grown) => Judgement::Cover(Cover::new(grown, Subtree::Skip)),
            None => Judgement::Leave,
        }
    }

    /// The place of the node in picture pixels; `None` when the platform gave none or it cannot be mapped.
    fn placed(&self, subject: &dyn RedactionSubject) -> Option<Rect> {
        self.placement.map(subject, subject.bounds()?)
    }

    fn judge(&self, subject: &dyn RedactionSubject) -> Judgement {
        let wanted = self
            .redactions
            .iter()
            .any(|r| r.wish(subject) == Wish::BlackenAndSkipBelow);
        if !wanted {
            return Judgement::Leave;
        }
        match self
            .placed(subject)
            .and_then(|place| self.margin.grow(place))
        {
            Some(place) => Judgement::Cover(Cover::new(place, Subtree::Skip)),
            None => Judgement::Unplaceable(self.fallback.reason().clone()),
        }
    }

    fn blacken(&self, image: &mut Image, judgements: &[Judgement]) -> Blackened {
        let mut covers = Vec::new();
        for judgement in judgements {
            match judgement {
                Judgement::Leave => {}
                Judgement::Unplaceable(reason) => return Blackened::Dropped(reason.clone()),
                Judgement::Cover(cover) => covers.push(cover),
            }
        }
        if covers.iter().any(|c| !image.touches(c.place)) {
            return Blackened::Dropped(self.fallback.reason().clone());
        }
        for cover in covers {
            image.black(cover.place);
        }
        Blackened::Done
    }

    /// The names of the redactions in force, for the index.
    #[must_use]
    pub fn names(&self) -> Vec<super::strategy::RedactionName> {
        self.redactions.iter().map(|r| r.name()).collect()
    }
}

#[cfg(test)]
mod tests;
