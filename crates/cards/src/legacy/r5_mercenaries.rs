//! Mercenaries as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MERCENARIES,
    oracle_id = "9d96671c-7a98-48ec-b479-bc451e18264d",
    scryfall_id = "7b28762d-1ab7-460e-b433-27f5fa858959",
    color_identity = ColorSet::from_slice(&[Color::White]),
    faces = &[face!(
        name = "Mercenaries",
        mana_cost = mana!("{3}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::MERCENARY],
        power = Some(3),
        toughness = Some(3),
    ),],
);
