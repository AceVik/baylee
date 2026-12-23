//! Mary Read and Anne Bonny — {1}{U}{R} — Legendary Creature — Human Assassin Pirate
//! Oracle: Haste
//! Oracle: {T}: Draw a card, then discard a card.
//! Oracle: Whenever you discard an Island, Pirate, or Vehicle card, create a tapped Treasure token.
//! Set: ACR #61 — Assassin's Creed | Scryfall ID: 116bf8c6-8488-4eff-b350-b3ea821353b1 | Oracle ID: 5182de2d-aceb-450e-bd20-8bc7db124334
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ISLAND_PIRATE_OR_VEHICLE: Filter = Filter::Or(&[
    Filter::HasSubtype(subtypes::land::ISLAND),
    Filter::HasSubtype(subtypes::creature::PIRATE),
    Filter::HasSubtype(subtypes::artifact::VEHICLE),
]);

card!(
    index = index::MARY_READ_AND_ANNE_BONNY,
    oracle_id = "5182de2d-aceb-450e-bd20-8bc7db124334",
    scryfall_id = "116bf8c6-8488-4eff-b350-b3ea821353b1",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Red]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::HASTE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Mary Read and Anne Bonny",
        mana_cost = mana!("{1}{U}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::ASSASSIN,
            subtypes::creature::PIRATE
        ],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        activated!(
            Cost::TAP,
            &[
                Effect::draw(1),
                Effect::DiscardForPlayers {
                    who: PlayerRel::You,
                    count: 1
                }
            ]
        ),
        triggered!(
            Trigger::Discarded {
                who: PlayerRel::You,
                filter: &ISLAND_PIRATE_OR_VEHICLE
            },
            &[Effect::CreateTokenModified {
                token: &generated_tokens::TREASURE,
                amount: Amount::Fixed(1),
                tapped: true,
                haste: false
            }]
        ),
    ],
);
