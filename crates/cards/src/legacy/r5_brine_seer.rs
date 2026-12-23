//! Brine Seer as rules revision 5 holds it: played in part, with a printed
//! sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::BRINE_SEER,
    oracle_id = "64c88c94-3a9d-4fd4-b58c-4d2167c2b8d5",
    scryfall_id = "2f6e5575-b004-417f-9366-6ba7840a79e7",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Partial(
        "revealing any number of blue hand cards and counting only the revealed cards is unsupported"
    ),
    faces = &[face!(
        name = "Brine Seer",
        mana_cost = mana!("{3}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
        power = Some(1),
        toughness = Some(1),
    ),],
    // NOT SUPPORTED: revealing any number of blue hand cards and counting only the revealed cards is unsupported.
);
