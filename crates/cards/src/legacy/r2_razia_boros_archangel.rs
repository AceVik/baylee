//! Razia, Boros Archangel as rules revision 2 holds it: the definition the
//! reader wrote before reader rules this file had not been regenerated through,
//! until the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::RAZIA_BOROS_ARCHANGEL,
    oracle_id = "d830a136-6fb9-42e7-81f1-97e1d713ee82",
    scryfall_id = "87e80447-9572-43a7-8487-3249cd9ce596",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING
        .union(KeywordSet::VIGILANCE)
        .union(KeywordSet::HASTE),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Razia, Boros Archangel",
        mana_cost = mana!("{4}{R}{R}{W}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ANGEL],
        power = Some(6),
        toughness = Some(3),
    ),],
    abilities = &[activated!(
        Cost::TAP,
        &[
            Effect::PumpTarget {
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            },
            Effect::RedirectNextDamageTo {
                from: TargetSpec::Object(&Filter::YOUR_CREATURE),
                choose_source: None,
                amount: Amount::Fixed(3),
                to: TargetSpec::Object(&Filter::CREATURE)
            }
        ],
        target = Some(TargetSpec::Object(&Filter::YOUR_CREATURE)),
        second_targets = Some(
            TargetReq::one(TargetSpec::Object(&Filter::CREATURE))
                .with_constraint(TargetConstraint::DistinctFromPriorTargetGroups)
        )
    ),],
);
