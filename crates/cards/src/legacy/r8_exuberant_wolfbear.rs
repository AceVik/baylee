//! Exuberant Wolfbear before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::HUMAN),
    Filter::ControlledByYou,
]);

card!(
    index = index::EXUBERANT_WOLFBEAR,
    oracle_id = "40f5f8b9-5c2c-41d4-8b83-55a2e51ced64",
    scryfall_id = "8c8ff0da-fbe3-4c95-bc39-c975c55b6aea",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Exuberant Wolfbear",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::WOLF, subtypes::creature::BEAR],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[Effect::MayDo {
            effects: &[Effect::SetPTFilter {
                filter: &Filter::This,
                power: Amount::SourcePower,
                toughness: Amount::SourceToughness,
                duration: Duration::UntilEndOfTurn
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
    ),],
);
