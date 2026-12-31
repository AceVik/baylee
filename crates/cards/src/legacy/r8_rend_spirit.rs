//! Rend Spirit before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::SPIRIT),
]);

card!(
    index = index::REND_SPIRIT,
    oracle_id = "cca698b3-b86f-45a2-aa3f-bab7d5a56e8a",
    scryfall_id = "100f0235-a7fe-4e23-b154-3d30668a29a7",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Rend Spirit",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[Effect::destroy(TargetSpec::Object(&TARGET1))],
        targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
    ),],
);
