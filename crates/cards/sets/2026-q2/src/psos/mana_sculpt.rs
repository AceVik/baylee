//! Mana Sculpt — {1}{U}{U} — Instant
//! Oracle: Counter target spell. If you control a Wizard, add an amount of {C} equal to the amount of mana spent to cast that spell at the beginning of your next main phase.
//! Set: SOS #57 — Secrets of Strixhaven | Scryfall ID: 200c8e3d-c53b-40c7-a29a-fccc1281bfc6 | Oracle ID: 35e2f82e-7ca3-4a92-9134-b7999eef5337
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static WIZARD: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::WIZARD),
    Filter::ControlledByYou,
]);

card!(
    index = index::MANA_SCULPT,
    oracle_id = "35e2f82e-7ca3-4a92-9134-b7999eef5337",
    scryfall_id = "200c8e3d-c53b-40c7-a29a-fccc1281bfc6",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Mana Sculpt",
        mana_cost = mana!("{1}{U}{U}"),
        types = TypeSet::INSTANT
    )],
    abilities = &[spell!(
        &[
            Effect::CounterTargetSpell,
            Effect::IfCondition {
                condition: Condition::ControlCount(&WIZARD, 1),
                then: &[Effect::DelayedManaAmountAtNextMain {
                    color: ManaColor::Colorless,
                    amount: Amount::TargetManaSpentToCast
                }],
                otherwise: &[]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Spell(&Filter::Any)))
    )],
);
