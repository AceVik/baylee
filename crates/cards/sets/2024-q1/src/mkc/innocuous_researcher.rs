//! Innocuous Researcher — {3}{G} — Creature — Centaur Detective
//! Oracle: Parley — Whenever this creature attacks, each player reveals the top card of their library. For each nonland card revealed this way, you investigate. Then each player draws a card.
//! Oracle: At the beginning of your end step, you may untap all lands you control. If you do, you can't cast spells until your next turn.
//! Set: MKC #38 — Murders at Karlov Manor Commander | Scryfall ID: 84039704-d7c9-46fd-987e-4b93f812e803 | Oracle ID: ef764497-800e-4cbd-805e-7635919a983c
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::INNOCUOUS_RESEARCHER,
    oracle_id = "ef764497-800e-4cbd-805e-7635919a983c",
    scryfall_id = "84039704-d7c9-46fd-987e-4b93f812e803",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Innocuous Researcher",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::CENTAUR, subtypes::creature::DETECTIVE],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[
                Effect::RepeatEach {
                    domain: RepeatDomain::EachPlayer,
                    effects: &[Effect::RevealTop {
                        player: PlayerRel::EventPlayer,
                        count: Amount::Fixed(1),
                        filter: &Filter::Any,
                        if_matches: &[],
                        otherwise: &[]
                    }]
                },
                Effect::CreateTokenN {
                    token: &generated_tokens::CLUE,
                    amount: Amount::ThisWayBy {
                        what: ThisWay::Revealed(&Filter::NONLAND),
                        who: PlayerRel::EachPlayer
                    }
                },
                Effect::DrawCardsFor {
                    amount: Amount::Fixed(1),
                    who: PlayerRel::EachPlayer
                }
            ]
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::End,
                whose: PlayerRel::You
            },
            &[Effect::MayDo {
                effects: &[
                    Effect::UntapAll {
                        filter: &Filter::YOUR_LAND
                    },
                    Effect::continuous(
                        &Filter::Any,
                        Modifier::PlayersCantCast {
                            who: PlayerRel::You,
                            filter: &Filter::Any
                        },
                        Duration::UntilYourNextTurn
                    )
                ]
            }]
        ),
    ],
);
