//! Ezuri's Predation — {5}{G}{G}{G} — Sorcery
//! Oracle: For each creature your opponents control, create a 4/4 green Phyrexian Beast creature token. Each of those tokens fights a different one of those creatures.
//! Set: DSC #178 — Duskmourn: House of Horror Commander | Scryfall ID: 9a6cd6f6-ae6e-4a77-95ca-64c6882357d5 | Oracle ID: d0dd425b-fdba-41b4-b9e6-f5161610bd7e
// IMPLEMENTED — written by hand from the Oracle text.

use crate::tokens;
use baylee_cards_dsl::prelude::*;

static THEIR_CREATURES: Filter = Filter::And(&[Filter::CREATURE, Filter::ControlledByOpponent]);

card!(
    index = index::EZURI_S_PREDATION,
    oracle_id = "d0dd425b-fdba-41b4-b9e6-f5161610bd7e",
    scryfall_id = "9a6cd6f6-ae6e-4a77-95ca-64c6882357d5",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Ezuri's Predation",
        mana_cost = mana!("{5}{G}{G}{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[Effect::CaptureMatching {
        filter: &THEIR_CREATURES,
        then: &[
            Effect::CreateTokenN {
                token: &tokens::PHYREXIAN_BEAST_4_4_GREEN,
                amount: Amount::RememberedCount
            },
            Effect::FightPairwise {
                fighters: DefinedObjects::Found,
                foes: DefinedObjects::Remembered
            }
        ]
    }]),],
);
