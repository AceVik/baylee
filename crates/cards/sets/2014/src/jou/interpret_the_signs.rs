//! Interpret the Signs — {5}{U} — Sorcery
//! Oracle: Scry 3, then reveal the top card of your library. Draw cards equal to that card's mana value. (To scry 3, look at the top three cards of your library, then put any number of them on the bottom and the rest on top in any order.)
//! Set: CMR #75 — Commander Legends | Scryfall ID: 42dbf049-5c02-4038-86de-fa6b5110cf7e | Oracle ID: 834554f6-3b65-44fd-b1d1-8495b740dbfc
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::INTERPRET_THE_SIGNS,
    oracle_id = "834554f6-3b65-44fd-b1d1-8495b740dbfc",
    scryfall_id = "42dbf049-5c02-4038-86de-fa6b5110cf7e",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Interpret the Signs",
        mana_cost = mana!("{5}{U}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[
        Effect::scry(3),
        Effect::RevealUntilThen {
            library: PlayerRel::You,
            filter: &Filter::Any,
            count: Amount::Fixed(1),
            max_revealed: Some(Amount::Fixed(1)),
            exile_while_revealing: false,
            found: RevealUntilFound::StayInLibrary,
            rest: RevealUntilRest::StayInLibrary,
            then: &[Effect::DrawCards {
                amount: Amount::EventManaValue
            }]
        }
    ]),],
);
