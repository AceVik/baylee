//! Heron's Grace Champion before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static PUMP_ALL1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::HUMAN),
    Filter::Another,
    Filter::ControlledByYou,
]);

card!(
    index = index::HERON_S_GRACE_CHAMPION,
    oracle_id = "86b5a853-9035-4490-9d0f-7c719bedfd58",
    scryfall_id = "e7fdd5a8-226a-4fe7-8b7f-41c5a06abaad",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::White]),
    keywords = KeywordSet::FLASH.union(KeywordSet::LIFELINK),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Heron's Grace Champion",
        mana_cost = mana!("{2}{G}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::KNIGHT],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::PumpFilter {
            filter: &PUMP_ALL1,
            controlled_by: None,
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
            keywords: KeywordSet::LIFELINK,
            duration: Duration::UntilEndOfTurn
        }]
    ),],
);
