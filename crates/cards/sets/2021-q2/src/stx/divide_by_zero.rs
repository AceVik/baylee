//! Divide by Zero — {2}{U} — Instant
//! Oracle: Return target spell or permanent with mana value 1 or greater to its owner's hand.
//! Oracle: Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or discard a card to draw a card.)
//! Set: STX #41 — Strixhaven: School of Mages | Scryfall ID: 1958d96e-ec44-48ab-80b1-5b01a24ac7b8 | Oracle ID: 7b1c1a0c-f443-4eb5-a430-9eea886361ca
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::DIVIDE_BY_ZERO,
    oracle_id = "7b1c1a0c-f443-4eb5-a430-9eea886361ca",
    scryfall_id = "1958d96e-ec44-48ab-80b1-5b01a24ac7b8",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Divide by Zero",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::bounce(TargetSpec::StackOrBattlefield(&Filter::CmcAtLeast(1))),
            Effect::Learn,
        ],
        targets = Some(TargetReq::one(TargetSpec::StackOrBattlefield(
            &Filter::CmcAtLeast(1)
        )))
    ),],
);
