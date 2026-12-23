//! Fiery Annihilation — {2}{R} — Instant
//! Oracle: Fiery Annihilation deals 5 damage to target creature. Exile up to one target Equipment attached to that creature. If that creature would die this turn, exile it instead.
//! Set: FDN #86 — Foundations | Scryfall ID: 54fe00aa-d284-48f9-b5a2-1bd4c5fa8e58 | Oracle ID: d44f3724-17b7-48f0-885d-75292669f971
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static EQUIPMENT_ON_IT: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
    Filter::AttachedTo(&Filter::Reference),
]);

card!(
    index = index::FIERY_ANNIHILATION,
    oracle_id = "d44f3724-17b7-48f0-885d-75292669f971",
    scryfall_id = "54fe00aa-d284-48f9-b5a2-1bd4c5fa8e58",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Fiery Annihilation",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::DealDamage {
                amount: Amount::Fixed(5),
                target: TargetSpec::Object(&Filter::CREATURE)
            },
            Effect::WithSecondTarget(&[Effect::exile(TargetSpec::Object(&EQUIPMENT_ON_IT))]),
            Effect::ExileIfDiesThisTurn {
                target: TargetSpec::Object(&Filter::CREATURE)
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
        second_targets = Some(TargetReq::up_to_one(TargetSpec::Object(&EQUIPMENT_ON_IT)))
    ),],
);
