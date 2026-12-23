//! Streambed Aquitects as rules revision 5 holds it: it takes in objects with
//! the type that are no creatures, or creatures of a teammate. Fixed in
//! revision 6 (`COMPAT(rules_revision 6)`). A verbatim copy of the definition
//! from before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::HasSubtype(subtypes::creature::MERFOLK);

card!(
    index = index::STREAMBED_AQUITECTS,
    oracle_id = "61251125-1379-43e9-8fb1-ce03ca399083",
    scryfall_id = "fdb6b1ae-db92-447f-943a-8d33de940d44",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Streambed Aquitects",
        mana_cost = mana!("{1}{U}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::MERFOLK, subtypes::creature::SCOUT],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[
        activated!(
            Cost::TAP,
            &[Effect::PumpTarget {
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
                keywords: KeywordSet::ISLANDWALK,
                duration: Duration::UntilEndOfTurn
            }],
            target = Some(TargetSpec::Object(&TARGET1))
        ),
        activated!(
            Cost::TAP,
            &[Effect::continuous(
                &Filter::This,
                Modifier::SetLandType(subtypes::land::ISLAND),
                Duration::UntilEndOfTurn
            )],
            target = Some(TargetSpec::Object(&Filter::LAND))
        ),
    ],
);
