//! Pirate's Cutlass before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::PIRATE),
    Filter::ControlledByYou,
]);

card!(
    index = index::PIRATE_S_CUTLASS,
    oracle_id = "ac77591c-39d7-4fd1-a6e9-805f57c6614a",
    scryfall_id = "d9d20aef-d35b-4353-a241-e6cfa9730975",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Pirate's Cutlass",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        equip!(cost!("{2}")),
        triggered!(
            Trigger::ETB,
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&TARGET1)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::ModifyPT(2, 1)
        ),
    ],
);
