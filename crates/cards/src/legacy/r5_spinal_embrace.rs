//! Spinal Embrace as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SPINAL_EMBRACE,
    oracle_id = "4cf3fb65-9107-428a-8853-029ec97112b5",
    scryfall_id = "cd12b2d6-3940-4d47-8c76-ae73b8a14b15",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue]),
    faces = &[face!(
        name = "Spinal Embrace",
        mana_cost = mana!("{3}{U}{U}{B}"),
        types = TypeSet::INSTANT,
    ),],
);
