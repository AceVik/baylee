//! Even the Odds — {2}{W} — Instant
//! Oracle: Cast this spell only if you control fewer creatures than each opponent.
//! Oracle: Create three 1/1 white Soldier creature tokens.
//! Set: FUT #6 — Future Sight | Scryfall ID: f704cd76-dca8-4526-b03f-7e3753d8fbb5 | Oracle ID: 6cd3605c-7885-4d32-8585-3b0b0f733702
// IMPLEMENTED — "Fewer than each opponent" is false as soon as one opponent has no more
// creatures than you.

use crate::tokens;
use baylee_cards_dsl::prelude::*;

/// An opponent who controls at most as many creatures as you.
const NO_MORE_THAN_YOU: DefenderIs = DefenderIs::Compared {
    what: PlayerMeasure::Controls(&Filter::CREATURE),
    op: AmountCmp::AtMost,
    with: ComparedWith::You,
};

card!(
    index = index::EVEN_THE_ODDS,
    oracle_id = "6cd3605c-7885-4d32-8585-3b0b0f733702",
    scryfall_id = "f704cd76-dca8-4526-b03f-7e3753d8fbb5",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Even the Odds",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[Effect::CreateTokenN {
            token: &tokens::SOLDIER_1_1_WHITE,
            amount: Amount::Fixed(3)
        }],
        condition = Some(Condition::Not(&Condition::PlayerIs(
            PlayerRel::EachOpponent,
            NO_MORE_THAN_YOU
        )))
    ),],
);
