//! Leeching Licid as rules revision 5 holds it: played in part, with a printed
//! sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::LEECHING_LICID,
    oracle_id = "bcb5af89-a304-4de0-86af-b3f4cfabafc4",
    scryfall_id = "27bffefb-23c0-4d03-b716-b1a7eff39a05",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Partial(
        "Only the 1/1 creature body is supported; the Aura transformation, termination payment and attached-controller upkeep damage are unsupported."
    ),
    faces = &[face!(
        name = "Leeching Licid",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::LICID],
        power = Some(1),
        toughness = Some(1),
    ),],
    // NOT SUPPORTED: the Licid transformation and attached-controller upkeep damage.
    abilities = &[],
);
