//! Glittering Lynx as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::GLITTERING_LYNX,
    oracle_id = "890ffe31-642f-46e3-9f09-c744351653b5",
    scryfall_id = "a3f26c7e-c525-4191-a542-b81343ae95bb",
    color_identity = ColorSet::from_slice(&[Color::White]),
    faces = &[face!(
        name = "Glittering Lynx",
        mana_cost = mana!("{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::CAT],
        power = Some(1),
        toughness = Some(1),
    ),],
);
