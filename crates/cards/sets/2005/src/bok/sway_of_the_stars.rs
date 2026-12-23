//! Sway of the Stars — {8}{U}{U} — Sorcery
//! Oracle: Each player shuffles their hand, graveyard, and all permanents they own into their library, then draws seven cards. Each player's life total becomes 7.
//! Set: BOK #54 — Betrayers of Kamigawa | Scryfall ID: 5eb58d9e-d181-4167-8b80-64b238183bdb | Oracle ID: c4fccdd5-5b51-46b9-9937-9167c108743d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SWAY_OF_THE_STARS,
    oracle_id = "c4fccdd5-5b51-46b9-9937-9167c108743d",
    scryfall_id = "5eb58d9e-d181-4167-8b80-64b238183bdb",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sway of the Stars",
        mana_cost = mana!("{8}{U}{U}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[
        Effect::ShuffleAllIntoLibrary {
            who: PlayerRel::EachPlayer,
            graveyard: true,
            then_draw: false
        },
        Effect::DrawCardsFor {
            amount: Amount::Fixed(7),
            who: PlayerRel::EachPlayer
        },
        Effect::SetLifeTotal {
            who: PlayerRel::EachPlayer,
            amount: Amount::Fixed(7)
        }
    ]),],
);
