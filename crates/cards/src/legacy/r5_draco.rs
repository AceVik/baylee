//! Draco as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::DRACO,
    oracle_id = "6157ade6-9037-4339-869b-493fdee71dcf",
    scryfall_id = "212e3edb-62f1-4680-884f-70323547f8ad",
    faces = &[face!(
        name = "Draco",
        mana_cost = mana!("{16}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::DRAGON],
        power = Some(9),
        toughness = Some(9),
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
