//! Joraga Bard as rules revision 5 holds it: it takes in objects with the type
//! that are no creatures, or creatures of a teammate. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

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
    index = index::JORAGA_BARD,
    oracle_id = "a7eef84a-0b56-41d5-a298-dc3cf199e125",
    scryfall_id = "b903472f-bd9b-4d7e-9820-34b7dd601ecb",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Joraga Bard",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[
            subtypes::creature::ELF,
            subtypes::creature::ROGUE,
            subtypes::creature::BARD,
            subtypes::creature::ALLY
        ],
        power = Some(1),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::EntersBattlefield(&TRIGGER1),
        &[Effect::MayDo {
            effects: &[Effect::PumpFilter {
                filter: &PUMP_ALL2,
                controlled_by: None,
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::VIGILANCE,
                duration: Duration::UntilEndOfTurn
            }]
        }]
    ),],
);
