//! Alloy Golem as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ALLOY_GOLEM,
    oracle_id = "410b7faf-365c-4b73-a64d-bddbe49cfded",
    scryfall_id = "1fb6d6a1-9d71-405b-9c93-1a7f06c67abd",
    faces = &[face!(
        name = "Alloy Golem",
        mana_cost = mana!("{6}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::GOLEM],
        power = Some(4),
        toughness = Some(4),
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
