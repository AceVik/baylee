//! Serene Remembrance — {G} — Sorcery
//! Oracle: Shuffle Serene Remembrance and up to three target cards from a single graveyard into their owners' libraries.
//! Set: GTC #132 — Gatecrash | Scryfall ID: 0f3da4b8-9dd6-455d-b24a-3d0207ae5ee8 | Oracle ID: f980c8b4-4cd7-42d2-82d5-96e3275b2647
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SERENE_REMEMBRANCE,
    oracle_id = "f980c8b4-4cd7-42d2-82d5-96e3275b2647",
    scryfall_id = "0f3da4b8-9dd6-455d-b24a-3d0207ae5ee8",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Serene Remembrance",
        mana_cost = mana!("{G}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[Effect::ShuffleSourceAndTargetsIntoOwnersLibraries],
        targets = Some(
            TargetReq::up_to(
                TargetSpec::CardInGraveyard(&Filter::Any, PlayerRel::EachPlayer),
                3
            )
            .with_constraint(TargetConstraint::SameController)
        )
    ),],
);
