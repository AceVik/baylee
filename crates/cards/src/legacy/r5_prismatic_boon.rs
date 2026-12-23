//! Prismatic Boon as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::PRISMATIC_BOON,
    oracle_id = "aee5dda1-2181-40d5-9846-85d154e1d5da",
    scryfall_id = "fb774a9b-d29f-4f41-9fb8-a0189205e16f",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::White]),
    faces = &[face!(
        name = "Prismatic Boon",
        mana_cost = mana!("{X}{W}{U}"),
        types = TypeSet::INSTANT,
    ),],
);
