//! Frenzied Raider — {1}{R} — Creature — Demon Berserker
//! Oracle: Whenever you activate a boast ability, put a +1/+1 counter on this creature.
//! Set: KHM #137 — Kaldheim | Scryfall ID: 22c59e0b-5b78-4cf5-9c2a-92ccf833778f | Oracle ID: 1207881c-4c03-48e1-9ca7-a2330e8053d1
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::FRENZIED_RAIDER,
    oracle_id = "1207881c-4c03-48e1-9ca7-a2330e8053d1",
    scryfall_id = "22c59e0b-5b78-4cf5-9c2a-92ccf833778f",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Frenzied Raider",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DEMON, subtypes::creature::BERSERKER],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::ActivatesKind {
            kind: ActivatedAbilityKind::Boast,
            who: PlayerRel::You,
            filter: &Filter::Any
        },
        &[Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1)
        }]
    )],
);
