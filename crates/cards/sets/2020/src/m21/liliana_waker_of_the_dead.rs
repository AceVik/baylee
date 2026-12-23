//! Liliana, Waker of the Dead — {2}{B}{B} — Legendary Planeswalker — Liliana
//! Oracle: +1: Each player discards a card. Each opponent who can't loses 3 life.
//! Oracle: −3: Target creature gets -X/-X until end of turn, where X is the number of cards in your graveyard.
//! Oracle: −7: You get an emblem with "At the beginning of combat on your turn, put target creature card from a graveyard onto the battlefield under your control. It gains haste."
//! Set: M21 #108 — Core Set 2021 | Scryfall ID: e329a3e2-6702-4758-8aac-c3017e77b619 | Oracle ID: e0df8e2a-96d2-4e4d-b065-aa2e162abbfe
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CARDS_IN_YOUR_GRAVEYARD: Amount = Amount::CountOf {
    filter: &Filter::Any,
    zone: ZoneSel::GraveyardYou,
};

card!(
    index = index::LILIANA_WAKER_OF_THE_DEAD,
    oracle_id = "e0df8e2a-96d2-4e4d-b065-aa2e162abbfe",
    scryfall_id = "e329a3e2-6702-4758-8aac-c3017e77b619",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Liliana, Waker of the Dead",
        mana_cost = mana!("{2}{B}{B}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::LILIANA],
        loyalty = Some(4),
    ),],
    abilities = &[
        loyalty!(
            1,
            &[
                Effect::DiscardForPlayers {
                    who: PlayerRel::EachPlayer,
                    count: 1
                },
                Effect::RepeatEach {
                    domain: RepeatDomain::EachOpponent,
                    effects: &[Effect::IfCondition {
                        condition: Condition::AmountCompare {
                            left: &Amount::ThisWayBy {
                                what: ThisWay::Discarded,
                                who: PlayerRel::EventPlayer
                            },
                            op: AmountCmp::Equal,
                            right: &Amount::Fixed(0)
                        },
                        then: &[Effect::LoseLife {
                            amount: Amount::Fixed(3),
                            target: PlayerRel::EventPlayer
                        }],
                        otherwise: &[]
                    }]
                },
            ]
        ),
        loyalty!(
            -3,
            &[Effect::PumpTarget {
                power: Amount::Negated(&CARDS_IN_YOUR_GRAVEYARD),
                toughness: Amount::Negated(&CARDS_IN_YOUR_GRAVEYARD),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        loyalty!(
            -7,
            &[Effect::CreateEmblem {
                abilities: &[triggered!(
                    Trigger::StepBegin {
                        step: StepKind::CombatBegin,
                        whose: PlayerRel::You
                    },
                    &[Effect::GraveyardToBattlefieldModified {
                        target: TargetSpec::CardInGraveyard(
                            &Filter::CREATURE,
                            PlayerRel::EachPlayer
                        ),
                        owner_control: false,
                        tapped: false,
                        counters: None,
                        modifiers: &[Modifier::AddKeyword(KeywordSet::HASTE)]
                    }],
                    zone = TriggerZone::Command,
                    targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
                        &Filter::CREATURE,
                        PlayerRel::EachPlayer
                    )))
                )]
            }]
        ),
    ],
);
