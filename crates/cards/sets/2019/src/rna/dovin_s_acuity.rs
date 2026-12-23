//! Dovin's Acuity — {1}{W}{U} — Enchantment
//! Oracle: When this enchantment enters, you gain 2 life and draw a card.
//! Oracle: Whenever you cast an instant spell during your main phase, you may return this enchantment to its owner's hand.
//! Set: RNA #168 — Ravnica Allegiance | Scryfall ID: 0b191592-7221-422a-8b5a-65f7b1caec1a | Oracle ID: 898e480d-c44e-4080-910a-f53e4ee471e1
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

/// Your turn, in a main phase of it.
static YOUR_MAIN_PHASE: Condition = Condition::All(&[
    Condition::YourTurn,
    Condition::Not(&Condition::BeforeStep(StepKind::FirstMain)),
    Condition::BeforeStep(StepKind::End),
    Condition::Not(&Condition::DuringCombat),
]);

card!(
    index = index::DOVIN_S_ACUITY,
    oracle_id = "898e480d-c44e-4080-910a-f53e4ee471e1",
    scryfall_id = "0b191592-7221-422a-8b5a-65f7b1caec1a",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Dovin's Acuity",
        mana_cost = mana!("{1}{W}{U}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        triggered!(Trigger::ETB, &[Effect::gain_life(2), Effect::draw(1)]),
        triggered!(
            Trigger::SpellCast(&Filter::And(&[
                Filter::HasType(TypeSet::INSTANT),
                Filter::ControlledByYou
            ])),
            &[Effect::MayDo {
                effects: &[Effect::bounce(TargetSpec::ThisObject)]
            }],
            condition = Some(Condition::TriggerOnly(&YOUR_MAIN_PHASE))
        ),
    ],
);
