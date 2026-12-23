//! Wormfang Crab as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::WORMFANG_CRAB,
    oracle_id = "4216f9ce-bdd9-4213-8c3f-e2ef4cd848f9",
    scryfall_id = "dcf56dcf-ec1a-4298-8644-1fe248443b7e",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    faces = &[face!(
        name = "Wormfang Crab",
        mana_cost = mana!("{3}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::NIGHTMARE, subtypes::creature::CRAB],
        power = Some(3),
        toughness = Some(6),
    ),],
);
