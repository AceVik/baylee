//! Palani's Hatcher before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::EGG),
    Filter::ControlledByYou,
]);

static SAC2: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::EGG),
    Filter::ControlledByYou,
]);

card!(
    index = index::PALANI_S_HATCHER,
    oracle_id = "ce6b6869-e4d7-4156-b66d-57fc224e4b20",
    scryfall_id = "86ff73c7-428c-469c-b564-6aa9f4eeca14",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Palani's Hatcher",
        mana_cost = mana!("{3}{R}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DINOSAUR],
        power = Some(5),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::DINOSAUR),
                Filter::Another,
                Filter::ControlledByYou
            ]),
            Modifier::AddKeyword(KeywordSet::HASTE)
        ),
        triggered!(
            Trigger::ETB,
            &[Effect::CreateTokenN {
                token: &generated_tokens::DINOSAUR_EGG_0_1_GREEN,
                amount: Amount::Fixed(2)
            }]
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::CombatBegin,
                whose: PlayerRel::You
            },
            &[
                Effect::SacrificeFilter {
                    who: PlayerRel::You,
                    filter: &SAC2
                },
                Effect::CreateToken {
                    token: &generated_tokens::DINOSAUR_3_3_GREEN
                }
            ],
            condition = Some(Condition::ControlCount(&CHECK1, 1))
        ),
    ],
);
