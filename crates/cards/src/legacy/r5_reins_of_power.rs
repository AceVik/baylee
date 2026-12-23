//! Reins of Power as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::REINS_OF_POWER,
    oracle_id = "96381388-1e82-411c-8290-1f3e909d3b5f",
    scryfall_id = "9b5730aa-c74a-4c74-bb1b-a133a3c353ec",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    faces = &[face!(
        name = "Reins of Power",
        mana_cost = mana!("{2}{U}{U}"),
        types = TypeSet::INSTANT,
    ),],
);
