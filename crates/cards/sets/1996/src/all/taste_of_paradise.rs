//! Taste of Paradise — {3}{G} — Sorcery
//! Oracle: As an additional cost to cast this spell, you may pay {1}{G} any number of times.
//! Oracle: You gain 3 life plus an additional 3 life for each additional {1}{G} you paid.
//! Set: ALL #100a — Alliances | Scryfall ID: b9248694-88fa-4fe1-9902-f03a41100cd6 | Oracle ID: c9a20d03-b90a-43df-8ab4-ff0b38c90a08
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

/// "An additional 3 life for each additional {1}{G} you paid".
static THREE_EACH: Amount = Amount::Times {
    base: &Amount::TimesCostPaid(0),
    factor: 3,
};

card!(
    index = index::TASTE_OF_PARADISE,
    oracle_id = "c9a20d03-b90a-43df-8ab4-ff0b38c90a08",
    scryfall_id = "b9248694-88fa-4fe1-9902-f03a41100cd6",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Taste of Paradise",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::SORCERY,
        chosen_costs = &[ChosenCost::Repeated {
            cost: cost!("{1}{G}"),
            copies: false
        }],
    ),],
    abilities = &[spell!(&[Effect::GainLife {
        amount: Amount::Plus {
            base: &THREE_EACH,
            offset: 3
        }
    }]),],
);
