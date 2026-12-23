//! Winds of Qal Sisma — {1}{G} — Instant
//! Oracle: Prevent all combat damage that would be dealt this turn.
//! Oracle: Ferocious — If you control a creature with power 4 or greater, instead prevent all combat damage that would be dealt this turn by creatures your opponents control.
//! Set: FRF #147 — Fate Reforged | Scryfall ID: 0c45d98d-b8bd-409d-bce9-d7d73be735a9 | Oracle ID: e7871b4d-a408-4377-beee-6b1d3c7dd57d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::WINDS_OF_QAL_SISMA,
    oracle_id = "e7871b4d-a408-4377-beee-6b1d3c7dd57d",
    scryfall_id = "0c45d98d-b8bd-409d-bce9-d7d73be735a9",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Winds of Qal Sisma",
        mana_cost = mana!("{1}{G}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(&[Effect::IfCondition {
        condition: Condition::ControlCount(&Filter::YOUR_CREATURE_WITH_POWER_4_OR_GREATER, 1),
        then: &[Effect::PreventAllDamageFromMatchingThisTurn {
            target: None,
            sources: &Filter::OPPONENT_CREATURE,
            combat_only: true
        }],
        otherwise: &[Effect::PreventAllCombatDamageThisTurn]
    }]),],
);
