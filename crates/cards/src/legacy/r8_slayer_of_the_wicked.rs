//! Slayer of the Wicked before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::Or(&[
    Filter::And(&[
        Filter::CREATURE,
        Filter::HasSubtype(subtypes::creature::VAMPIRE),
    ]),
    Filter::And(&[
        Filter::CREATURE,
        Filter::HasSubtype(subtypes::creature::WEREWOLF),
    ]),
    Filter::And(&[
        Filter::CREATURE,
        Filter::HasSubtype(subtypes::creature::ZOMBIE),
    ]),
]);

card!(
    index = index::SLAYER_OF_THE_WICKED,
    oracle_id = "d93299d4-3aaf-48fb-8227-26203963c8b9",
    scryfall_id = "ca4537d3-c481-49ac-826c-b51c2e9b1fcf",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Slayer of the Wicked",
        mana_cost = mana!("{3}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SOLDIER],
        power = Some(3),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::MayDo {
            effects: &[Effect::destroy(TargetSpec::Object(&TARGET1))]
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
    ),],
);
