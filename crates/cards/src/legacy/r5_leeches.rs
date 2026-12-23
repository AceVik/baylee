//! Leeches as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::LEECHES,
    oracle_id = "0a265cb5-47c7-4e06-9030-602e17bedae5",
    scryfall_id = "a6028e2c-486b-40f8-8b74-7150eb72b9f1",
    color_identity = ColorSet::from_slice(&[Color::White]),
    faces = &[face!(
        name = "Leeches",
        mana_cost = mana!("{1}{W}{W}"),
        types = TypeSet::SORCERY,
    ),],
);
