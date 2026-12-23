//! Wake the Dead — {X}{B}{B} — Instant
//! Oracle: Cast this spell only during combat on an opponent's turn.
//! Oracle: Return X target creature cards from your graveyard to the battlefield. Sacrifice those creatures at the beginning of the next end step.
//! Set: CMM #197 — Commander Masters | Scryfall ID: e1780be8-26f6-4f33-9bc6-ecafc3751c8e | Oracle ID: 69bf79c3-87d1-4244-8d58-989307c91a12
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static YOUR_REMEMBERED: Filter = Filter::And(&[Filter::IsRemembered, Filter::ControlledByYou]);

card!(
    index = index::WAKE_THE_DEAD,
    oracle_id = "69bf79c3-87d1-4244-8d58-989307c91a12",
    scryfall_id = "e1780be8-26f6-4f33-9bc6-ecafc3751c8e",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Wake the Dead",
        mana_cost = mana!("{X}{B}{B}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[Effect::CaptureAffected {
            first: &[Effect::reanimate(TargetSpec::CardInGraveyard(
                &Filter::CREATURE,
                PlayerRel::You
            ))],
            then: &[Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::AtStep {
                    step: DelayedStep::EndStep,
                    whose: None,
                    this_turn_only: false,
                    recurring: false
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::AllMatching(&Filter::IsRemembered),
                effects: &[Effect::SacrificeAll {
                    filter: &YOUR_REMEMBERED
                }]
            }]
        }],
        targets = Some(TargetReq::x_targets(TargetSpec::CardInGraveyard(
            &Filter::CREATURE,
            PlayerRel::You
        ))),
        condition = Some(Condition::All(&[
            Condition::DuringCombat,
            Condition::Not(&Condition::YourTurn)
        ]))
    )],
);
