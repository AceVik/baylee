//! Might of the Nephilim — {1}{G} — Instant
//! Oracle: Target creature gets +2/+2 until end of turn for each of its colors.
//! Set: DIS #88 — Dissension | Scryfall ID: ca5c4a29-0650-4b9e-af6b-39bee19167ad | Oracle ID: 4fda9b70-8da5-4292-b05a-0a0e5a2ad809
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::MIGHT_OF_THE_NEPHILIM,
    oracle_id = "4fda9b70-8da5-4292-b05a-0a0e5a2ad809",
    scryfall_id = "ca5c4a29-0650-4b9e-af6b-39bee19167ad",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Might of the Nephilim",
        mana_cost = mana!("{1}{G}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[Effect::PumpTarget {
            power: Amount::Times {
                base: &Amount::DistinctColorsAmong(&Filter::Reference),
                factor: 2
            },
            toughness: Amount::Times {
                base: &Amount::DistinctColorsAmong(&Filter::Reference),
                factor: 2
            },
            keywords: KeywordSet::EMPTY,
            duration: Duration::UntilEndOfTurn
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
