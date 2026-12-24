//! Tangle Wire as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::TANGLE_WIRE,
    oracle_id = "c4ea0931-43e0-4214-9e0b-213eee3a7e69",
    scryfall_id = "ad62f313-8a8a-4ffa-ada2-b12b76288729",
    faces = &[face!(
        name = "Tangle Wire",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
    ),],
);
