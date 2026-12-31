//! Merfolk Mistbinder before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MERFOLK_MISTBINDER,
    oracle_id = "be56dfea-1ece-4f06-b1cc-d7425b5018b4",
    scryfall_id = "f5c2c19b-2cac-4073-8d02-277cf42ae1ce",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Merfolk Mistbinder",
        mana_cost = mana!("{G}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::MERFOLK, subtypes::creature::SHAMAN],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[static_ability!(
        Filter::And(&[
            Filter::CREATURE,
            Filter::HasSubtype(subtypes::creature::MERFOLK),
            Filter::Another,
            Filter::ControlledByYou
        ]),
        Modifier::ModifyPT(1, 1)
    ),],
);
