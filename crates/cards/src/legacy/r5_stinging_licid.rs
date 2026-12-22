//! Stinging Licid as rules revision 5 holds it: played in part, with a printed
//! sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::STINGING_LICID,
    oracle_id = "c6e48eaf-02f8-43b3-90bf-970d4e412fa6",
    scryfall_id = "807227d7-2eb2-4d47-bb3c-9d1ec9befeb7",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Partial(
        "Licid Aura transformation, special action to end it, and the enchanted creature becoming tapped trigger are not supported; only the 1/1 body is played."
    ),
    faces = &[face!(
        name = "Stinging Licid",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::LICID],
        power = Some(1),
        toughness = Some(1),
    ),],
    // NOT SUPPORTED: Licid Aura transformation, special action to end it, and the enchanted creature becoming tapped trigger are not supported; only the 1/1 body is played.
);
