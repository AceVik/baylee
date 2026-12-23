//! Bribe Taker — {5}{G} — Creature — Rhino Warrior
//! Oracle: Trample
//! Oracle: When this creature enters, for each kind of counter on permanents you control, you may put your choice of a +1/+1 counter or a counter of that kind on this creature.
//! Set: NCC #55 — New Capenna Commander | Scryfall ID: 70aeb0a0-67dc-4cee-9b88-000e98b11d2c | Oracle ID: 482889f4-6cf5-457f-9f52-a3f841e038b5
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::BRIBE_TAKER,
    oracle_id = "482889f4-6cf5-457f-9f52-a3f841e038b5",
    scryfall_id = "70aeb0a0-67dc-4cee-9b88-000e98b11d2c",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    keywords = KeywordSet::TRAMPLE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Bribe Taker",
        mana_cost = mana!("{5}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::RHINO, subtypes::creature::WARRIOR],
        power = Some(6),
        toughness = Some(6),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::CounterForEachKind {
            among: &Filter::ControlledByYou,
            or: CounterKind::P1P1
        }]
    ),],
);
