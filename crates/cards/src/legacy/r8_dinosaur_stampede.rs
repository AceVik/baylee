//! Dinosaur Stampede before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static PUMP_ALL1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::DINOSAUR),
    Filter::ControlledByYou,
]);

card!(
    index = index::DINOSAUR_STAMPEDE,
    oracle_id = "3d6af1ee-16d2-4b82-8d9f-6d956603a746",
    scryfall_id = "a31bda74-8455-45ab-8142-65fbde2f39c3",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Dinosaur Stampede",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(&[
        Effect::PumpFilter {
            filter: &Filter::ATTACKING_CREATURE,
            controlled_by: None,
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
            keywords: KeywordSet::EMPTY,
            duration: Duration::UntilEndOfTurn
        },
        Effect::PumpFilter {
            filter: &PUMP_ALL1,
            controlled_by: None,
            power: Amount::Fixed(0),
            toughness: Amount::Fixed(0),
            keywords: KeywordSet::TRAMPLE,
            duration: Duration::UntilEndOfTurn
        }
    ]),],
);
