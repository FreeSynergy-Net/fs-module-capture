//! Places the blackening and paints it.
//!
//! Pattern: Facade over a Strategy registry - the walker tells the redactor about every node (`judge`) and, with the
//! judgements, the picture (`blacken`). The fail-closed rule lives here, once.

use crate::image::Image;

use super::judgement::{Cover, Judgement, Subtree};
use super::margin::Margin;
use super::redaction::{Redaction, Wish};
use super::subject::RedactionSubject;
use super::whole_window::WholeWindow;

/// The redactions of one profile, the margin and the fallback.
#[derive(Debug)]
pub struct Redactor {
    redactions: Vec<Box<dyn Redaction>>,
    margin: Margin,
    fallback: WholeWindow,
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
        }
    }

    /// Tell the redactor about a node. Any redaction that wants it blackened makes it a place to paint; a node that
    /// must be blackened but has no usable place makes the whole picture unplaceable.
    #[must_use]
    pub fn judge(&self, subject: &dyn RedactionSubject) -> Judgement {
        let mut subtree = None;
        for redaction in &self.redactions {
            match redaction.wish(subject) {
                Wish::Leave => {}
                Wish::Blacken => {
                    subtree.get_or_insert(Subtree::Walk);
                }
                Wish::BlackenAndSkipBelow => subtree = Some(Subtree::Skip),
            }
        }
        let Some(subtree) = subtree else {
            return Judgement::Leave;
        };
        match subject.bounds().and_then(|place| self.margin.grow(place)) {
            Some(place) => Judgement::Cover(Cover::new(place, subtree)),
            None => Judgement::Unplaceable(self.fallback.reason().clone()),
        }
    }

    /// Paints every place of the judgements black, in memory, before the picture is encoded. A place wholly outside
    /// the picture counts as unplaceable (the frame does not fit), and so does any unplaceable judgement: nothing is
    /// painted then and the picture is dropped.
    pub fn blacken(&self, image: &mut Image, judgements: &[Judgement]) -> Blackened {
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
    pub fn names(&self) -> Vec<super::redaction::RedactionName> {
        self.redactions.iter().map(|r| r.name()).collect()
    }
}

#[cfg(test)]
mod tests {
    use fs_lib_a11y::{Kind, Rect};

    use crate::redaction::{
        DenyNames, NameList, PasswordRole, RedactionCatalog, RedactionData, RedactionName,
        RedactionSubject,
    };

    use super::*;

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
        let j = redactor(&[DenyNames::NAME]).judge(&node);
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
    }
}
