//! Golden Argosy — {4} — Legendary Artifact — Vehicle
//! Oracle: Whenever Golden Argosy attacks, exile each creature that crewed it this turn. Return them to the battlefield tapped under their owner's control at the beginning of the next end step.
//! Oracle: Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
//! Set: DMU #230 — Dominaria United | Scryfall ID: f8611a53-e54e-4625-8e28-03511f1550e8 | Oracle ID: b636a16d-f5ca-443d-8e6f-a2c240700c36
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ITS_CREW: Filter = Filter::And(&[Filter::CREATURE, Filter::TappedToPayForSourceThisTurn]);

card!(
    index = index::GOLDEN_ARGOSY,
    oracle_id = "b636a16d-f5ca-443d-8e6f-a2c240700c36",
    scryfall_id = "f8611a53-e54e-4625-8e28-03511f1550e8",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Golden Argosy",
        mana_cost = mana!("{4}"),
        types = TypeSet::ARTIFACT,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::artifact::VEHICLE],
        power = Some(3),
        toughness = Some(6),
    ),],
    abilities = &[
        crew!(1),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[
                Effect::ExileAll {
                    filter: &ITS_CREW,
                    linked: false
                },
                Effect::RegisterDelayedTrigger {
                    when: DelayedTriggerWhen::AtStep {
                        step: DelayedStep::EndStep,
                        whose: None,
                        this_turn_only: false,
                        recurring: false
                    },
                    condition: None,
                    targets: None,
                    remember: TriggerRemember::EachExiledThisWay,
                    effects: &[Effect::MoveAndModify {
                        subject: MoveSubject::Target(TargetSpec::EventObject),
                        expected_origin: Some(ZoneRef::Exile),
                        blink: false,
                        owner_control: true,
                        tapped: true,
                        face: None,
                        counters: None,
                        modifiers: &[],
                        duration: Duration::Indefinitely,
                        attach_source: false,
                        when_source_leaves: None
                    }]
                }
            ]
        ),
    ],
);
