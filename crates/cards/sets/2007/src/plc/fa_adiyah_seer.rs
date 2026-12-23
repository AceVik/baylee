//! Fa'adiyah Seer — {1}{G} — Creature — Human Shaman
//! Oracle: {T}: Draw a card and reveal it. If it isn't a land card, discard it.
//! Set: PLST #DMR-160 — The List | Scryfall ID: 966166ce-4bd4-4cfb-9b9b-b4f0dbe52502 | Oracle ID: 8ba2f559-f9bd-48ef-9fef-6dffe768f4ed
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::FA_ADIYAH_SEER,
    oracle_id = "8ba2f559-f9bd-48ef-9fef-6dffe768f4ed",
    scryfall_id = "966166ce-4bd4-4cfb-9b9b-b4f0dbe52502",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Fa'adiyah Seer",
        mana_cost = mana!("{1}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SHAMAN],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[activated!(
        Cost::TAP,
        &[Effect::DrawRevealDiscardUnless {
            keep: &Filter::LAND
        }]
    ),],
);
