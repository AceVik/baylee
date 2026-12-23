//! Time Stretch as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::TIME_STRETCH,
    oracle_id = "72e56963-a9dd-44dc-a4d3-992b4d89dd28",
    scryfall_id = "9dc791fd-d49c-4c66-b8fb-6b54ce842e90",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    faces = &[face!(
        name = "Time Stretch",
        mana_cost = mana!("{8}{U}{U}"),
        types = TypeSet::SORCERY,
    ),],
);
