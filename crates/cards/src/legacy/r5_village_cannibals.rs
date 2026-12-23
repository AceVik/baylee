//! Village Cannibals as rules revision 5 holds it: it takes in objects with the
//! type that are no creatures. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[
    Filter::Another,
    Filter::HasSubtype(subtypes::creature::HUMAN),
]);

card!(
    index = index::VILLAGE_CANNIBALS,
    oracle_id = "973504d6-e2e4-49c4-86cb-69f31d66388b",
    scryfall_id = "a5400460-da9d-437b-bb81-cf382beb371e",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Village Cannibals",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::Dies(&TRIGGER1),
        &[Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1)
        }]
    ),],
);
