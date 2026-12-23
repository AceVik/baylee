//! Savor the Moment — {1}{U}{U} — Sorcery
//! Oracle: Take an extra turn after this one. Skip the untap step of that turn.
//! Set: SHM #50 — Shadowmoor | Scryfall ID: 93a0d9ad-31bf-4561-a5b2-f44a12a2c2c2 | Oracle ID: d5b9b75d-4bf0-4328-9bb3-7b260a0c46af
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SAVOR_THE_MOMENT,
    oracle_id = "d5b9b75d-4bf0-4328-9bb3-7b260a0c46af",
    scryfall_id = "93a0d9ad-31bf-4561-a5b2-f44a12a2c2c2",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Savor the Moment",
        mana_cost = mana!("{1}{U}{U}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[Effect::ExtraTurnWith {
        during: &[Modifier::SkipUntapStep {
            who: PlayerRel::You
        }],
        end_step: &[]
    }]),],
);
