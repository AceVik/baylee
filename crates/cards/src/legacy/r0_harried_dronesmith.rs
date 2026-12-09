//! Harried Dronesmith as rules revision 0 plays it.
//! The token it makes is sacrificed at the delayed time by whoever controls
//! it then (fixed in revision 1: only by the ability's controller, while
//! they control it, CR 701.21a). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::HARRIED_DRONESMITH,
    oracle_id = "a6e2d8bd-8fe7-4de0-af25-7ad3e9dcb81b",
    scryfall_id = "36cb25ee-3c84-40a8-ba45-7e44893deecf",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Harried Dronesmith",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::ARTIFICER],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::CombatBegin,
            whose: PlayerRel::You
        },
        &[
            Effect::CreateTokenModified {
                token: &generated_tokens::THOPTER_ARTIFACT_1_1_FLYING,
                amount: Amount::Fixed(1),
                tapped: false,
                haste: true
            },
            Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::AtStep {
                    step: DelayedStep::EndStep,
                    whose: Some(PlayerRel::You),
                    this_turn_only: false,
                    recurring: false
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::EachCreatedToken,
                effects: &[Effect::SacrificeEvent]
            }
        ]
    ),],
);
