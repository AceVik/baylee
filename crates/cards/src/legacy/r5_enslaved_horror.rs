//! Enslaved Horror as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ENSLAVED_HORROR,
    oracle_id = "f7920a2c-d14a-4ed6-8341-96751322f4e7",
    scryfall_id = "dffca723-360d-48de-a0a8-32288627f3df",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    faces = &[face!(
        name = "Enslaved Horror",
        mana_cost = mana!("{3}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HORROR],
        power = Some(4),
        toughness = Some(4),
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
