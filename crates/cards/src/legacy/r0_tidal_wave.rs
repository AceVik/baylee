//! Tidal Wave as rules revision 0 plays it.
//! The token it makes is sacrificed at the delayed time by whoever controls
//! it then (fixed in revision 1: only by the ability's controller, while
//! they control it, CR 701.21a). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

card!(
    index = index::TIDAL_WAVE,
    oracle_id = "c5f5b7e5-af1e-4c8a-8d44-3e2152955d4e",
    scryfall_id = "9898c19f-7341-4be9-b592-bac884e55c84",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Tidal Wave",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(&[
        Effect::CreateToken {
            token: &generated_tokens::WALL_5_5_BLUE_DEFENDER
        },
        Effect::AtNextEndStepForCreatedTokens {
            effects: &[Effect::SacrificeEvent]
        }
    ]),],
);
