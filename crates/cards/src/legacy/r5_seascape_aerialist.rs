//! Seascape Aerialist as rules revision 5 holds it: it takes in objects with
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
    index = index::SEASCAPE_AERIALIST,
    oracle_id = "877c6bb4-487c-4eea-b4af-f28fe1515fb6",
    scryfall_id = "3690efc8-de2b-4476-87da-d8ed9572dc84",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Seascape Aerialist",
        mana_cost = mana!("{4}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[
            subtypes::creature::MERFOLK,
            subtypes::creature::WIZARD,
            subtypes::creature::ALLY
        ],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::EntersBattlefield(&TRIGGER1),
        &[Effect::MayDo {
            effects: &[Effect::PumpFilter {
                filter: &PUMP_ALL2,
                controlled_by: None,
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::FLYING,
                duration: Duration::UntilEndOfTurn
            }]
        }]
    ),],
);
