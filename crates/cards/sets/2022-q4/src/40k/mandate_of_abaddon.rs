//! Mandate of Abaddon — {3}{B} — Sorcery
//! Oracle: Choose target creature you control. Destroy all creatures with power less than that creature's power.
//! Set: 40K #40 — Warhammer 40,000 Commander | Scryfall ID: b63fa88b-a177-49b7-a583-a0a041313f77 | Oracle ID: 20582c7b-edd3-4189-98ec-8fabd39034b0
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static WEAKER: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::PowerAtLeastAmount(&Amount::TargetPower)),
]);

card!(
    index = index::MANDATE_OF_ABADDON,
    oracle_id = "20582c7b-edd3-4189-98ec-8fabd39034b0",
    scryfall_id = "b63fa88b-a177-49b7-a583-a0a041313f77",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Mandate of Abaddon",
        mana_cost = mana!("{3}{B}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[Effect::destroy_all(&WEAKER)],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE)))
    ),],
);
