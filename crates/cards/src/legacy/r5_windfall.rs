//! Windfall as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::WINDFALL,
    oracle_id = "08becc07-28bc-4a2f-a6b0-28a2998d2f50",
    scryfall_id = "9ce7113b-08f7-4584-b65f-a7b5caa90c2f",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    faces = &[face!(
        name = "Windfall",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::SORCERY,
    ),],
);
