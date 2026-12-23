//! Earth King's Lieutenant as rules revision 5 holds it: it takes in objects
//! with the type that are no creatures, or creatures of a teammate. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use crate::filters::ANOTHER_ALLY;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes::creature;

card!(
    index = index::EARTH_KING_S_LIEUTENANT,
    oracle_id = "9da9248d-1201-447f-b6c2-2b64af4f71c4",
    scryfall_id = "4533d155-5c56-41a5-9d76-2d1414ac47c9",
    faces = &[face!(
        name = "Earth King's Lieutenant",
        mana_cost = mana!("{G}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[creature::HUMAN, creature::SOLDIER, creature::ALLY],
        power = Some(1),
        toughness = Some(1),
    )],
    color_identity = ColorSet::from_slice(&[Color::Green, Color::White]),
    keywords = KeywordSet::TRAMPLE,
    coverage = Coverage::Implemented,
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::AddCounterFilter {
                filter: &ANOTHER_ALLY,
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1),
            }]
        ),
        triggered!(
            Trigger::EntersBattlefield(&ANOTHER_ALLY),
            &[Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1),
            }]
        ),
    ],
);
