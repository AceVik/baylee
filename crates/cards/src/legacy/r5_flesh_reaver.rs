//! Flesh Reaver as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::FLESH_REAVER,
    oracle_id = "a143fdfe-f1aa-4eab-8c81-8c72a4dc1695",
    scryfall_id = "e3dc6a91-ca13-45da-ba65-8fbb16c159c0",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    faces = &[face!(
        name = "Flesh Reaver",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::PHYREXIAN, subtypes::creature::HORROR],
        power = Some(4),
        toughness = Some(4),
    ),],
);
