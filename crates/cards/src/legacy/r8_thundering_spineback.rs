//! Thundering Spineback before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::THUNDERING_SPINEBACK,
    oracle_id = "c9db31d7-00cf-4200-a11f-74cc2d9e843e",
    scryfall_id = "0c65d26e-b529-43ba-9e6e-82aed27cbbfc",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Thundering Spineback",
        mana_cost = mana!("{5}{G}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DINOSAUR],
        power = Some(5),
        toughness = Some(5),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::DINOSAUR),
                Filter::Another,
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPT(1, 1)
        ),
        activated!(
            cost!("{5}{G}"),
            &[Effect::CreateToken {
                token: &generated_tokens::DINOSAUR_3_3_GREEN_TRAMPLE
            }]
        ),
    ],
);
