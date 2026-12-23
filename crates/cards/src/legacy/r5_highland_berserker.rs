//! Highland Berserker as rules revision 5 holds it: it takes in objects with
//! the type that are no creatures, or creatures of a teammate. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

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

static PUMP_ALL2: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::ALLY),
    Filter::ControlledByYou,
]);

card!(
    index = index::HIGHLAND_BERSERKER,
    oracle_id = "633849f6-fad7-49d7-8bf5-2a3a4510965f",
    scryfall_id = "e3c22bf3-2ba6-4d8f-a2b8-a5d5e26f1316",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Highland Berserker",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::BERSERKER,
            subtypes::creature::ALLY
        ],
        power = Some(2),
        toughness = Some(1),
    ),],
    abilities = &[triggered!(
        Trigger::EntersBattlefield(&TRIGGER1),
        &[Effect::MayDo {
            effects: &[Effect::PumpFilter {
                filter: &PUMP_ALL2,
                controlled_by: None,
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::FIRST_STRIKE,
                duration: Duration::UntilEndOfTurn
            }]
        }]
    ),],
);
