//! Thirsting Bloodlord before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::THIRSTING_BLOODLORD,
    oracle_id = "b04ba676-a1f5-4216-9d93-3c475b504bfa",
    scryfall_id = "599e8ed3-4341-4373-8871-2768a90d98c1",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Thirsting Bloodlord",
        mana_cost = mana!("{2}{B}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::VAMPIRE],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[static_ability!(
        Filter::And(&[
            Filter::CREATURE,
            Filter::HasSubtype(subtypes::creature::VAMPIRE),
            Filter::Another,
            Filter::ControlledByYou
        ]),
        Modifier::ModifyPT(1, 1)
    ),],
);
