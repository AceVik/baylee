//! Leadership Vacuum — {2}{U} — Instant
//! Oracle: Target player returns each commander they control from the battlefield to the command zone.
//! Oracle: Draw a card.
//! Set: C19 #9 — Commander 2019 | Scryfall ID: 4fa953a9-171c-4532-a352-40ce27eed3c4 | Oracle ID: 5f9dd005-1648-451e-b888-69ef81331c95
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static THEIR_COMMANDERS: Filter =
    Filter::And(&[Filter::IsCommander, Filter::ControlledBy(PlayerRel::Chosen)]);

card!(
    index = index::LEADERSHIP_VACUUM,
    oracle_id = "5f9dd005-1648-451e-b888-69ef81331c95",
    scryfall_id = "4fa953a9-171c-4532-a352-40ce27eed3c4",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Leadership Vacuum",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::ToCommandZone {
                cards: DefinedObjects::AllInZone {
                    zone: ZoneSel::Battlefield,
                    filter: &THEIR_COMMANDERS
                }
            },
            Effect::draw(1)
        ],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    ),],
);
