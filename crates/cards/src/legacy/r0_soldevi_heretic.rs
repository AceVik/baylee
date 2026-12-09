//! Soldevi Heretic as rules revision 0 plays it.
//! The Partial definition from before its completion in revision 1, a
//! verbatim copy, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SOLDEVI_HERETIC,
    oracle_id = "eed353a6-757d-47f6-a118-b951ccf95600",
    scryfall_id = "d46accc8-b926-4443-bc12-dfd5870b2d2e",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::White]),
    faces = &[face!(
        name = "Soldevi Heretic",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::CLERIC],
        power = Some(2),
        toughness = Some(2),
    ),],
    coverage = Coverage::Partial(
        "The {W}, {T} ability is not played: its opponent can be targeted in the second target group, but no effect-player reference reads that independently bound second targeted player for the optional draw; the shield without the draw would play stronger than printed. Only the 2/2 body is played."
    ),
);
