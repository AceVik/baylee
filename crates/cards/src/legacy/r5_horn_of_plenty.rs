//! Horn of Plenty as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::HORN_OF_PLENTY,
    oracle_id = "72d3b499-dbff-4631-b6e3-0a292b39d527",
    scryfall_id = "d5e04462-1d10-47df-b456-211dd0a87891",
    faces = &[face!(
        name = "Horn of Plenty",
        mana_cost = mana!("{6}"),
        types = TypeSet::ARTIFACT,
    ),],
);
