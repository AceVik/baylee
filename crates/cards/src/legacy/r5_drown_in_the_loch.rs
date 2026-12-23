//! Drown in the Loch as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::DROWN_IN_THE_LOCH,
    oracle_id = "0f264e5b-264e-4e97-9a8d-8ae1d6a286ce",
    scryfall_id = "eb7b9762-740b-4c1c-a411-20dbf023aea5",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue]),
    faces = &[face!(
        name = "Drown in the Loch",
        mana_cost = mana!("{U}{B}"),
        types = TypeSet::INSTANT,
    ),],
);
