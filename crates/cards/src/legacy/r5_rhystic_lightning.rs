//! Rhystic Lightning as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::RHYSTIC_LIGHTNING,
    oracle_id = "f6d371e6-e25e-4820-8cf7-f692a4d9be11",
    scryfall_id = "21ce365e-3002-42e9-aeb5-1b845408271e",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    faces = &[face!(
        name = "Rhystic Lightning",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::INSTANT,
    ),],
);
