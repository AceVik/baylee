//! Reef Worm — {3}{U} — Creature — Worm
//! Oracle: When this creature dies, create a 3/3 blue Fish creature token with "When this token dies, create a 6/6 blue Whale creature token with 'When this token dies, create a 9/9 blue Kraken creature token.'"
//! Set: MH3 #271 — Modern Horizons 3 | Scryfall ID: 25576181-a5a4-4baf-a2b4-fbfe13fb9df6 | Oracle ID: e3ad5cbc-4245-4e1e-8204-509381fa0c1c
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::REEF_WORM,
    oracle_id = "e3ad5cbc-4245-4e1e-8204-509381fa0c1c",
    scryfall_id = "25576181-a5a4-4baf-a2b4-fbfe13fb9df6",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Reef Worm",
        mana_cost = mana!("{3}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::WORM],
        power = Some(0),
        toughness = Some(1)
    )],
    abilities = &[triggered!(
        Trigger::Dies(&Filter::This),
        &[Effect::CreateToken {
            token: &generated_tokens::FISH_3_3_BLUE_OF_REEF_WORM
        }]
    )],
);
