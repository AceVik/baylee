//! Emperor of Bones as rules revision 5 holds it: a gain or a change without a
//! printed end ends with the turn. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::EMPEROR_OF_BONES,
    oracle_id = "cb70a360-898e-443a-b053-38e35ea2baa2",
    scryfall_id = "df9d9075-2d1e-4848-b661-816d539e05eb",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Emperor of Bones",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SKELETON, subtypes::creature::NOBLE],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        triggered!(
            Trigger::StepBegin {
                step: StepKind::CombatBegin,
                whose: PlayerRel::You
            },
            &[Effect::exile_linked(TargetSpec::CardInGraveyard(
                &Filter::Any,
                PlayerRel::EachPlayer
            ))],
            targets = Some(TargetReq::up_to_one(TargetSpec::CardInGraveyard(
                &Filter::Any,
                PlayerRel::EachPlayer
            )))
        ),
        activated!(
            cost!("{1}{B}"),
            &[Effect::IfCondition {
                condition: Condition::Not(&Condition::CountersOnSelf(CounterKind::P1P1, 1)),
                then: &[Effect::AddCounterFilter {
                    filter: &Filter::This,
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(2)
                }],
                otherwise: &[]
            }]
        ),
        triggered!(
            Trigger::CountersPlaced {
                filter: &Filter::This,
                kind: CounterKind::P1P1,
                by: PlayerRel::EachPlayer,
                first_this_turn: false
            },
            &[Effect::CaptureAffected {
                first: &[Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::LinkedExile,
                    filter: &Filter::CREATURE,
                    min: 1,
                    max: Amount::Fixed(1),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::None,
                    then: &[Effect::MoveAndModify {
                        subject: MoveSubject::Target(TargetSpec::EventObject),
                        expected_origin: Some(ZoneRef::Exile),
                        blink: false,
                        owner_control: false,
                        tapped: false,
                        face: None,
                        counters: Some((CounterKind::Finality, Amount::Fixed(1))),
                        modifiers: &[],
                        duration: Duration::Indefinitely,
                        attach_source: false,
                        when_source_leaves: None
                    }],
                    for_unchosen: &[]
                }],
                then: &[
                    Effect::PumpFilter {
                        filter: &Filter::IsRemembered,
                        controlled_by: None,
                        power: Amount::Fixed(0),
                        toughness: Amount::Fixed(0),
                        keywords: KeywordSet::HASTE,
                        duration: Duration::UntilEndOfTurn
                    },
                    Effect::ForEachRemembered {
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
                    }
                ]
            }]
        ),
    ],
);
