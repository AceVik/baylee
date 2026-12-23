//! Rampaging Geoderm — {2}{R}{G} — Creature — Dinosaur Beast
//! Oracle: Trample, haste
//! Oracle: Whenever you attack, target attacking creature gets +1/+1 until end of turn. If it's attacking a battle, put a +1/+1 counter on it instead.
//! Set: MOM #251 — March of the Machine | Scryfall ID: a973e70f-9e3e-47a3-94b9-7bb8a198a438 | Oracle ID: e536e0d2-7117-4ca8-bdb4-e7dd380113c6
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::RAMPAGING_GEODERM,
    oracle_id = "e536e0d2-7117-4ca8-bdb4-e7dd380113c6",
    scryfall_id = "a973e70f-9e3e-47a3-94b9-7bb8a198a438",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::Green]),
    keywords = KeywordSet::TRAMPLE.union(KeywordSet::HASTE),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Rampaging Geoderm",
        mana_cost = mana!("{2}{R}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DINOSAUR, subtypes::creature::BEAST],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::OneOrMoreAttack(&Filter::YOUR_CREATURE),
        &[Effect::IfTargetMatchesElse {
            filter: &Filter::AttackingDefender(DefenderIs::Battle),
            then: &[Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }],
            otherwise: &[Effect::PumpTarget {
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(
            &Filter::ATTACKING_CREATURE
        )))
    ),],
);
