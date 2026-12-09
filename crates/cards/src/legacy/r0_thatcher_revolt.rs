//! Thatcher Revolt as rules revision 0 plays it.
//! The token it makes is sacrificed at the delayed time by whoever controls
//! it then (fixed in revision 1: only by the ability's controller, while
//! they control it, CR 701.21a). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

card!(
    index = index::THATCHER_REVOLT,
    oracle_id = "83cdff93-531d-4148-bff7-5312b3b53bf0",
    scryfall_id = "ea28bd68-47a8-47c6-be16-75ae622daf0a",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Thatcher Revolt",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[
        Effect::CreateTokenN {
            token: &generated_tokens::HUMAN_1_1_RED_HASTE,
            amount: Amount::Fixed(3)
        },
        Effect::AtNextEndStepForCreatedTokens {
            effects: &[Effect::SacrificeEvent]
        }
    ]),],
);
