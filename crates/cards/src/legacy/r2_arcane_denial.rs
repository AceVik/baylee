//! Arcane Denial as rules revision 2 holds it: the stub, with no ability
//! (held back since the Argon review of 23.10.2026, completed in revision
//! 3). No record holds a stub, but the training encoding of a revision below
//! 3 reads every card of the pool, so the copy keeps that encoding as it was.
//! A verbatim copy of the definition from before the fix. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::ARCANE_DENIAL,
    oracle_id = "ab1cc360-b9de-48d9-9983-4dfe4a7d2a37",
    scryfall_id = "5eb843ef-b223-40d0-a461-54b16d188d0e",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    faces = &[face!(
        name = "Arcane Denial",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::INSTANT,
    ),],
);

// TODO(card): implement abilities, see docs/card-dsl.md.
