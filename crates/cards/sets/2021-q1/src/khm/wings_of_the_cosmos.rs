//! Wings of the Cosmos — {W} — Instant
//! Oracle: Target creature gets +1/+3 and gains flying until end of turn. Untap it.
//! Set: KHM #39 — Kaldheim | Scryfall ID: d6b26c95-f90d-43fb-8c99-2a3aa13ac2c6 | Oracle ID: afa9cf24-cd02-41f5-9141-f6ff6f27d528
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::WINGS_OF_THE_COSMOS,
    oracle_id = "afa9cf24-cd02-41f5-9141-f6ff6f27d528",
    scryfall_id = "d6b26c95-f90d-43fb-8c99-2a3aa13ac2c6",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Wings of the Cosmos",
        mana_cost = mana!("{W}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::PumpTarget {
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(3),
                keywords: KeywordSet::FLYING,
                duration: Duration::UntilEndOfTurn
            },
            Effect::UntapTarget,
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
