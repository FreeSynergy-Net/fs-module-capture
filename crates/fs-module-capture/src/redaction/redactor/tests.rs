//! Unit tests of the redactor (own file so the redactor stays small).
//!
//! Pattern: Test Fixture - small stub nodes and trees stand in for a foreign window, so each rule is checked alone.

use fs_lib_a11y::{Kind, Rect};

use crate::redaction::{
    NameList, NamedNodes, PasswordRole, RedactionCatalog, RedactionData, RedactionName,
    RedactionSubject, RedactionTree,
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

impl RedactionTree for Tree {
    fn root(&self) -> &dyn RedactionBranch {
        self
    }
    fn complete(&self) -> bool {
        true
    }
}

/// A walk that was cut short.
struct Cut(Tree);

impl RedactionTree for Cut {
    fn root(&self) -> &dyn RedactionBranch {
        &self.0
    }
    fn complete(&self) -> bool {
        false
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

#[test]
fn an_incomplete_walk_drops_the_picture_and_paints_nothing() {
    let r = redactor(&[]);
    let mut img = Image::solid(40, 40, [255; 4]).unwrap();
    // the password field itself was read, but the walk was cut short elsewhere: still dropped, nothing painted
    let tree = Cut(Tree(
        Node(Kind::Password, "password text", None, place(10, 10)),
        vec![],
    ));
    assert_eq!(
        r.redact(&mut img, &tree),
        Blackened::Dropped(r.fallback.reason().clone())
    );
    assert!(img.rgba().iter().all(|b| *b == 255));
}
