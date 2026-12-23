//! Clear the Land as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::CLEAR_THE_LAND,
    oracle_id = "4604c729-8d2d-4b2b-a95c-5245563637e6",
    scryfall_id = "b87f3579-f314-4207-a02c-14e9cb269b47",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    faces = &[face!(
        name = "Clear the Land",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::SORCERY,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
