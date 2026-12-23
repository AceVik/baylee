//! Devouring Tendrils — {1}{G} — Sorcery
//! Oracle: Target creature you control deals damage equal to its power to target creature or planeswalker you don't control. When the permanent you don't control dies this turn, you gain 2 life.
//! Set: STX #126 — Strixhaven: School of Mages | Scryfall ID: f7444555-da19-4d2d-ad81-233c54fbb78e | Oracle ID: c0112586-3826-452e-9e44-7e6edd197f78
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static NOT_YOURS: Filter = Filter::And(&[
    Filter::CREATURE_OR_PLANESWALKER,
    Filter::Not(&Filter::ControlledByYou),
]);

card!(
    index = index::DEVOURING_TENDRILS,
    oracle_id = "c0112586-3826-452e-9e44-7e6edd197f78",
    scryfall_id = "f7444555-da19-4d2d-ad81-233c54fbb78e",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Devouring Tendrils",
        mana_cost = mana!("{1}{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        // The delayed trigger watches the first target, so the permanent you
        // don't control is that one and your creature the second.
        &[
            Effect::DamageEqualToPower {
                dealer: TargetSlot::Second,
                to: TargetSlot::First
            },
            Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::OnTrigger {
                    trigger: &Trigger::Dies(&Filter::This),
                    watch: TriggerRemember::FirstTarget,
                    duration: DelayedDuration::OneShotThisTurn
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::None,
                effects: &[Effect::GainLife {
                    amount: Amount::Fixed(2)
                }]
            },
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&NOT_YOURS))),
        second_targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE)))
    ),],
);
