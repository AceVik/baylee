//! Jeweled Amulet as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::JEWELED_AMULET,
    oracle_id = "e2ad4b4d-d5fe-4a64-9b40-296c8fc8bcce",
    scryfall_id = "d3656079-0b27-4169-a792-2629eff8ea56",
    faces = &[face!(
        name = "Jeweled Amulet",
        mana_cost = mana!("{0}"),
        types = TypeSet::ARTIFACT,
    ),],
);
