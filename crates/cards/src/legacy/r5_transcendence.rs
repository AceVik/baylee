//! Transcendence as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::TRANSCENDENCE,
    oracle_id = "f9279f8f-3d19-4f5b-b194-cb8c65313b7e",
    scryfall_id = "84e8bee2-9e3d-493c-a937-645bf3dcf0db",
    color_identity = ColorSet::from_slice(&[Color::White]),
    faces = &[face!(
        name = "Transcendence",
        mana_cost = mana!("{3}{W}{W}{W}"),
        types = TypeSet::ENCHANTMENT,
    ),],
);
