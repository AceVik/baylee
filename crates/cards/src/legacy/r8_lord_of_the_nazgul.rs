//! Lord of the Nazgûl before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::Or(&[
    Filter::And(&[Filter::HasType(TypeSet::INSTANT), Filter::ControlledByYou]),
    Filter::And(&[Filter::HasType(TypeSet::SORCERY), Filter::ControlledByYou]),
]);

static ANIMATE_ALL2: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::WRAITH),
    Filter::ControlledByYou,
]);

static CHECK3: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::WRAITH),
    Filter::ControlledByYou,
]);

card!(
    index = index::LORD_OF_THE_NAZGUL,
    oracle_id = "2e94bfb2-9f7d-43af-8995-6cd5ffb15b21",
    scryfall_id = "41e3d118-8f97-4c68-acff-2f90a055af5b",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Lord of the Nazgûl",
        mana_cost = mana!("{3}{U}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::WRAITH, subtypes::creature::NOBLE],
        power = Some(4),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::WRAITH),
                Filter::ControlledByYou
            ]),
            Modifier::ProtectionFrom(&Filter::RingBearer)
        ),
        triggered!(
            Trigger::SpellCast(&TRIGGER1),
            &[
                Effect::CreateToken {
                    token: &generated_tokens::WRAITH_3_3_BLACK_MENACE
                },
                Effect::IfCondition {
                    condition: Condition::ControlCount(&CHECK3, 9),
                    then: &[Effect::continuous(
                        &ANIMATE_ALL2,
                        Modifier::SetPT(9, 9),
                        Duration::UntilEndOfTurn
                    )],
                    otherwise: &[]
                }
            ]
        ),
    ],
);
