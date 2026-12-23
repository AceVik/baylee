//! Hinder — {1}{U}{U} — Instant
//! Oracle: Counter target spell. If that spell is countered this way, put that card on your choice of the top or bottom of its owner's library instead of into that player's graveyard.
//! Set: 2XM #54 — Double Masters | Scryfall ID: 6ebaedfd-3f65-4867-bb59-df548a6eb113 | Oracle ID: c9db6b94-a7b1-4b93-b454-4dead8f85e34
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::HINDER,
    oracle_id = "c9db6b94-a7b1-4b93-b454-4dead8f85e34",
    scryfall_id = "6ebaedfd-3f65-4867-bb59-df548a6eb113",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Hinder",
        mana_cost = mana!("{1}{U}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[Effect::ChooseOne {
            choices: &[
                Effect::CounterTargetSpellTo(CounterDestination::TopOfLibrary),
                Effect::CounterTargetSpellTo(CounterDestination::BottomOfLibrary)
            ]
        }],
        targets = Some(TargetReq::one(TargetSpec::Spell(&Filter::Any)))
    ),],
);
