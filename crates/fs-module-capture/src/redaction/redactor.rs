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
use super::subject::{RedactionBranch, RedactionSubject};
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
    pub fn redact(&self, image: &mut Image, root: &dyn RedactionBranch) -> Blackened {
        let mut judgements = Vec::new();
        if let Err(reason) = self.gather(root, Subtree::Walk, &mut judgements) {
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
mod tests {
    use fs_lib_a11y::{Kind, Rect};

    use crate::redaction::{
        NameList, NamedNodes, PasswordRole, RedactionCatalog, RedactionData, RedactionName,
        RedactionSubject,
    };

    use super::*;
    use crate::redaction::Margin;

    struct Node(Kind, &'static str, Option<&'static str>, Option<Rect>);

    impl RedactionSubject for Node {
        fn kind(&self) -> Kind {
            self.0
        }
        fn role(&self) -> &str {
            self.1
        }
        fn name(&self) -> Option<&str> {
            self.2
        }
        fn bounds(&self) -> Option<Rect> {
            self.3
        }
    }

    fn redactor(names: &[RedactionName]) -> Redactor {
        RedactionCatalog::standard(
            RedactionData::shipped().unwrap(),
            NameList::of(["Secret"]),
            NameList::of(["Recent Files"]),
        )
        .select(names)
        .unwrap()
    }

    #[allow(clippy::unnecessary_wraps, reason = "the node field is an Option")]
    fn place(x: i32, y: i32) -> Option<Rect> {
        Some(Rect {
            x,
            y,
            width: 4,
            height: 4,
        })
    }

    #[test]
    fn the_password_floor_runs_without_being_listed() {
        let r = redactor(&[]);
        let mut img = Image::solid(40, 40, [255; 4]).unwrap();
        let j = r.judge(&Node(Kind::Password, "password text", None, place(10, 10)));
        assert_eq!(r.blacken(&mut img, &[j]), Blackened::Done);
        // inside the place and inside the margin: black; far away: untouched
        assert_eq!(&img.rgba()[(11 * 40 + 11) * 4..][..4], &[0, 0, 0, 255]);
        assert_eq!(&img.rgba()[(11 * 40 + 6) * 4..][..4], &[0, 0, 0, 255]);
        assert_eq!(&img.rgba()[(11 * 40 + 30) * 4..][..4], &[255; 4]);
    }

    #[test]
    fn a_node_that_must_go_black_without_a_place_drops_the_picture() {
        let r = redactor(&[]);
        let mut img = Image::solid(10, 10, [255; 4]).unwrap();
        let j = r.judge(&Node(Kind::Password, "password text", None, None));
        assert!(matches!(j, Judgement::Unplaceable(_)));
        assert!(matches!(r.blacken(&mut img, &[j]), Blackened::Dropped(_)));
        assert!(img.rgba().iter().all(|b| *b == 255));
    }

    #[test]
    fn a_place_outside_the_picture_is_unplaceable() {
        let r = redactor(&[]);
        let mut img = Image::solid(10, 10, [255; 4]).unwrap();
        let j = r.judge(&Node(
            Kind::Password,
            "password text",
            None,
            place(500, 500),
        ));
        assert!(matches!(r.blacken(&mut img, &[j]), Blackened::Dropped(_)));
    }

    #[test]
    fn listed_names_are_blackened_and_not_walked_below_only_when_the_profile_lists_the_redaction() {
        let node = Node(Kind::Menu, "menu", Some("secret"), place(2, 2));
        assert_eq!(redactor(&[]).judge(&node), Judgement::Leave);
        let j = redactor(&[NamedNodes::DENY]).judge(&node);
        assert_eq!(j.subtree(), Subtree::Skip);
        assert!(matches!(j, Judgement::Cover(_)));
    }

    #[test]
    fn an_unknown_name_refuses_the_selection() {
        let catalog = RedactionCatalog::standard(
            RedactionData::shipped().unwrap(),
            NameList::default(),
            NameList::default(),
        );
        let e = catalog.select(&[RedactionName::new("Nope")]).unwrap_err();
        assert_eq!(e.code(), crate::ErrorCode::UnknownRedaction);
        assert!(catalog.select(&[PasswordRole::NAME]).is_ok());
        // the edge parse: real names resolve, a misspelling is refused
        assert_eq!(
            catalog.name("PersonalSubmenus").unwrap(),
            NamedNodes::PERSONAL
        );
        assert_eq!(
            catalog.name("Nope").unwrap_err().code(),
            crate::ErrorCode::UnknownRedaction
        );
        let both = catalog
            .select(&[NamedNodes::DENY, NamedNodes::PERSONAL])
            .unwrap();
        assert_eq!(both.names().len(), 3);
    }

    struct Tree(Node, Vec<Tree>);

    impl RedactionBranch for Tree {
        fn subject(&self) -> &dyn RedactionSubject {
            &self.0
        }
        fn below(&self) -> Vec<&dyn RedactionBranch> {
            self.1.iter().map(|c| c as &dyn RedactionBranch).collect()
        }
    }

    fn menu_with_child(child: Node) -> Tree {
        Tree(
            Node(Kind::Application, "application", None, None),
            vec![Tree(
                Node(Kind::Menu, "menu", Some("secret"), place(2, 2)),
                vec![Tree(child, vec![])],
            )],
        )
    }

    #[test]
    fn a_child_outside_the_parents_box_is_covered_too() {
        let r = redactor(&[NamedNodes::DENY]);
        let mut img = Image::solid(100, 100, [255; 4]).unwrap();
        let tree = menu_with_child(Node(Kind::MenuItem, "menu item", Some("x"), place(60, 60)));
        assert_eq!(r.redact(&mut img, &tree), Blackened::Done);
        assert_eq!(&img.rgba()[(61 * 100 + 61) * 4..][..4], &[0, 0, 0, 255]);
        assert_eq!(&img.rgba()[(30 * 100 + 30) * 4..][..4], &[255; 4]);
    }

    #[test]
    fn a_child_without_a_place_below_a_blackened_node_drops_the_picture() {
        let r = redactor(&[NamedNodes::DENY]);
        let mut img = Image::solid(100, 100, [255; 4]).unwrap();
        let tree = menu_with_child(Node(Kind::MenuItem, "menu item", None, None));
        assert!(matches!(r.redact(&mut img, &tree), Blackened::Dropped(_)));
        assert!(img.rgba().iter().all(|b| *b == 255));
    }

    #[test]
    fn a_placement_seam_moves_the_black_box_and_a_profile_cannot_lower_the_margin() {
        use crate::redaction::{Scale, ScaledAndShifted};
        let catalog = RedactionCatalog::standard(
            RedactionData::shipped().unwrap(),
            NameList::default(),
            NameList::default(),
        );
        let seam = ScaledAndShifted::new(Scale::new(2, 1).unwrap(), 10, 10);
        let r = catalog
            .select_with(&[], Margin::pixels(0))
            .unwrap()
            .with_placement(Box::new(seam));
        let mut img = Image::solid(100, 100, [255; 4]).unwrap();
        let tree = Tree(
            Node(Kind::Password, "password text", None, place(10, 10)),
            vec![],
        );
        assert_eq!(r.redact(&mut img, &tree), Blackened::Done);
        // place 10..14 scaled to 20..28, shifted to 30..38, plus the shipped margin of 6 (a request for 0 did not lower it)
        assert_eq!(&img.rgba()[(34 * 100 + 25) * 4..][..4], &[0, 0, 0, 255]);
        assert_eq!(&img.rgba()[(34 * 100 + 15) * 4..][..4], &[255; 4]);
    }
}
