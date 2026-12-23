//! Sarkhan's Dragonfire — {3}{R}{R} — Sorcery
//! Oracle: Sarkhan's Dragonfire deals 3 damage to any target.
//! Oracle: Look at the top five cards of your library. You may reveal a red card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
//! Set: M19 #298 — Core Set 2019 | Scryfall ID: b96a7320-089a-4a7e-813f-49ca1620df76 | Oracle ID: 2a08d878-7816-4d0a-9532-4f2d3c8eee90
// IMPLEMENTED — hand-authored: the card script leaves out "in a random order".

use baylee_cards_dsl::prelude::*;

static RED: Filter = Filter::HasColor(ColorSet::from_slice(&[Color::Red]));

card!(
    index = index::SARKHAN_S_DRAGONFIRE,
    oracle_id = "2a08d878-7816-4d0a-9532-4f2d3c8eee90",
    scryfall_id = "b96a7320-089a-4a7e-813f-49ca1620df76",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sarkhan's Dragonfire",
        mana_cost = mana!("{3}{R}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::DealDamage {
                amount: Amount::Fixed(3),
                target: TargetSpec::AnyTarget
            },
            Effect::LookAtTopFind {
                found: Find::HAND,
                count: 5,
                filter: &RED,
                random: true
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::AnyTarget))
    ),],
);
