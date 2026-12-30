//! Rescue Retriever before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COUNTERS1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::SOLDIER),
    Filter::ControlledByYou,
    Filter::Another,
]);

card!(
    index = index::RESCUE_RETRIEVER,
    oracle_id = "86f9897f-84aa-4c8d-8335-cfdb2f565311",
    scryfall_id = "598def2c-003c-4aa4-ac7c-44ffd9639fdc",
    color_identity = ColorSet::from_slice(&[Color::White]),
    keywords = KeywordSet::FLASH,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Rescue Retriever",
        mana_cost = mana!("{3}{W}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DOG, subtypes::creature::SOLDIER],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::AddCounterFilter {
                filter: &COUNTERS1,
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }]
        ),
        static_ability!(
            Filter::And(&[
                Filter::HasSubtype(subtypes::creature::SOLDIER),
                Filter::Attacking,
                Filter::ControlledByYou,
                Filter::Another
            ]),
            Modifier::PreventCombatDamageFrom(&Filter::Any)
        ),
    ],
);
