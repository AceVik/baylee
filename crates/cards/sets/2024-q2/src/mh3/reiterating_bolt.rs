//! Reiterating Bolt — {1}{R} — Sorcery
//! Oracle: Replicate—Pay {E}{E}{E}. (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)
//! Oracle: Reiterating Bolt deals 3 damage to target creature or planeswalker.
//! Set: MH3 #134 — Modern Horizons 3 | Scryfall ID: 51f57902-85d1-4c40-b79c-6cffafb4557a | Oracle ID: 371da0d8-3845-458e-9b0a-6477017b890e
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

/// "Target creature or planeswalker".
static CREATURE_OR_WALKER: Filter = Filter::HasType(TypeSet::CREATURE.union(TypeSet::PLANESWALKER));

card!(
    index = index::REITERATING_BOLT,
    oracle_id = "371da0d8-3845-458e-9b0a-6477017b890e",
    scryfall_id = "51f57902-85d1-4c40-b79c-6cffafb4557a",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Reiterating Bolt",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::SORCERY,
        chosen_costs = &[ChosenCost::Repeated {
            cost: cost!(PayEnergy(3)),
            copies: true
        }],
    ),],
    abilities = &[spell!(
        &[Effect::DealDamage {
            amount: Amount::Fixed(3),
            target: TargetSpec::Object(&CREATURE_OR_WALKER),
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&CREATURE_OR_WALKER)))
    ),],
);
