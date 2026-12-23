//! Henry Wu, InGen Geneticist as rules revision 5 holds it: it takes in objects
//! with the type that are no creatures, or creatures of a teammate. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::HasSubtype(subtypes::creature::HUMAN)),
]);

card!(
    index = index::HENRY_WU_IN_GEN_GENETICIST,
    oracle_id = "d94a792f-a48b-4181-b656-86fe452a4875",
    scryfall_id = "5b67d302-ddaa-4627-adc8-86bb665f69ad",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Green, Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Henry Wu, InGen Geneticist",
        mana_cost = mana!("{B}{G}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SCIENTIST],
        power = Some(1),
        toughness = Some(4),
    ),],
    abilities = &[
        static_ability!(
            Filter::Or(&[
                Filter::This,
                Filter::And(&[
                    Filter::HasSubtype(subtypes::creature::HUMAN),
                    Filter::ControlledByYou
                ])
            ]),
            Modifier::AddKeyword(KeywordSet::EXPLOIT)
        ),
        triggered!(
            Trigger::Exploited {
                exploiter: &Filter::YOUR_CREATURE,
                exploited: &TRIGGER1
            },
            &[
                Effect::draw(1),
                Effect::IfCondition {
                    condition: Condition::AmountCompare {
                        left: &Amount::EventPower,
                        op: AmountCmp::AtLeast,
                        right: &Amount::Fixed(3)
                    },
                    then: &[Effect::CreateToken {
                        token: &generated_tokens::TREASURE
                    }],
                    otherwise: &[]
                }
            ]
        ),
    ],
);
