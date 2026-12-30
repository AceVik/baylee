//! Blade Splicer before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::BLADE_SPLICER,
    oracle_id = "194166ad-0179-42a3-86b9-ba7f322ec576",
    scryfall_id = "3dac9526-388d-487e-a790-066f83050794",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Blade Splicer",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[
            subtypes::creature::PHYREXIAN,
            subtypes::creature::HUMAN,
            subtypes::creature::ARTIFICER
        ],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::CreateToken {
                token: &generated_tokens::PHYREXIAN_GOLEM_ARTIFACT_3_3
            }]
        ),
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::GOLEM),
                Filter::ControlledByYou
            ]),
            Modifier::AddKeyword(KeywordSet::FIRST_STRIKE)
        ),
    ],
);
