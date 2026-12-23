//! Planebound Accomplice as rules revision 5 holds it: "sacrifice it" was done
//! by whoever controlled the permanent by then. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::PLANEBOUND_ACCOMPLICE,
    oracle_id = "01076e04-3106-4968-8ef4-b26fc3786699",
    scryfall_id = "85fb9418-a22b-4f92-b494-f68c29bcb92a",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Planebound Accomplice",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::WIZARD],
        power = Some(1),
        toughness = Some(3),
    ),],
    abilities = &[activated!(
        cost!("{R}"),
        &[Effect::CaptureAffected {
            first: &[Effect::PutFromHandOntoBattlefield {
                tapped: false,
                filter: &Filter::PLANESWALKER,
                mana_value: None,
                optional: true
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
        }]
    ),],
);
