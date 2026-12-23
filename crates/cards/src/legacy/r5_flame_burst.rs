//! Flame Burst as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::FLAME_BURST,
    oracle_id = "37e44e1c-481d-4f5d-b76b-036f40e9124e",
    scryfall_id = "64bbd438-7df2-4d7b-88ad-4531ebaf3931",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    faces = &[face!(
        name = "Flame Burst",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::INSTANT,
    ),],
);
