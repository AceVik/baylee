//! Electryte as rules revision 5 holds it: a stub. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ELECTRYTE,
    oracle_id = "5ff0c25f-4593-460b-9d7f-d9c37f135a18",
    scryfall_id = "85c3d04f-4010-4db3-9e4e-afa8116b263d",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Partial(
        "The DSL cannot restrict the combat-damage recipient to this creature's defending player; the damage trigger is omitted."
    ),
    faces = &[face!(
        name = "Electryte",
        mana_cost = mana!("{3}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::TRILOBITE, subtypes::creature::BEAST],
        power = Some(3),
        toughness = Some(3),
    ),],
    // NOT SUPPORTED: combat damage to this creature's defending player only.
);
