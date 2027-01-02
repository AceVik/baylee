//! Shifting Sliver as rules revision 9 holds it: a creature type names
//! creatures only, and not kindred permanents. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static BLOCKER1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::HasSubtype(subtypes::creature::SLIVER)),
]);

card!(
    index = index::SHIFTING_SLIVER,
    oracle_id = "6a262f53-2eea-45d0-8189-9222d66f1b52",
    scryfall_id = "c1d3b30b-d4c4-4f60-a7b3-e8854bd203d5",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Shifting Sliver",
        mana_cost = mana!("{3}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SLIVER],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[static_ability!(
        Filter::And(&[
            Filter::CREATURE,
            Filter::HasSubtype(subtypes::creature::SLIVER)
        ]),
        Modifier::CantBeBlockedBy(&BLOCKER1)
    ),],
);
