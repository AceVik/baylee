//! Sudden Disappearance — {5}{W} — Sorcery
//! Oracle: Exile all nonland permanents target player controls. Return the exiled cards to the battlefield under their owner's control at the beginning of the next end step.
//! Set: DKA #23 — Dark Ascension | Scryfall ID: a51b792c-b987-49b6-9cc6-80d613c7d065 | Oracle ID: dbe28518-d795-4bc5-afa6-63c696c86fca
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static THEIRS: Filter = Filter::And(&[Filter::NONLAND, Filter::ControlledBy(PlayerRel::Chosen)]);

card!(
    index = index::SUDDEN_DISAPPEARANCE,
    oracle_id = "dbe28518-d795-4bc5-afa6-63c696c86fca",
    scryfall_id = "a51b792c-b987-49b6-9cc6-80d613c7d065",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sudden Disappearance",
        mana_cost = mana!("{5}{W}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::CaptureMatching {
                filter: &THEIRS,
                then: &[Effect::ExileAll {
                    filter: &Filter::IsRemembered,
                    linked: true
                }]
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
                remember: TriggerRemember::None,
                effects: &[Effect::ReturnLinkedToBattlefield]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    ),],
);
