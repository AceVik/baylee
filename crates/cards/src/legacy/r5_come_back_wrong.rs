//! Come Back Wrong as rules revision 5 holds it: "sacrifice it" was done by
//! whoever controlled the permanent by then. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::COME_BACK_WRONG,
    oracle_id = "2a9783c5-084b-4cd3-b7fa-ae9d7fed51d1",
    scryfall_id = "72ee3b45-aa4e-4c5b-a9e6-608bfbd93f8b",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Come Back Wrong",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[Effect::CaptureAffected {
            first: &[Effect::destroy(TargetSpec::Object(&Filter::CREATURE))],
            then: &[Effect::ForEachRemembered {
                filter: &Filter::NONTOKEN_CREATURE,
                effects: &[Effect::ForEachRemembered {
                    filter: &Filter::Any,
                    effects: &[
                        Effect::MoveAndModify {
                            subject: MoveSubject::Target(TargetSpec::EventObject),
                            expected_origin: Some(ZoneRef::Graveyard),
                            blink: false,
                            owner_control: false,
                            tapped: false,
                            face: None,
                            counters: None,
                            modifiers: &[],
                            duration: Duration::Indefinitely,
                            attach_source: false,
                            when_source_leaves: None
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
                            remember: TriggerRemember::EventObject,
                            effects: &[Effect::SacrificeEvent]
                        }
                    ]
                }]
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
