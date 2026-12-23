//! Plumb the Forbidden — {1}{B} — Instant
//! Oracle: As an additional cost to cast this spell, you may sacrifice one or more creatures. When you do, copy this spell for each creature sacrificed this way.
//! Oracle: You draw a card and lose 1 life.
//! Set: SOC #224 — Secrets of Strixhaven Commander | Scryfall ID: 79c27df1-0c05-4208-a80c-73185ab35424 | Oracle ID: b099fc54-cdbc-46cb-b4e4-7c2ca77b115b
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::PLUMB_THE_FORBIDDEN,
    oracle_id = "b099fc54-cdbc-46cb-b4e4-7c2ca77b115b",
    scryfall_id = "79c27df1-0c05-4208-a80c-73185ab35424",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Plumb the Forbidden",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::INSTANT,
        chosen_costs = &[ChosenCost::AnyNumber {
            each: CostPart::Sacrifice(&Filter::CREATURE),
            less: 0,
            copies: true,
        }],
    ),],
    abilities = &[spell!(&[
        Effect::draw(1),
        Effect::LoseLife {
            amount: Amount::Fixed(1),
            target: PlayerRel::You
        },
    ]),],
);
