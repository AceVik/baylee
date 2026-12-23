//! Eager Construct — {2} — Artifact Creature — Construct
//! Oracle: When this creature enters, each player may scry 1. (To scry 1, look at the top card of your library, then you may put that card on the bottom.)
//! Set: J25 #749 — Foundations Jumpstart | Scryfall ID: 75bcd27b-e530-4001-977b-0f563dcb8ed1 | Oracle ID: 39363190-7f79-4fae-bcfc-b17ec4e07bfe
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::EAGER_CONSTRUCT,
    oracle_id = "39363190-7f79-4fae-bcfc-b17ec4e07bfe",
    scryfall_id = "75bcd27b-e530-4001-977b-0f563dcb8ed1",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Eager Construct",
        mana_cost = mana!("{2}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::CONSTRUCT],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::ForEachPlayer {
            players: PlayerRel::EachPlayer,
            effects: &[Effect::MayDoFor {
                player: PlayerRel::EventPlayer,
                effects: &[Effect::PlayerScries {
                    player: PlayerRel::EventPlayer,
                    amount: Amount::Fixed(1)
                }]
            }]
        }]
    ),],
);
