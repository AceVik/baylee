//! Glittering Lion as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::GLITTERING_LION,
    oracle_id = "549e6de7-56e9-4f5c-8c88-30e446bc53bb",
    scryfall_id = "ab4be296-33a6-46b1-9748-5b0d335f40ee",
    color_identity = ColorSet::from_slice(&[Color::White]),
    faces = &[face!(
        name = "Glittering Lion",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::CAT],
        power = Some(2),
        toughness = Some(2),
    ),],
);
