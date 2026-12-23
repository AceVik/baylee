//! Nightshade Seer as rules revision 5 holds it: played in part, with a printed
//! sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::NIGHTSHADE_SEER,
    oracle_id = "9bcf66d0-8a4d-4c57-b4de-4cc35399465e",
    scryfall_id = "e2262467-1354-4aec-84a2-21916c44b9ef",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Partial(
        "variable-count hand reveal (reveal any number of black cards from your hand and scale -X/-X by the number revealed) is unsupported; plays as a 1/1 Human Wizard body"
    ),
    faces = &[face!(
        name = "Nightshade Seer",
        mana_cost = mana!("{3}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
        power = Some(1),
        toughness = Some(1),
    ),],
);
