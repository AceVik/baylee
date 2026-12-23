//! Cornered Market as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::CORNERED_MARKET,
    oracle_id = "1784bbaa-67b1-4bd1-bf77-53da2bfbf7fc",
    scryfall_id = "0d4f3c1d-d25e-4263-ab2b-19534c852678",
    color_identity = ColorSet::from_slice(&[Color::White]),
    faces = &[face!(
        name = "Cornered Market",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::ENCHANTMENT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
