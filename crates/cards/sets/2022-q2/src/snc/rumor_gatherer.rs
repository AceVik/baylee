//! Rumor Gatherer — {1}{W}{W} — Creature — Elf Wizard
//! Oracle: Alliance — Whenever another creature you control enters, scry 1. If this is the second time this ability has resolved this turn, draw a card instead.
//! Set: CLB #705 — Commander Legends: Battle for Baldur's Gate | Scryfall ID: a7782044-616e-4d4f-b38f-93320ba19797 | Oracle ID: 3ceca713-38de-4428-a4f1-2146f6e98393
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::RUMOR_GATHERER,
    oracle_id = "3ceca713-38de-4428-a4f1-2146f6e98393",
    scryfall_id = "a7782044-616e-4d4f-b38f-93320ba19797",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Rumor Gatherer",
        mana_cost = mana!("{1}{W}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELF, subtypes::creature::WIZARD],
        power = Some(2),
        toughness = Some(1),
    ),],
    abilities = &[triggered!(
        Trigger::EntersBattlefield(&Filter::ANOTHER_CREATURE_YOU_CONTROL),
        &[Effect::IfCondition {
            condition: Condition::AmountCompare {
                left: &Amount::ResolutionsThisTurn,
                op: AmountCmp::Equal,
                right: &Amount::Fixed(2)
            },
            then: &[Effect::draw(1)],
            otherwise: &[Effect::Scry {
                amount: Amount::Fixed(1)
            }]
        }]
    ),],
);
