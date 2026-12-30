//! Imperious Perfect before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::IMPERIOUS_PERFECT,
    oracle_id = "3fa71348-fa4d-4f39-a451-cf1570591991",
    scryfall_id = "83b4a09f-ea53-42b4-a41a-4299192a6fd3",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Imperious Perfect",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELF, subtypes::creature::WARRIOR],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::ELF),
                Filter::Another,
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPT(1, 1)
        ),
        activated!(
            cost!("{G}", TapSelf),
            &[Effect::CreateToken {
                token: &generated_tokens::ELF_WARRIOR_1_1_GREEN
            }]
        ),
    ],
);
