//! Skittish Valesk as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SKITTISH_VALESK,
    oracle_id = "d094f78b-acec-4181-9fee-ca523fb8ccc5",
    scryfall_id = "4cc8a6e6-ed62-4784-ba9a-b1f703fc6119",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    faces = &[face!(
        name = "Skittish Valesk",
        mana_cost = mana!("{6}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::BEAST],
        power = Some(5),
        toughness = Some(5),
    ),],
);
