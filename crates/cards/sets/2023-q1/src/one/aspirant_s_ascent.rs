//! Aspirant's Ascent — {U} — Instant
//! Oracle: Until end of turn, target creature gets +1/+3 and gains flying and toxic 1. (Players dealt combat damage by that creature also get a poison counter.)
//! Set: ONE #40 — Phyrexia: All Will Be One | Scryfall ID: 57551332-e2a4-4e6a-9bd8-e3a9baafcd17 | Oracle ID: ed9c488a-9d44-4d2d-bcf8-81352193b8c2
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::ASPIRANT_S_ASCENT,
    oracle_id = "ed9c488a-9d44-4d2d-bcf8-81352193b8c2",
    scryfall_id = "57551332-e2a4-4e6a-9bd8-e3a9baafcd17",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Aspirant's Ascent",
        mana_cost = mana!("{U}"),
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
            Effect::ModifyTargets {
                modifier: Modifier::GrantToxic(1),
                duration: Duration::UntilEndOfTurn
            },
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
