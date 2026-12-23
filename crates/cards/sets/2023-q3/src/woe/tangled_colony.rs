//! Tangled Colony — {1}{B} — Creature — Rat
//! Oracle: This creature can't block.
//! Oracle: When this creature dies, create X 1/1 black Rat creature tokens with "This token can't block," where X is the amount of damage dealt to it this turn.
//! Set: WOE #113 — Wilds of Eldraine | Scryfall ID: 77111ce8-6469-4bf7-882a-4ded1e5d7cad | Oracle ID: 3f01c327-ba50-4fc3-a930-fa1fb02e34b9
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::TANGLED_COLONY,
    oracle_id = "3f01c327-ba50-4fc3-a930-fa1fb02e34b9",
    scryfall_id = "77111ce8-6469-4bf7-882a-4ded1e5d7cad",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    keywords = KeywordSet::CANT_BLOCK,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Tangled Colony",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::RAT],
        power = Some(3),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::Dies(&Filter::This),
        &[Effect::CreateTokenN {
            token: &generated_tokens::RAT_1_1_BLACK_AA6F088A4,
            amount: Amount::DamageThisTurn {
                to: DamageTo::Source,
                by: &Filter::Any,
                combat: None
            }
        }]
    ),],
);
