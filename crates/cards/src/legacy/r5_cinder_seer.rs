//! Cinder Seer as rules revision 5 holds it: played in part, with a printed
//! sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::CINDER_SEER,
    oracle_id = "64b63797-9db0-41fa-b2eb-fbf51de0e337",
    scryfall_id = "d96e7522-e0bc-4e23-8e4b-40a0c28ea986",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Partial(
        "revealing any number of red hand cards and counting only the revealed cards is unsupported"
    ),
    faces = &[face!(
        name = "Cinder Seer",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
        power = Some(1),
        toughness = Some(1),
    ),],
    // NOT SUPPORTED: revealing any number of red hand cards and counting only the revealed cards is unsupported.
);
