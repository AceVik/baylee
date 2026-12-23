//! Bathe in Light — {1}{W} — Instant
//! Oracle: Radiance — Choose a color. Target creature and each other creature that shares a color with it gain protection from the chosen color until end of turn.
//! Set: CMA #6 — Commander Anthology | Scryfall ID: d1d6dc01-278e-44cc-a488-7e3c2f2e0861 | Oracle ID: 8e862a8e-7954-43ad-9bc0-09ce7b9859f0
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static RADIANCE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Or(&[
        Filter::Reference,
        Filter::SharesAColorWith(&Filter::Reference),
    ]),
]);

card!(
    index = index::BATHE_IN_LIGHT,
    oracle_id = "8e862a8e-7954-43ad-9bc0-09ce7b9859f0",
    scryfall_id = "d1d6dc01-278e-44cc-a488-7e3c2f2e0861",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Bathe in Light",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::ChooseColor,
            Effect::GrantProtectionFromChosenColorUntilEot { filter: &RADIANCE }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
