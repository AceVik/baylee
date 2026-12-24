//! Phelia, Exuberant Shepherd — {1}{W} — Legendary Creature — Dog
//! Oracle: Flash
//! Oracle: Whenever Phelia attacks, exile up to one other target nonland permanent. At the beginning of the next end step, return that card to the battlefield under its owner's control. If it entered under your control, put a +1/+1 counter on Phelia.
//! Set: MH3 #40 — Modern Horizons 3 | Scryfall ID: 55707746-da6e-46e5-a5ca-7ac843fdc38e | Oracle ID: 5d86a59a-ba1f-45f7-b829-dca6f9f3e624
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static OTHER_NONLAND: Filter = Filter::And(&[Filter::NONLAND, Filter::Another]);

static ENTERED_UNDER_YOUR_CONTROL: Filter = Filter::And(&[
    Filter::InZone(ZoneRef::Battlefield),
    Filter::ControlledByYou,
]);

card!(
    index = index::PHELIA_EXUBERANT_SHEPHERD,
    oracle_id = "5d86a59a-ba1f-45f7-b829-dca6f9f3e624",
    scryfall_id = "55707746-da6e-46e5-a5ca-7ac843fdc38e",
    color_identity = ColorSet::from_slice(&[Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLASH,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Phelia, Exuberant Shepherd",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::DOG],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[
            Effect::exile(TargetSpec::Object(&OTHER_NONLAND)),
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
                effects: &[Effect::CaptureAffected {
                    first: &[Effect::MoveAndModify {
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
                    }],
                    then: &[Effect::IfCondition {
                        condition: Condition::CapturedMatches(&ENTERED_UNDER_YOUR_CONTROL),
                        then: &[Effect::AddCounterFilter {
                            filter: &Filter::This,
                            kind: CounterKind::P1P1,
                            amount: Amount::Fixed(1)
                        }],
                        otherwise: &[]
                    }]
                }]
            }
        ],
        targets = Some(TargetReq::up_to_one(TargetSpec::Object(&OTHER_NONLAND)))
    ),],
);
