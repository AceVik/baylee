//! Wheel and Deal as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::WHEEL_AND_DEAL,
    oracle_id = "a7c6f07c-3cc3-4271-bbc7-9f7d5bbed3e8",
    scryfall_id = "61f50a1a-f3d0-4fcf-bd32-0e173b0d3247",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    faces = &[face!(
        name = "Wheel and Deal",
        mana_cost = mana!("{3}{U}"),
        types = TypeSet::INSTANT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
