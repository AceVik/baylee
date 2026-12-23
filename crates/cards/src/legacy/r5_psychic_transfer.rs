//! Psychic Transfer as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::PSYCHIC_TRANSFER,
    oracle_id = "5554d422-6513-4c7e-866d-9d5f0403fc80",
    scryfall_id = "ac6d7d5a-697b-4251-bc18-4dcfe0aa5cc6",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    faces = &[face!(
        name = "Psychic Transfer",
        mana_cost = mana!("{4}{U}"),
        types = TypeSet::SORCERY,
    ),],
);
