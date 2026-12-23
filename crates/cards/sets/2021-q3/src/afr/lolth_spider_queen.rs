//! Lolth, Spider Queen — {3}{B}{B} — Legendary Planeswalker — Lolth
//! Oracle: Whenever a creature you control dies, put a loyalty counter on Lolth.
//! Oracle: 0: You draw a card and you lose 1 life.
//! Oracle: −3: Create two 2/1 black Spider creature tokens with reach and menace.
//! Oracle: −8: You get an emblem with "Whenever an opponent is dealt combat damage by one or more creatures you control, if that player lost less than 8 life this turn, they lose life equal to the difference."
//! Set: AFR #112 — Adventures in the Forgotten Realms | Scryfall ID: 420a5689-d73e-4dda-82fd-8b8897ff5b55 | Oracle ID: 7a8edf45-206e-4d0e-bd69-06f1ca70d17c
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::LOLTH_SPIDER_QUEEN,
    oracle_id = "7a8edf45-206e-4d0e-bd69-06f1ca70d17c",
    scryfall_id = "420a5689-d73e-4dda-82fd-8b8897ff5b55",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Lolth, Spider Queen",
        mana_cost = mana!("{3}{B}{B}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::LOLTH],
        loyalty = Some(4),
    ),],
    abilities = &[
        triggered!(
            Trigger::Dies(&Filter::YOUR_CREATURE),
            &[Effect::AddCounterSource {
                kind: CounterKind::Loyalty,
                amount: Amount::Fixed(1)
            }]
        ),
        loyalty!(
            0,
            &[
                Effect::draw(1),
                Effect::LoseLife {
                    amount: Amount::Fixed(1),
                    target: PlayerRel::You
                }
            ]
        ),
        loyalty!(
            -3,
            &[Effect::CreateTokenN {
                token: &generated_tokens::SPIDER_2_1_BLACK_MENACE_REACH,
                amount: Amount::Fixed(2)
            }]
        ),
        loyalty!(
            -8,
            &[Effect::CreateEmblem {
                abilities: &[triggered!(
                    Trigger::DamageAtOnce {
                        source: &Filter::YOUR_CREATURE,
                        to: DealtTo::Player(PlayerRel::EachOpponent),
                        combat: Some(true),
                        once: OncePer::Recipient
                    },
                    &[Effect::LoseLife {
                        amount: Amount::Difference {
                            left: &Amount::Fixed(8),
                            right: &Amount::LifeLostThisTurn(PlayerRel::EventPlayer)
                        },
                        target: PlayerRel::EventPlayer
                    }],
                    zone = TriggerZone::Command,
                    condition = Some(Condition::PlayerIs(
                        PlayerRel::EventPlayer,
                        DefenderIs::Compared {
                            what: PlayerMeasure::LifeLostThisTurn,
                            op: AmountCmp::LessThan,
                            with: ComparedWith::Number(8),
                        }
                    ))
                )]
            }]
        ),
    ],
);
