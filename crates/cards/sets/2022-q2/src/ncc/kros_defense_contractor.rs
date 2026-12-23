//! Kros, Defense Contractor — {1}{G}{W}{U} — Legendary Creature — Cat Advisor
//! Oracle: At the beginning of your upkeep, put a shield counter on target creature an opponent controls.
//! Oracle: Whenever you put one or more counters on a creature you don't control, tap that creature and goad it. It gains trample until your next turn. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)
//! Set: NCC #7 — New Capenna Commander | Scryfall ID: 12e71d52-5c75-4798-9fe7-8a34a2bf0c9a | Oracle ID: debeb004-3157-43cf-95fd-220777417ff7
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static NOT_YOURS: Filter = f!(not_yours CREATURE);

card!(
    index = index::KROS_DEFENSE_CONTRACTOR,
    oracle_id = "debeb004-3157-43cf-95fd-220777417ff7",
    scryfall_id = "12e71d52-5c75-4798-9fe7-8a34a2bf0c9a",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Blue, Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Kros, Defense Contractor",
        mana_cost = mana!("{1}{G}{W}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::CAT, subtypes::creature::ADVISOR],
        power = Some(2),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::AddCounter {
                kind: CounterKind::Shield,
                amount: Amount::Fixed(1)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(
                &Filter::OPPONENT_CREATURE
            )))
        ),
        triggered!(
            Trigger::CountersPut {
                by: PlayerRel::You,
                filter: &NOT_YOURS
            },
            &[
                Effect::TapEventObject,
                Effect::Goad {
                    target: TargetSpec::EventObject
                },
                Effect::PumpEventObject {
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::TRAMPLE,
                    duration: Duration::UntilYourNextTurn
                }
            ]
        ),
    ],
);
