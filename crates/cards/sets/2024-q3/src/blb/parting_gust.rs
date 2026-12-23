//! Parting Gust — {W}{W} — Instant
//! Oracle: Gift a tapped Fish (You may promise an opponent a gift as you cast this spell. If you do, they create a tapped 1/1 blue Fish creature token before its other effects.)
//! Oracle: Exile target nontoken creature. If the gift wasn't promised, return that card to the battlefield under its owner's control with a +1/+1 counter on it at the beginning of the next end step.
//! Set: BLB #24 — Bloomburrow | Scryfall ID: 1086e826-94b8-4398-8a38-d8eacca56a43 | Oracle ID: 367bb252-41e1-4f98-9d22-442dd332cccf
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::PARTING_GUST,
    oracle_id = "367bb252-41e1-4f98-9d22-442dd332cccf",
    scryfall_id = "1086e826-94b8-4398-8a38-d8eacca56a43",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Parting Gust",
        mana_cost = mana!("{W}{W}"),
        types = TypeSet::INSTANT,
        gift = Some(GiftKind::TappedFish),
    ),],
    abilities = &[spell!(
        &[
            Effect::exile(TargetSpec::Object(&Filter::NONTOKEN_CREATURE)),
            Effect::IfCondition {
                condition: Condition::Not(&Condition::GiftWasPromised),
                then: &[Effect::RegisterDelayedTrigger {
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
                        tapped: false,
                        face: None,
                        counters: Some((CounterKind::P1P1, Amount::Fixed(1))),
                        modifiers: &[],
                        duration: Duration::Indefinitely,
                        attach_source: false,
                        when_source_leaves: None
                    }]
                }],
                otherwise: &[]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(
            &Filter::NONTOKEN_CREATURE
        )))
    ),],
);
