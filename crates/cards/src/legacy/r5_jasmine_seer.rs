//! Jasmine Seer as rules revision 5 holds it: played in part, with a printed
//! sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::JASMINE_SEER,
    oracle_id = "d934a7f0-eb46-4a2c-b0fd-e3071e23da4a",
    scryfall_id = "a6641dd2-5b9c-4089-8a71-a3a1a9c29f8b",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Partial(
        "variable-count hand reveal (reveal any number of white cards from your hand and gain 2 life per card revealed) is unsupported; plays as a 1/1 Human Wizard body"
    ),
    faces = &[face!(
        name = "Jasmine Seer",
        mana_cost = mana!("{3}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
        power = Some(1),
        toughness = Some(1),
    ),],
);
