//! Stormchaser Chimera — {2}{U}{R} — Creature — Chimera
//! Oracle: Flying
//! Oracle: {2}{U}{R}: Scry 1, then reveal the top card of your library. This creature gets +X/+0 until end of turn, where X is that card's mana value. (To scry 1, look at the top card of your library, then you may put that card on the bottom.)
//! Set: CN2 #207 — Conspiracy: Take the Crown | Scryfall ID: 994f8a79-1df9-42e0-a0b0-c9eea47771e9 | Oracle ID: fccc57f6-2555-4ab3-b85a-83b524abe892
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::STORMCHASER_CHIMERA,
    oracle_id = "fccc57f6-2555-4ab3-b85a-83b524abe892",
    scryfall_id = "994f8a79-1df9-42e0-a0b0-c9eea47771e9",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::Red]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Stormchaser Chimera",
        mana_cost = mana!("{2}{U}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::CHIMERA],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[activated!(
        cost!("{2}{U}{R}"),
        &[
            Effect::scry(1),
            Effect::RevealUntilThen {
                library: PlayerRel::You,
                filter: &Filter::Any,
                count: Amount::Fixed(1),
                max_revealed: Some(Amount::Fixed(1)),
                exile_while_revealing: false,
                found: RevealUntilFound::StayInLibrary,
                rest: RevealUntilRest::StayInLibrary,
                then: &[Effect::PumpFilter {
                    filter: &Filter::This,
                    controlled_by: None,
                    power: Amount::EventManaValue,
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn
                }]
            }
        ]
    ),],
);
