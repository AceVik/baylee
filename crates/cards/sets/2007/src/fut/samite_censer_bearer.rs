//! Samite Censer-Bearer — {W} — Creature — Human Rebel Cleric
//! Oracle: {W}, Sacrifice this creature: Prevent the next 1 damage that would be dealt to each creature you control this turn.
//! Set: FUT #15 — Future Sight | Scryfall ID: 7de6aeea-0144-4148-b7a6-47b703f64af9 | Oracle ID: e980e565-2612-467e-aff1-e0a9ec1b80e9
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SAMITE_CENSER_BEARER,
    oracle_id = "e980e565-2612-467e-aff1-e0a9ec1b80e9",
    scryfall_id = "7de6aeea-0144-4148-b7a6-47b703f64af9",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Samite Censer-Bearer",
        mana_cost = mana!("{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::REBEL,
            subtypes::creature::CLERIC
        ],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[activated!(
        cost!("{W}", SacrificeSelf),
        &[Effect::ForEachMatching {
            filter: &Filter::YOUR_CREATURE,
            effects: &[Effect::PreventNextDamage {
                target: TargetSpec::EventObject,
                amount: Amount::Fixed(1)
            }]
        }]
    ),],
);
