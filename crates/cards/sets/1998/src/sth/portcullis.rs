//! Portcullis — {4} — Artifact
//! Oracle: Whenever a creature enters, if there are two or more other creatures on the battlefield, exile that creature. Return that card to the battlefield under its owner's control when this artifact leaves the battlefield.
//! Set: STH #139 — Stronghold | Scryfall ID: a4de4af2-fa75-4a87-b0e1-0117727917a5 | Oracle ID: 6230c179-0263-4fa4-b0ff-f2cb621de147
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

/// Two or more creatures besides the one that entered. That creature counts itself while it is a
/// creature on the battlefield, and does not once it has stopped being one.
const TWO_OTHER_CREATURES: Condition = Condition::Any(&[
    Condition::BattlefieldCount(&Filter::CREATURE, 3),
    Condition::All(&[
        Condition::BattlefieldCount(&Filter::CREATURE, 2),
        Condition::Not(&Condition::ObjectMatches {
            what: &TargetSpec::EventObject,
            filter: &Filter::CREATURE,
        }),
    ]),
]);

card!(
    index = index::PORTCULLIS,
    oracle_id = "6230c179-0263-4fa4-b0ff-f2cb621de147",
    scryfall_id = "a4de4af2-fa75-4a87-b0e1-0117727917a5",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Portcullis",
        mana_cost = mana!("{4}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[triggered!(
        Trigger::EntersBattlefield(&Filter::CREATURE),
        &[Effect::CaptureAffected {
            first: &[Effect::exile(TargetSpec::EventObject)],
            then: &[Effect::IfCondition {
                condition: Condition::SourceInZone(ZoneRef::Battlefield),
                then: &[Effect::ForEachRemembered {
                    filter: &Filter::Any,
                    effects: &[Effect::RegisterDelayedTrigger {
                        when: DelayedTriggerWhen::OnTrigger {
                            trigger: &Trigger::LeavesBattlefield(&Filter::This),
                            watch: TriggerRemember::Source,
                            duration: DelayedDuration::OneShot
                        },
                        condition: None,
                        targets: None,
                        remember: TriggerRemember::EventObject,
                        effects: &[Effect::MoveAndModify {
                            subject: MoveSubject::Target(TargetSpec::EventObject),
                            expected_origin: Some(ZoneRef::Exile),
                            blink: false,
                            owner_control: true,
                            tapped: false,
                            face: None,
                            counters: None,
                            modifiers: &[],
                            duration: Duration::Indefinitely,
                            attach_source: false,
                            when_source_leaves: None
                        }]
                    }]
                }],
                otherwise: &[]
            }]
        }],
        condition = Some(TWO_OTHER_CREATURES)
    ),],
);
