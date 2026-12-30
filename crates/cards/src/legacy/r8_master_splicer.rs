//! Master Splicer before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MASTER_SPLICER,
    oracle_id = "9e0c5919-aed6-4d98-85c8-2658be78bdf0",
    scryfall_id = "8cf185b3-2285-41cf-97a5-4226c68d044e",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Master Splicer",
        mana_cost = mana!("{3}{W}"),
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
            Modifier::ModifyPT(1, 1)
        ),
    ],
);
