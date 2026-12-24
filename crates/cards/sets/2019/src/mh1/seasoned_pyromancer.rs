//! Seasoned Pyromancer — {1}{R}{R} — Creature — Human Shaman
//! Oracle: When this creature enters, discard two cards, then draw two cards. For each nonland card discarded this way, create a 1/1 red Elemental creature token.
//! Oracle: {3}{R}{R}, Exile this card from your graveyard: Create two 1/1 red Elemental creature tokens.
//! Set: 2X2 #123 — Double Masters 2022 | Scryfall ID: 1427f615-8430-426e-a669-f9fe12033ac4 | Oracle ID: 02238355-9c84-4ae0-b850-269f460144a8
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SEASONED_PYROMANCER,
    oracle_id = "02238355-9c84-4ae0-b850-269f460144a8",
    scryfall_id = "1427f615-8430-426e-a669-f9fe12033ac4",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Seasoned Pyromancer",
        mana_cost = mana!("{1}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SHAMAN],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[
                Effect::DiscardForPlayers {
                    who: PlayerRel::You,
                    count: 2
                },
                Effect::draw(2),
                Effect::CreateTokenN {
                    token: &generated_tokens::ELEMENTAL_1_1_RED,
                    amount: Amount::ThisWay(ThisWay::DiscardedMatching(&Filter::NONLAND))
                }
            ]
        ),
        activated!(
            cost!("{3}{R}{R}", ExileSelf),
            &[Effect::CreateTokenN {
                token: &generated_tokens::ELEMENTAL_1_1_RED,
                amount: Amount::Fixed(2)
            }],
            zone = ActivationZone::Graveyard
        ),
    ],
);
