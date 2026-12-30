//! Darling of the Masses before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::DARLING_OF_THE_MASSES,
    oracle_id = "96818698-c104-48f4-b73f-c8722d1d1be4",
    scryfall_id = "52aa9815-6b47-4c80-87c7-4277166ea0df",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Darling of the Masses",
        mana_cost = mana!("{2}{G}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELF, subtypes::creature::CITIZEN],
        power = Some(2),
        toughness = Some(4),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::CITIZEN),
                Filter::Another,
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPT(1, 0)
        ),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[Effect::CreateToken {
                token: &generated_tokens::CITIZEN_1_1_WHITE_GREEN
            }]
        ),
    ],
);
