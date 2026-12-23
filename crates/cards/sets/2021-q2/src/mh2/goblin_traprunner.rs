//! Goblin Traprunner — {3}{R} — Creature — Goblin
//! Oracle: Whenever this creature attacks, flip three coins. For each flip you win, create a 1/1 red Goblin creature token that's tapped and attacking.
//! Set: MH2 #130 — Modern Horizons 2 | Scryfall ID: 36f0fd37-eb34-418d-b136-03d816c93034 | Oracle ID: fbdffef0-9119-4650-9f92-58e8a664db6f
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::GOBLIN_TRAPRUNNER,
    oracle_id = "fbdffef0-9119-4650-9f92-58e8a664db6f",
    scryfall_id = "36f0fd37-eb34-418d-b136-03d816c93034",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Goblin Traprunner",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::GOBLIN],
        power = Some(4),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[
            Effect::FlipCoins {
                count: Amount::Fixed(3),
                stop_on_loss: false,
                per_win: &[],
                if_won_all: &[]
            },
            Effect::CreateTokenAttacking {
                token: &generated_tokens::GOBLIN_1_1_RED,
                amount: Amount::CoinsWonThisResolution,
                sacrifice_at_next_end_step: false
            },
        ]
    ),],
);
