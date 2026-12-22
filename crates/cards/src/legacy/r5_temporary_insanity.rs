//! Temporary Insanity as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::TEMPORARY_INSANITY,
    oracle_id = "4f9c66f9-f5d4-499d-9325-e779e6612bca",
    scryfall_id = "d37747ce-d532-469b-9963-ad25c95a8361",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    faces = &[face!(
        name = "Temporary Insanity",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::INSTANT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
