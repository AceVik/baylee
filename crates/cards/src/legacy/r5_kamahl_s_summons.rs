//! Kamahl's Summons as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::KAMAHL_S_SUMMONS,
    oracle_id = "8b6ef0a2-cd90-44c8-8f11-e1983f2b1dfd",
    scryfall_id = "0edc37c6-b6a8-424f-95dd-928d03c28542",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    faces = &[face!(
        name = "Kamahl's Summons",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::SORCERY,
    ),],
);
