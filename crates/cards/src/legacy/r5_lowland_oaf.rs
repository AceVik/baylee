//! Lowland Oaf as rules revision 5 holds it: it takes in objects with the type
//! that are no creatures, or creatures of a teammate. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::GOBLIN),
    Filter::ControlledByYou,
]);

card!(
    index = index::LOWLAND_OAF,
    oracle_id = "c14f973e-b2b0-4d22-87f6-c37f7eb92864",
    scryfall_id = "cdaa7f6a-9639-4bee-aa12-20054d7975d5",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Lowland Oaf",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::GIANT, subtypes::creature::WARRIOR],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[activated!(
        Cost::TAP,
        &[
            Effect::PumpTarget {
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::FLYING,
                duration: Duration::UntilEndOfTurn
            },
            Effect::AtNextEndStep {
                effects: &[Effect::SacrificeEvent]
            }
        ],
        target = Some(TargetSpec::Object(&TARGET1))
    ),],
);
