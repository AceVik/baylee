//! Eiganjo Free-Riders — {3}{W} — Creature — Human Soldier
//! Oracle: Flying
//! Oracle: At the beginning of your upkeep, return a white creature you control to its owner's hand.
//! Set: SOK #8 — Saviors of Kamigawa | Scryfall ID: fe47bbc5-6f7f-4135-9e83-9e2a428c97f5 | Oracle ID: 0e381b7e-2d32-4a9a-a327-e9dd1236dc1b
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_WHITE_CREATURE: Filter = Filter::And(&[
    Filter::YOUR_CREATURE,
    Filter::HasColor(ColorSet::from_slice(&[Color::White])),
]);

card!(
    index = index::EIGANJO_FREE_RIDERS,
    oracle_id = "0e381b7e-2d32-4a9a-a327-e9dd1236dc1b",
    scryfall_id = "fe47bbc5-6f7f-4135-9e83-9e2a428c97f5",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::FLYING,
    faces = &[face!(
        name = "Eiganjo Free-Riders",
        mana_cost = mana!("{3}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SOLDIER],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::Upkeep,
            whose: PlayerRel::You
        },
        &[Effect::ReturnChosenToHand {
            who: PlayerRel::You,
            filter: &YOUR_WHITE_CREATURE
        }]
    ),],
);
