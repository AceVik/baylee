//! Fanatic of the Harrowing — {3}{B} — Creature — Human Cleric
//! Oracle: When this creature enters, each player discards a card. If you discarded a card this way, draw a card.
//! Set: DSK #96 — Duskmourn: House of Horror | Scryfall ID: 2a0acb05-91e0-4f7c-b48b-99e1068fad16 | Oracle ID: 878e5e0d-beb9-4f8d-a640-62140c907e52
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::FANATIC_OF_THE_HARROWING,
    oracle_id = "878e5e0d-beb9-4f8d-a640-62140c907e52",
    scryfall_id = "2a0acb05-91e0-4f7c-b48b-99e1068fad16",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Fanatic of the Harrowing",
        mana_cost = mana!("{3}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::CLERIC],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[
            Effect::DiscardForPlayers {
                who: PlayerRel::EachPlayer,
                count: 1
            },
            Effect::IfCondition {
                condition: Condition::AmountAtLeast(
                    Amount::ThisWayBy {
                        what: ThisWay::Discarded,
                        who: PlayerRel::You
                    },
                    1
                ),
                then: &[Effect::draw(1)],
                otherwise: &[]
            }
        ]
    ),],
);
