//! Skyshroud Cutter as rules revision 5 holds it: played in part, with a
//! printed sentence missing. Fixed in revision 6 (`COMPAT(rules_revision 6)`).
//! A verbatim copy of the definition from before the fix, so a record from
//! before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SKYSHROUD_CUTTER,
    oracle_id = "fbd71691-d0fd-4842-913b-fe6096d509a3",
    scryfall_id = "a558c4f5-a716-4e46-9234-5f84f1bd57aa",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Partial(
        "CostPart has no opponent-life-gain payment for the Forest alternative cost",
    ),
    faces = &[face!(
        name = "Skyshroud Cutter",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::BEAST],
        power = Some(2),
        toughness = Some(2),
    ),],
);
