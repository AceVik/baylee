//! Dawnglow Infusion — {X}{G/W} — Sorcery
//! Oracle: You gain X life if {G} was spent to cast this spell and X life if {W} was spent to cast this spell. (Do both if {G}{W} was spent.)
//! Set: SHM #225 — Shadowmoor | Scryfall ID: 038bec82-24a0-4764-a1a0-671f597ebc35 | Oracle ID: 4db813f4-3bd1-4177-9cf7-6c9799a343c5
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::DAWNGLOW_INFUSION,
    oracle_id = "4db813f4-3bd1-4177-9cf7-6c9799a343c5",
    scryfall_id = "038bec82-24a0-4764-a1a0-671f597ebc35",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Dawnglow Infusion",
        mana_cost = mana!("{X}{G/W}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[
        Effect::IfCondition {
            condition: Condition::AmountAtLeast(Amount::ManaColorSpentToCast(ManaColor::Green), 1),
            then: &[Effect::GainLife { amount: Amount::X }],
            otherwise: &[]
        },
        Effect::IfCondition {
            condition: Condition::AmountAtLeast(Amount::ManaColorSpentToCast(ManaColor::White), 1),
            then: &[Effect::GainLife { amount: Amount::X }],
            otherwise: &[]
        }
    ]),],
);
