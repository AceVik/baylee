//! Haphazard Bombardment — {5}{R} — Enchantment
//! Oracle: When this enchantment enters, choose four nonenchantment permanents you don't control and put an aim counter on each of them.
//! Oracle: At the beginning of your end step, if two or more permanents you don't control have an aim counter on them, destroy one of those permanents at random.
//! Set: DOM #131 — Dominaria | Scryfall ID: e558a5bd-e8f9-477f-a514-1bf0708f4e9e | Oracle ID: fc1eb1c9-b22b-41a1-8b13-94a0e758db0f
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static A_TARGET: Filter = Filter::And(&[
    Filter::Not(&Filter::ENCHANTMENT),
    Filter::Not(&Filter::ControlledByYou),
]);

static AIMED_AT: Filter = Filter::And(&[
    Filter::Not(&Filter::ControlledByYou),
    Filter::CountersAtLeast(counters::AIM, 1),
]);

card!(
    index = index::HAPHAZARD_BOMBARDMENT,
    oracle_id = "fc1eb1c9-b22b-41a1-8b13-94a0e758db0f",
    scryfall_id = "e558a5bd-e8f9-477f-a514-1bf0708f4e9e",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Haphazard Bombardment",
        mana_cost = mana!("{5}{R}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::CaptureAffected {
                first: &[Effect::ChooseCard {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Battlefield,
                    filter: &A_TARGET,
                    min: 4,
                    max: Amount::Fixed(4),
                    movement: ChooseMove::None,
                    then: &[]
                }],
                then: &[Effect::AddCounterFilter {
                    filter: &Filter::IsRemembered,
                    kind: counters::AIM,
                    amount: Amount::Fixed(1)
                }]
            }]
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::End,
                whose: PlayerRel::You
            },
            &[Effect::DestroyRandom { filter: &AIMED_AT }],
            condition = Some(Condition::BattlefieldCount(&AIMED_AT, 2))
        ),
    ],
);
