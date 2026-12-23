//! Kazuul Warlord as rules revision 5 holds it: it takes in objects with the
//! type that are no creatures, or creatures of a teammate. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::Or(&[
    Filter::This,
    Filter::And(&[
        Filter::HasSubtype(subtypes::creature::ALLY),
        Filter::Another,
        Filter::ControlledByYou,
    ]),
]);

static COUNTERS2: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::ALLY),
    Filter::ControlledByYou,
]);

card!(
    index = index::KAZUUL_WARLORD,
    oracle_id = "78504edb-6536-4a11-ac1c-7d53684f2226",
    scryfall_id = "da42df13-eded-48e2-ad1a-ff74d718ce3c",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Kazuul Warlord",
        mana_cost = mana!("{4}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[
            subtypes::creature::MINOTAUR,
            subtypes::creature::WARRIOR,
            subtypes::creature::ALLY
        ],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::EntersBattlefield(&TRIGGER1),
        &[Effect::MayDo {
            effects: &[Effect::AddCounterFilter {
                filter: &COUNTERS2,
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }]
        }]
    ),],
);
