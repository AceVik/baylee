//! Premature Burial — {1}{B} — Sorcery
//! Oracle: Destroy target nonblack creature that entered since your last turn ended.
//! Set: TSR #131 — Time Spiral Remastered | Scryfall ID: b42f83e3-631b-432e-8d2f-f62d3207e95e | Oracle ID: 78d47e49-42bf-404d-b47b-3fbea765ca9a
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static A_NEWCOMER: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::HasColor(ColorSet::of(Color::Black))),
    Filter::Did(Deed::Arrived(None), Since::YourLastTurnEnded),
]);

card!(
    index = index::PREMATURE_BURIAL,
    oracle_id = "78d47e49-42bf-404d-b47b-3fbea765ca9a",
    scryfall_id = "b42f83e3-631b-432e-8d2f-f62d3207e95e",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Premature Burial",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[Effect::destroy(TargetSpec::Object(&A_NEWCOMER))],
        targets = Some(TargetReq::one(TargetSpec::Object(&A_NEWCOMER)))
    ),],
);
