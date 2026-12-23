//! Rebellion of the Flamekin — {3}{R} — Kindred Enchantment — Elemental
//! Oracle: Whenever you clash, you may pay {1}. If you do, create a 3/1 red Elemental Shaman creature token. If you won, that token gains haste until end of turn. (This ability triggers after the clash ends.)
//! Set: LRW #188 — Lorwyn | Scryfall ID: abd2c8cb-4852-4bde-b2cf-72ceb9b0dd3e | Oracle ID: 0e2a283b-c06a-4b54-a627-5b4959318b1a
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::REBELLION_OF_THE_FLAMEKIN,
    oracle_id = "0e2a283b-c06a-4b54-a627-5b4959318b1a",
    scryfall_id = "abd2c8cb-4852-4bde-b2cf-72ceb9b0dd3e",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Rebellion of the Flamekin",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::KINDRED.union(TypeSet::ENCHANTMENT),
        subtypes = &[subtypes::creature::ELEMENTAL],
    ),],
    abilities = &[triggered!(
        Trigger::Clashed {
            who: PlayerRel::You,
            won_only: false
        },
        &[Effect::PlayerMayPayManaThen {
            player: PlayerRel::You,
            cost: mana!("{1}"),
            effects: &[Effect::IfCondition {
                condition: Condition::AmountAtLeast(Amount::EventAmount, 1),
                then: &[Effect::CreateTokenModified {
                    token: &generated_tokens::ELEMENTAL_SHAMAN_3_1_RED,
                    amount: Amount::Fixed(1),
                    tapped: false,
                    haste: true
                }],
                otherwise: &[Effect::CreateToken {
                    token: &generated_tokens::ELEMENTAL_SHAMAN_3_1_RED
                }]
            }]
        }]
    )],
);
