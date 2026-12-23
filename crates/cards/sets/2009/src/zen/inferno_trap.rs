//! Inferno Trap — {3}{R} — Instant — Trap
//! Oracle: If you've been dealt damage by two or more creatures this turn, you may pay {R} rather than pay this spell's mana cost.
//! Oracle: Inferno Trap deals 4 damage to target creature.
//! Set: DDN #67 — Duel Decks: Speed vs. Cunning | Scryfall ID: 8c8e6ca4-9678-4032-aca5-c74aac7cd897 | Oracle ID: 83a71000-942b-4472-9521-0e1070a3343b
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::INFERNO_TRAP,
    oracle_id = "83a71000-942b-4472-9521-0e1070a3343b",
    scryfall_id = "8c8e6ca4-9678-4032-aca5-c74aac7cd897",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Inferno Trap",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::INSTANT,
        subtypes = &[subtypes::spell::TRAP],
        alternative_costs = &[AlternativeCost {
            cost: cost!("{R}"),
            condition: AltCondition::If(&Condition::AmountAtLeast(
                Amount::DamageSourcesThisTurn {
                    to: DamageTo::You,
                    by: &Filter::CREATURE
                },
                2
            ))
        }],
    ),],
    abilities = &[spell!(
        &[Effect::DealDamage {
            amount: Amount::Fixed(4),
            target: TargetSpec::Object(&Filter::CREATURE)
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
