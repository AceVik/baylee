//! Shifting Borders — {3}{U} — Instant — Arcane
//! Oracle: Exchange control of two target lands.
//! Oracle: Splice onto Arcane {3}{U} (As you cast an Arcane spell, you may reveal this card from your hand and pay its splice cost. If you do, add this card's effects to that spell.)
//! Set: SOK #56 — Saviors of Kamigawa | Scryfall ID: 0cbe44b0-e770-41f2-b91c-c574976e6b53 | Oracle ID: b377f717-d0c2-4db5-aba2-fa4bfa35de0f
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ARCANE: Filter = Filter::HasSubtype(subtypes::spell::ARCANE);

card!(
    index = index::SHIFTING_BORDERS,
    oracle_id = "b377f717-d0c2-4db5-aba2-fa4bfa35de0f",
    scryfall_id = "0cbe44b0-e770-41f2-b91c-c574976e6b53",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::SPLICE,
    faces = &[face!(
        name = "Shifting Borders",
        mana_cost = mana!("{3}{U}"),
        types = TypeSet::INSTANT,
        subtypes = &[subtypes::spell::ARCANE],
    ),],
    abilities = &[
        spell!(
            &[Effect::ExchangeControl],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::LAND))),
            second_targets = Some(
                TargetReq::one(TargetSpec::Object(&Filter::LAND))
                    .with_constraint(TargetConstraint::DistinctFromPriorTargetGroups)
            )
        ),
        AbilityDef::splice_mana(&ARCANE, mana!("{3}{U}")),
    ],
);
