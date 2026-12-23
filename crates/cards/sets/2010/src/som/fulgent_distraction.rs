//! Fulgent Distraction — {2}{W} — Instant
//! Oracle: Choose two target creatures. Tap those creatures, then unattach all Equipment from them.
//! Set: SOM #7 — Scars of Mirrodin | Scryfall ID: c33a8cf1-e413-4633-b348-2ef594a945a5 | Oracle ID: 7996904a-1d7c-4d95-8fd8-431272c7c7e0
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::FULGENT_DISTRACTION,
    oracle_id = "7996904a-1d7c-4d95-8fd8-431272c7c7e0",
    scryfall_id = "c33a8cf1-e413-4633-b348-2ef594a945a5",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Fulgent Distraction",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::TapTarget,
            Effect::WithSecondTarget(&[Effect::TapTarget]),
            Effect::UnattachAllEquipmentFromTarget,
            Effect::WithSecondTarget(&[Effect::UnattachAllEquipmentFromTarget])
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
        second_targets = Some(
            TargetReq::one(TargetSpec::Object(&Filter::CREATURE))
                .with_constraint(TargetConstraint::DistinctFromPriorTargetGroups)
        )
    ),],
);
