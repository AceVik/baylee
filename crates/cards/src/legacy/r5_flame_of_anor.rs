//! Flame of Anor as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::FLAME_OF_ANOR,
    oracle_id = "ecd49d85-9c8c-4cc9-9a83-072ecd433677",
    scryfall_id = "04779a7e-b453-48b9-b392-6d6fd0b8d283",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::Blue]),
    faces = &[face!(
        name = "Flame of Anor",
        mana_cost = mana!("{1}{U}{R}"),
        types = TypeSet::INSTANT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
