//! Sunfrill Imitator before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::DINOSAUR),
    Filter::Another,
    Filter::ControlledByYou,
]);

card!(
    index = index::SUNFRILL_IMITATOR,
    oracle_id = "2f618a4a-8b76-4c87-baa7-fb6a17f6f51c",
    scryfall_id = "f1ac22a3-6edb-4f3e-b473-8166529eb769",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Sunfrill Imitator",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DINOSAUR],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[Effect::MayDo {
            effects: &[Effect::BecomeCopy {
                subject: TargetSlot::This,
                subject_filter: None,
                original: TargetSpec::Object(&TARGET1),
                original_is_second_target: false,
                until_eot: false,
                mods: &[
                    CopyMod::SetName("Sunfrill Imitator"),
                    CopyMod::KeepResolvingAbility
                ]
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
    ),],
);
