//! Dusk Legion Sergeant as rules revision 5 holds it: it takes in objects with
//! the type that are no creatures, or creatures of a teammate. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static PUMP_ALL1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::VAMPIRE),
    Filter::Not(&Filter::IsToken),
    Filter::ControlledByYou,
]);

card!(
    index = index::DUSK_LEGION_SERGEANT,
    oracle_id = "f8b12c43-d83a-4e5b-a525-5ee1ae850817",
    scryfall_id = "5bfc9243-7aec-48e6-9f3b-1bbbb5370063",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    keywords = KeywordSet::MENACE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Dusk Legion Sergeant",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::VAMPIRE, subtypes::creature::SOLDIER],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[activated!(
        cost!("{1}{B}", SacrificeSelf),
        &[Effect::PumpFilter {
            filter: &PUMP_ALL1,
            controlled_by: None,
            power: Amount::Fixed(0),
            toughness: Amount::Fixed(0),
            keywords: KeywordSet::PERSIST,
            duration: Duration::UntilEndOfTurn
        }]
    ),],
);
