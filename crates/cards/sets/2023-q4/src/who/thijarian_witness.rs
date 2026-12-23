//! Thijarian Witness — {1}{G} — Creature — Alien Cleric
//! Oracle: Flash
//! Oracle: Bear Witness — Whenever another creature dies, if it was attacking or blocking alone, exile it and investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
//! Set: WHO #111 — Doctor Who | Scryfall ID: da05e23b-419f-4023-9ad4-1227bb1b53be | Oracle ID: d273033b-3b8b-4ce9-afe8-208d82dd20f1
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static DIED_ALONE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Another,
    Filter::Is(Trait::AttackingOrBlockingAlone),
]);

card!(
    index = index::THIJARIAN_WITNESS,
    oracle_id = "d273033b-3b8b-4ce9-afe8-208d82dd20f1",
    scryfall_id = "da05e23b-419f-4023-9ad4-1227bb1b53be",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::FLASH,
    faces = &[face!(
        name = "Thijarian Witness",
        mana_cost = mana!("{1}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ALIEN, subtypes::creature::CLERIC],
        power = Some(0),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::Dies(&DIED_ALONE),
        &[
            Effect::ExileEventCardFromGraveyard,
            Effect::CreateToken {
                token: &generated_tokens::CLUE
            }
        ]
    ),],
);
