//! Retraced Image as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::RETRACED_IMAGE,
    oracle_id = "a97f2f2a-5a8c-4f8a-99d1-83ebc4b0bdba",
    scryfall_id = "c62fa778-ce44-4a3e-958a-91dfe5398944",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    faces = &[face!(
        name = "Retraced Image",
        mana_cost = mana!("{U}"),
        types = TypeSet::SORCERY,
    ),],
);
