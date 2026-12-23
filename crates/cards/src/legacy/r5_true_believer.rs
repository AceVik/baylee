//! True Believer as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::TRUE_BELIEVER,
    oracle_id = "5a0cd4dd-2212-4408-819e-0cb7c150418b",
    scryfall_id = "85a9c5c4-47d1-4b87-8cbd-2212ee6c5887",
    color_identity = ColorSet::from_slice(&[Color::White]),
    faces = &[face!(
        name = "True Believer",
        mana_cost = mana!("{W}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::CLERIC],
        power = Some(2),
        toughness = Some(2),
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
