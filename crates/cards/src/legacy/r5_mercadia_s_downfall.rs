//! Mercadia's Downfall as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::MERCADIA_S_DOWNFALL,
    oracle_id = "2c1201b2-5036-4e68-b36d-cdaf54b4993d",
    scryfall_id = "14507fe6-80a9-4ed4-bf3e-4656f3d377c0",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    faces = &[face!(
        name = "Mercadia's Downfall",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::INSTANT,
    ),],
);
