//! Hunted Ghoul as rules revision 9 holds it: a creature type names creatures
//! only, and not kindred permanents. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static BLOCKER1: Filter = Filter::And(&[Filter::CREATURE, Filter::This]);

card!(
    index = index::HUNTED_GHOUL,
    oracle_id = "12827076-450d-42b1-98ca-9f9279a539fc",
    scryfall_id = "bb443cf7-70bd-4df7-b446-107e099c19e3",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Hunted Ghoul",
        mana_cost = mana!("{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ZOMBIE],
        power = Some(1),
        toughness = Some(2),
    ),],
    abilities = &[static_ability!(
        Filter::And(&[
            Filter::CREATURE,
            Filter::HasSubtype(subtypes::creature::HUMAN)
        ]),
        Modifier::CantBeBlockedBy(&BLOCKER1)
    ),],
);
