//! Myr Custodian — {3} — Artifact Creature — Myr
//! Oracle: When this creature enters, scry 2. Then each opponent may scry 1. (To scry X, a player looks at the top X cards of their library, then puts any number of them on the bottom and the rest on top in any order.)
//! Set: ONE #235 — Phyrexia: All Will Be One | Scryfall ID: 56bfdd21-4d46-4ec2-ba25-f16b6993f1a8 | Oracle ID: 43923f24-7e95-4934-9a5c-8d9a5e06ddea
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MYR_CUSTODIAN,
    oracle_id = "43923f24-7e95-4934-9a5c-8d9a5e06ddea",
    scryfall_id = "56bfdd21-4d46-4ec2-ba25-f16b6993f1a8",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Myr Custodian",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::MYR],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[
            Effect::scry(2),
            Effect::ForEachPlayer {
                players: PlayerRel::EachOpponent,
                effects: &[Effect::MayDoFor {
                    player: PlayerRel::EventPlayer,
                    effects: &[Effect::PlayerScries {
                        player: PlayerRel::EventPlayer,
                        amount: Amount::Fixed(1)
                    }]
                }]
            }
        ]
    ),],
);
