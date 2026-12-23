//! Solitary Confinement as rules revision 5 holds it: a stub. Fixed in revision
//! 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it holds.
//! Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SOLITARY_CONFINEMENT,
    oracle_id = "d41ab41d-07c8-4f6d-be5e-7aec9f5f6365",
    scryfall_id = "b9031a7f-8821-443c-9c9d-552fb25b2101",
    color_identity = ColorSet::from_slice(&[Color::White]),
    faces = &[face!(
        name = "Solitary Confinement",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::ENCHANTMENT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
