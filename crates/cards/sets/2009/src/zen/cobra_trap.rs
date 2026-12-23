//! Cobra Trap — {4}{G}{G} — Instant — Trap
//! Oracle: If a noncreature permanent under your control was destroyed this turn by a spell or ability an opponent controlled, you may pay {G} rather than pay this spell's mana cost.
//! Oracle: Create four 1/1 green Snake creature tokens.
//! Set: C15 #180 — Commander 2015 | Scryfall ID: a8954f5e-9904-426f-9b66-8cdf86438f6a | Oracle ID: f3953f48-01c0-4647-9e4a-d70708d01e33
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::COBRA_TRAP,
    oracle_id = "f3953f48-01c0-4647-9e4a-d70708d01e33",
    scryfall_id = "a8954f5e-9904-426f-9b66-8cdf86438f6a",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Cobra Trap",
        mana_cost = mana!("{4}{G}{G}"),
        types = TypeSet::INSTANT,
        subtypes = &[subtypes::spell::TRAP],
        alternative_costs = &[AlternativeCost {
            cost: cost!("{G}"),
            condition: AltCondition::If(&Condition::AmountAtLeast(
                Amount::TimesDoneThisTurn(
                    PlayerRel::You,
                    &[TurnDeed::NoncreatureDestroyedByOpponent]
                ),
                1
            ))
        }],
    ),],
    abilities = &[spell!(&[Effect::CreateTokenN {
        token: &generated_tokens::SNAKE_1_1_GREEN,
        count: Amount::Fixed(4)
    }]),],
);
