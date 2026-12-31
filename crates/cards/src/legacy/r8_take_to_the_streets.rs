//! Take to the Streets before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static PUMP_ALL1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::CITIZEN),
    Filter::ControlledByYou,
]);

card!(
    index = index::TAKE_TO_THE_STREETS,
    oracle_id = "b3606b80-8d1b-4417-8902-a7ccf6b97cbb",
    scryfall_id = "2b4a5122-6922-4ab5-aa43-94cf2d7f9c8a",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Take to the Streets",
        mana_cost = mana!("{4}{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[
        Effect::PumpFilter {
            filter: &Filter::YOUR_CREATURE,
            controlled_by: None,
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
            keywords: KeywordSet::EMPTY,
            duration: Duration::UntilEndOfTurn
        },
        Effect::PumpFilter {
            filter: &PUMP_ALL1,
            controlled_by: None,
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
            keywords: KeywordSet::VIGILANCE,
            duration: Duration::UntilEndOfTurn
        }
    ]),],
);
