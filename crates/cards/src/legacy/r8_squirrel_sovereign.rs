//! Squirrel Sovereign before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SQUIRREL_SOVEREIGN,
    oracle_id = "f43d1ea5-8127-4b64-a87b-ee5cc9b9e9fa",
    scryfall_id = "8f739d55-30d6-4879-872a-82c6778113de",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Squirrel Sovereign",
        mana_cost = mana!("{1}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SQUIRREL, subtypes::creature::NOBLE],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[static_ability!(
        Filter::And(&[
            Filter::CREATURE,
            Filter::HasSubtype(subtypes::creature::SQUIRREL),
            Filter::Another,
            Filter::ControlledByYou
        ]),
        Modifier::ModifyPT(1, 1)
    ),],
);
