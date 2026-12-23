//! Falling Timber as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::FALLING_TIMBER,
    oracle_id = "4ea19457-97ef-4ac8-b67c-41be1109ca73",
    scryfall_id = "6e54c84d-ccc9-4c52-b02c-e0392e8fe447",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    faces = &[face!(
        name = "Falling Timber",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::INSTANT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
