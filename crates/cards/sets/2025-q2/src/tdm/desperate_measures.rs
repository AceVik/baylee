//! Desperate Measures — {B} — Instant
//! Oracle: Target creature gets +1/-1 until end of turn. When it dies under your control this turn, draw two cards.
//! Set: TDM #78 — Tarkir: Dragonstorm | Scryfall ID: ccbc6fd0-42bc-4e8b-96bc-69a631ba7106 | Oracle ID: f1f3df1c-5c51-445a-b66d-eee4aab23691
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

/// "It dies under your control": the watched creature, controlled by you as
/// it leaves the battlefield.
static IT_UNDER_YOUR_CONTROL: Filter = Filter::And(&[Filter::This, Filter::ControlledByYou]);

card!(
    index = index::DESPERATE_MEASURES,
    oracle_id = "f1f3df1c-5c51-445a-b66d-eee4aab23691",
    scryfall_id = "ccbc6fd0-42bc-4e8b-96bc-69a631ba7106",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Desperate Measures",
        mana_cost = mana!("{B}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::PumpTarget {
                power: Amount::Fixed(1),
                toughness: Amount::NegXFixed(1),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            },
            Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::OnTrigger {
                    trigger: &Trigger::Dies(&IT_UNDER_YOUR_CONTROL),
                    watch: TriggerRemember::FirstTarget,
                    duration: DelayedDuration::OneShotThisTurn
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::None,
                effects: &[Effect::draw(2)]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
