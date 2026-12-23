//! Perrie, the Pulverizer — {1}{G}{W}{U} — Legendary Creature — Rhino Soldier
//! Oracle: When Perrie enters, put a shield counter on target creature. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)
//! Oracle: Whenever Perrie attacks, target creature you control gains trample and gets +X/+X until end of turn, where X is the number of different kinds of counters among permanents you control.
//! Set: NCC #5 — New Capenna Commander | Scryfall ID: d438237b-c6f7-44d0-a3e6-6ec7d7465d33 | Oracle ID: 41d408dc-f6fe-45b2-b225-2ac25db9ad0f
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::PERRIE_THE_PULVERIZER,
    oracle_id = "41d408dc-f6fe-45b2-b225-2ac25db9ad0f",
    scryfall_id = "d438237b-c6f7-44d0-a3e6-6ec7d7465d33",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Blue, Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Perrie, the Pulverizer",
        mana_cost = mana!("{1}{G}{W}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::RHINO, subtypes::creature::SOLDIER],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::AddCounter {
                kind: CounterKind::Shield,
                amount: Amount::Fixed(1)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[Effect::PumpTarget {
                power: Amount::CounterKindsAmong(&Filter::ControlledByYou),
                toughness: Amount::CounterKindsAmong(&Filter::ControlledByYou),
                keywords: KeywordSet::TRAMPLE,
                duration: Duration::UntilEndOfTurn
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE)))
        ),
    ],
);
