//! Tide of War — {4}{R}{R} — Enchantment
//! Oracle: Whenever one or more creatures block, flip a coin. If you win the flip, each blocking creature is sacrificed by its controller. If you lose the flip, each blocked creature is sacrificed by its controller.
//! Set: CHK #194 — Champions of Kamigawa | Scryfall ID: 43b5bd60-87ed-41d2-bbcb-bd4a40a772c9 | Oracle ID: cb14b713-55e9-40cb-b769-6abe8e359580
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::TIDE_OF_WAR,
    oracle_id = "cb14b713-55e9-40cb-b769-6abe8e359580",
    scryfall_id = "43b5bd60-87ed-41d2-bbcb-bd4a40a772c9",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Tide of War",
        mana_cost = mana!("{4}{R}{R}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[triggered!(
        Trigger::AtOnce {
            what: AtOnce::Block,
            filter: &Filter::CREATURE
        },
        &[Effect::FlipCoin {
            won: &[Effect::SacrificeAll {
                filter: &Filter::Blocking
            }],
            lost: &[Effect::SacrificeAll {
                filter: &Filter::Blocked
            }]
        }]
    )],
);
