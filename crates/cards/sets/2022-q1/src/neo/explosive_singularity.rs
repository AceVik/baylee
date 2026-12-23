//! Explosive Singularity — {8}{R}{R} — Sorcery
//! Oracle: As an additional cost to cast this spell, you may tap any number of untapped creatures you control. This spell costs {1} less to cast for each creature tapped this way.
//! Oracle: Explosive Singularity deals 10 damage to any target.
//! Set: NEO #140 — Kamigawa: Neon Dynasty | Scryfall ID: e6cdd822-44a1-4d58-9de4-69fc56eae255 | Oracle ID: 30d79f61-f9d9-441a-b600-83721af8553b
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::EXPLOSIVE_SINGULARITY,
    oracle_id = "30d79f61-f9d9-441a-b600-83721af8553b",
    scryfall_id = "e6cdd822-44a1-4d58-9de4-69fc56eae255",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Explosive Singularity",
        mana_cost = mana!("{8}{R}{R}"),
        types = TypeSet::SORCERY,
        chosen_costs = &[ChosenCost::AnyNumber {
            each: CostPart::TapOther(&Filter::CREATURE),
            less: 1,
            copies: false,
        }],
    ),],
    abilities = &[spell!(
        &[Effect::DealDamage {
            amount: Amount::Fixed(10),
            target: TargetSpec::AnyTarget,
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyTarget))
    ),],
);
