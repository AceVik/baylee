//! Kaito Shizuki — {1}{U}{B} — Legendary Planeswalker — Kaito
//! Oracle: At the beginning of your end step, if Kaito entered this turn, he phases out.
//! Oracle: +1: Draw a card. Then discard a card unless you attacked this turn.
//! Oracle: −2: Create a 1/1 blue Ninja creature token with "This token can't be blocked."
//! Oracle: −7: You get an emblem with "Whenever a creature you control deals combat damage to a player, search your library for a blue or black creature card, put it onto the battlefield, then shuffle."
//! Set: NEO #226 — Kamigawa: Neon Dynasty | Scryfall ID: 2d35a710-3008-4e27-8afd-6e83329f9917 | Oracle ID: ba48e067-f4d9-45b2-ade1-71cf8cda418c
// IMPLEMENTED — transcoded from the card's rules, adopted from `xtask codegen`.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Filter = Filter::And(&[
    Filter::InZone(ZoneRef::Battlefield),
    Filter::This,
    Filter::EnteredThisTurn,
]);

static SEARCH2: Filter = Filter::Or(&[
    Filter::And(&[
        Filter::CREATURE,
        Filter::HasColor(ColorSet::from_slice(&[Color::Blue])),
    ]),
    Filter::And(&[
        Filter::CREATURE,
        Filter::HasColor(ColorSet::from_slice(&[Color::Black])),
    ]),
]);

card!(
    index = index::KAITO_SHIZUKI,
    oracle_id = "ba48e067-f4d9-45b2-ade1-71cf8cda418c",
    scryfall_id = "2d35a710-3008-4e27-8afd-6e83329f9917",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Kaito Shizuki",
        mana_cost = mana!("{1}{U}{B}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::KAITO],
        loyalty = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::End,
                whose: PlayerRel::You
            },
            &[Effect::PhaseOut { target: None }],
            condition = Some(Condition::SourceMatches(&CHECK1))
        ),
        loyalty!(
            1,
            &[
                Effect::draw(1),
                Effect::IfCondition {
                    condition: Condition::Not(&Condition::AttackedWithAtLeast(1)),
                    then: &[Effect::DiscardForPlayers {
                        who: PlayerRel::You,
                        count: 1
                    }],
                    otherwise: &[]
                }
            ]
        ),
        loyalty!(
            -2,
            &[Effect::CreateToken {
                token: &generated_tokens::NINJA_1_1_BLUE_A2CE7F4B9
            }]
        ),
        loyalty!(
            -7,
            &[Effect::CreateEmblem {
                abilities: &[triggered!(
                    Trigger::DealsCombatDamageToPlayer(&Filter::YOUR_CREATURE),
                    &[Effect::SearchLibrary {
                        filter: &SEARCH2,
                        finds: &[Find::BATTLEFIELD],
                        optional: true
                    }],
                    zone = TriggerZone::Command
                )]
            }]
        ),
    ],
);
