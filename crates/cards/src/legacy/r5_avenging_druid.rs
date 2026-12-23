//! Avenging Druid as rules revision 5 holds it: played in part, with a printed
//! sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::AVENGING_DRUID,
    oracle_id = "1f3fb367-60b5-4b36-9604-3064afdac0d9",
    scryfall_id = "fca9fd31-639a-4fbc-84bd-c3078df29c0a",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Partial(
        "Revealing until a land and putting every other revealed card into the graveyard is unsupported; the damage trigger is omitted."
    ),
    faces = &[face!(
        name = "Avenging Druid",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::DRUID],
        power = Some(1),
        toughness = Some(3),
    ),],
    // NOT SUPPORTED: Revealing until a land and putting every other revealed card into the graveyard is unsupported; the damage trigger is omitted.
    abilities = &[],
);
