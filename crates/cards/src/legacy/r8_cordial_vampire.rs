//! Cordial Vampire before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::Or(&[
    Filter::And(&[Filter::CREATURE, Filter::Another]),
    Filter::This,
]);

static COUNTERS2: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::VAMPIRE),
    Filter::ControlledByYou,
]);

card!(
    index = index::CORDIAL_VAMPIRE,
    oracle_id = "d61fb9e8-d05a-481a-a90f-5def300c9abb",
    scryfall_id = "0d91e61d-e3bf-4ddc-9f01-18b1abe35a61",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Cordial Vampire",
        mana_cost = mana!("{B}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::VAMPIRE],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[triggered!(
        Trigger::Dies(&TRIGGER1),
        &[Effect::AddCounterFilter {
            filter: &COUNTERS2,
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1)
        }]
    ),],
);
