//! The Council of Four — {3}{W}{U} — Legendary Creature — Human Noble
//! Oracle: Whenever a player draws their second card during their turn, you draw a card.
//! Oracle: Whenever a player casts their second spell during their turn, you create a 2/2 white Knight creature token.
//! Set: CLB #271 — Commander Legends: Battle for Baldur's Gate | Scryfall ID: 0873cfa8-046c-4b14-ae22-3fd6a691f763 | Oracle ID: 3dfb006f-6620-4602-ac3c-d40a5a15a981
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::THE_COUNCIL_OF_FOUR,
    oracle_id = "3dfb006f-6620-4602-ac3c-d40a5a15a981",
    scryfall_id = "0873cfa8-046c-4b14-ae22-3fd6a691f763",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "The Council of Four",
        mana_cost = mana!("{3}{W}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::NOBLE],
        power = Some(0),
        toughness = Some(8),
    ),],
    abilities = &[
        triggered!(
            Trigger::NthCardDrawnInTurn {
                who: PlayerRel::ActivePlayer,
                n: 2
            },
            &[Effect::draw(1)]
        ),
        triggered!(
            Trigger::NthSpellCast {
                n: 2,
                filter: &Filter::ControlledByActivePlayer
            },
            &[Effect::CreateToken {
                token: &generated_tokens::KNIGHT_2_2_WHITE
            }]
        ),
    ],
);
