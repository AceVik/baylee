//! Heartwood Storyteller — {1}{G}{G} — Creature — Treefolk
//! Oracle: Whenever a player casts a noncreature spell, each of that player's opponents may draw a card.
//! Set: TSR #209 — Time Spiral Remastered | Scryfall ID: 7a5e2f7a-8cfe-4d1b-a68d-7e6d8d10bd27 | Oracle ID: 82e6da87-f8a4-4897-bf0f-c0f2cd06b8b1
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::HEARTWOOD_STORYTELLER,
    oracle_id = "82e6da87-f8a4-4897-bf0f-c0f2cd06b8b1",
    scryfall_id = "7a5e2f7a-8cfe-4d1b-a68d-7e6d8d10bd27",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Heartwood Storyteller",
        mana_cost = mana!("{1}{G}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::TREEFOLK],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::SpellCast(&Filter::NONCREATURE),
        &[Effect::CaptureAffected {
            first: &[Effect::AskPlayers {
                players: PlayerRel::OpponentsOf(Whose::EventPlayer),
                hand: 0,
            }],
            then: &[Effect::DrawCardsFor {
                amount: Amount::Fixed(1),
                who: PlayerRel::RememberedPlayer,
            }],
        }]
    ),],
);
