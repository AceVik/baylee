//! `face!` as a card file meets it: from another crate, which is also the
//! only place it can be used (`rare.rs` makes one of its macros).

use baylee_cards_dsl::prelude::*;
use baylee_cards_dsl::{ManaCost, RareFace, TypeSet, face, mana};
use std::ptr;

static PLAIN: FaceDef = face!(
    name = "Plain",
    mana_cost = mana!("{1}{W}"),
    types = TypeSet::CREATURE,
    power = Some(1),
    toughness = Some(1),
    delve = true,
);

static RARE: FaceDef = face!(
    flashback = Some(mana!("{2}{R}")),
    name = "Rare",
    madness = Some(cost!("{R}", PayLife(2))),
    types = TypeSet::SORCERY,
    flashback_parts = &[CostPart::SacrificeSelf],
    convoke = true
);

/// Every plain face points at one empty value and brings none of its own,
/// which is all of the saving.
#[test]
fn plain_faces_share_one_empty_rare_face() {
    assert!(ptr::eq(PLAIN.rare, RareFace::NONE));
    assert!(ptr::eq(face!(name = "Another").rare, RareFace::NONE));
    assert!(ptr::eq(FaceDef::DEFAULT.rare, RareFace::NONE));
    assert!(!ptr::eq(RARE.rare, RareFace::NONE));
    assert!(PLAIN.flashback.is_none() && PLAIN.morph_parts.is_empty());
    assert_eq!(
        format!("{:?}", RareFace::NONE),
        format!("{:?}", RareFace::DEFAULT)
    );
}

/// The fields of both kinds stand in one list, in any order, and each is
/// where a reader looks for it.
#[test]
fn a_face_sorts_its_fields_by_name() {
    assert_eq!(PLAIN.name, "Plain");
    assert_eq!(PLAIN.mana_cost, mana!("{1}{W}"));
    assert_eq!((PLAIN.power, PLAIN.toughness), (Some(1), Some(1)));
    assert!(PLAIN.delve && PLAIN.castable_from_hand);

    assert_eq!(RARE.name, "Rare");
    assert_eq!(RARE.types, TypeSet::SORCERY);
    assert_eq!(RARE.mana_cost, ManaCost::ZERO);
    assert!(RARE.convoke && !RARE.delve);
    assert_eq!(RARE.flashback, Some(mana!("{2}{R}")));
    assert_eq!(RARE.flashback_parts, [CostPart::SacrificeSelf]);
    assert_eq!(RARE.madness, Some(cost!("{R}", PayLife(2))));
    // What the card does not print it does not have, the others of its kind
    // included.
    assert!(RARE.escape.is_none() && RARE.warp.is_none());
}

/// A face made while the program runs, from values no constant has.
#[test]
fn a_test_builds_a_rare_face_from_what_it_computes() {
    let plots: Vec<ManaCost> = ["{1}", "{2}"].map(ManaCost::parse).into();
    for plot in plots {
        let made = FaceDef {
            name: "Made",
            rare: RareFace {
                plot: Some(plot),
                ..RareFace::DEFAULT
            }
            .leak(),
            ..FaceDef::DEFAULT
        };
        assert_eq!(made.plot, Some(plot));
        assert!(made.dash.is_none());
    }
}
