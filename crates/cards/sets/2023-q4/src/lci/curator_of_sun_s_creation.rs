//! Curator of Sun's Creation — {3}{R} — Creature — Human Artificer
//! Oracle: Whenever you discover, discover again for the same value. This ability triggers only once each turn.
//! Set: LCI #141 — The Lost Caverns of Ixalan | Scryfall ID: a144d0b3-678d-4f4c-a9b0-22af19f5cf9f | Oracle ID: 0e636c98-67c7-4f02-b909-5d43e276fa41
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::CURATOR_OF_SUN_S_CREATION,
    oracle_id = "0e636c98-67c7-4f02-b909-5d43e276fa41",
    scryfall_id = "a144d0b3-678d-4f4c-a9b0-22af19f5cf9f",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Curator of Sun's Creation",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::ARTIFICER],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::Performs {
            action: KeywordAction::Discover,
            who: PlayerRel::You,
            filter: &Filter::Any
        },
        &[Effect::DiscoverAmount {
            mana_value: Amount::EventAmount
        }],
        once_per_turn = true
    )],
);
