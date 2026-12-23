//! Orcish Mine as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ORCISH_MINE,
    oracle_id = "a6bfa03e-6317-4550-960b-fbd2a30e521f",
    scryfall_id = "3a630875-b43d-4591-992c-117e1212fa34",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    faces = &[face!(
        name = "Orcish Mine",
        mana_cost = mana!("{1}{R}{R}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
    ),],
);
