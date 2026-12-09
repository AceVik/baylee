//! Hungry for More as rules revision 0 plays it.
//! The token it makes is sacrificed at the delayed time by whoever controls
//! it then (fixed in revision 1: only by the ability's controller, while
//! they control it, CR 701.21a). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

card!(
    index = index::HUNGRY_FOR_MORE,
    oracle_id = "3eaf1e6b-bf4c-4ea8-83ea-6827470fd802",
    scryfall_id = "ce09c0df-d022-4ebf-8f7f-8a913249e75f",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Hungry for More",
        mana_cost = mana!("{B}{R}"),
        types = TypeSet::SORCERY,
        flashback = Some(mana!("{1}{B}{R}")),
    ),],
    abilities = &[spell!(&[
        Effect::CreateToken {
            token: &generated_tokens::VAMPIRE_3_1_BLACK_RED_HASTE_LIFELINK_TRAMPLE
        },
        Effect::AtNextEndStepForCreatedTokens {
            effects: &[Effect::SacrificeEvent]
        }
    ]),],
);
