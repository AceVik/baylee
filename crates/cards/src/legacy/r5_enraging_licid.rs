//! Enraging Licid as rules revision 5 holds it: played in part, with a printed
//! sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ENRAGING_LICID,
    oracle_id = "5ec9f317-887a-4e08-a165-e7cf15eb071d",
    scryfall_id = "fb7bff44-36e1-4855-aa2d-5c7bd6bf6f10",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Partial(
        "Only the 1/1 creature body is supported; changing into an attached Aura, losing the activation and paying to end the effect is unsupported."
    ),
    faces = &[face!(
        name = "Enraging Licid",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::LICID],
        power = Some(1),
        toughness = Some(1),
    ),],
    // NOT SUPPORTED: the Licid transformation and its linked haste grant.
    abilities = &[],
);
