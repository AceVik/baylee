//! Carom as rules revision 2 holds it: the definition the reader wrote before
//! reader rules this file had not been regenerated through, until the full run
//! of 17.12.2026. Fixed in revision 3 (`COMPAT(rules_revision 3)`). A verbatim
//! copy of the definition from before the fix, so a record from before it
//! replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::CAROM,
    oracle_id = "05775dea-d7f0-4e0b-af4d-ba8d320dc4c0",
    scryfall_id = "a65cd601-af87-4543-8e82-16156a74012d",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Carom",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::PumpTarget {
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            },
            Effect::RedirectNextDamageTo {
                from: TargetSpec::Object(&Filter::CREATURE),
                choose_source: None,
                amount: Amount::Fixed(1),
                to: TargetSpec::Object(&Filter::CREATURE)
            },
            Effect::draw(1)
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
        second_targets = Some(
            TargetReq::one(TargetSpec::Object(&Filter::CREATURE))
                .with_constraint(TargetConstraint::DistinctFromPriorTargetGroups)
        )
    ),],
);
