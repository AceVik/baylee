//! Phytotitan — {4}{G}{G} — Creature — Plant Elemental
//! Oracle: When this creature dies, return it to the battlefield tapped under its owner's control at the beginning of their next upkeep.
//! Set: M15 #191 — Magic 2015 | Scryfall ID: e0e6eedf-8f5a-407e-b15b-48e19df20bed | Oracle ID: 2541e0cd-2cc1-4e47-94e3-030c1cb1a6bd
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::PHYTOTITAN,
    oracle_id = "2541e0cd-2cc1-4e47-94e3-030c1cb1a6bd",
    scryfall_id = "e0e6eedf-8f5a-407e-b15b-48e19df20bed",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Phytotitan",
        mana_cost = mana!("{4}{G}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::PLANT, subtypes::creature::ELEMENTAL],
        power = Some(7),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::Dies(&Filter::This),
        &[Effect::RegisterDelayedTrigger {
            when: DelayedTriggerWhen::AtStep {
                step: DelayedStep::Upkeep,
                whose: Some(PlayerRel::OwnerOfSource),
                this_turn_only: false,
                recurring: false
            },
            condition: None,
            targets: None,
            remember: TriggerRemember::EventObject,
            effects: &[Effect::GraveyardToBattlefieldModified {
                target: TargetSpec::EventObject,
                owner_control: true,
                tapped: true,
                counters: None,
                modifiers: &[]
            }]
        }]
    )],
);
