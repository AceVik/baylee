//! Needlebite Trap — {5}{B}{B} — Instant — Trap
//! Oracle: If an opponent gained life this turn, you may pay {B} rather than pay this spell's mana cost.
//! Oracle: Target player loses 5 life and you gain 5 life.
//! Set: ZEN #105 — Zendikar | Scryfall ID: 8dee4c4e-9505-43e5-88af-db5f9e56a749 | Oracle ID: c8fedb0e-27d5-4fae-8058-3e9666a9661d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::NEEDLEBITE_TRAP,
    oracle_id = "c8fedb0e-27d5-4fae-8058-3e9666a9661d",
    scryfall_id = "8dee4c4e-9505-43e5-88af-db5f9e56a749",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Needlebite Trap",
        mana_cost = mana!("{5}{B}{B}"),
        types = TypeSet::INSTANT,
        subtypes = &[subtypes::spell::TRAP],
        alternative_costs = &[AlternativeCost {
            cost: cost!("{B}"),
            condition: AltCondition::If(&Condition::AmountAtLeast(
                Amount::LifeGainedThisTurn(PlayerRel::EachOpponent),
                1
            ))
        }],
    ),],
    abilities = &[spell!(
        &[
            Effect::LoseLife {
                amount: Amount::Fixed(5),
                target: PlayerRel::Chosen
            },
            Effect::gain_life(5)
        ],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    ),],
);
