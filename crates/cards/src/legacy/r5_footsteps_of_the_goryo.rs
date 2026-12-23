//! Footsteps of the Goryo as rules revision 5 holds it: "sacrifice it" was done
//! by whoever controlled the permanent by then. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::FOOTSTEPS_OF_THE_GORYO,
    oracle_id = "d0e8d9f0-86e9-46b7-ba6f-2976ff9148d6",
    scryfall_id = "ca7bedbe-8b87-402f-9a0c-83e46ae10279",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Footsteps of the Goryo",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::SORCERY,
        subtypes = &[subtypes::spell::ARCANE],
    ),],
    abilities = &[spell!(
        &[Effect::CaptureAffected {
            first: &[Effect::GraveyardToBattlefield {
                target: TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::You),
                owner_control: false,
                counters: None
            }],
            then: &[Effect::ForEachRemembered {
                filter: &Filter::Any,
                effects: &[Effect::RegisterDelayedTrigger {
                    when: DelayedTriggerWhen::AtStep {
                        step: DelayedStep::EndStep,
                        whose: None,
                        this_turn_only: false,
                        recurring: false
                    },
                    condition: None,
                    targets: None,
                    remember: TriggerRemember::EventObject,
                    effects: &[Effect::SacrificeEvent]
                }]
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
            &Filter::CREATURE,
            PlayerRel::You
        )))
    ),],
);
