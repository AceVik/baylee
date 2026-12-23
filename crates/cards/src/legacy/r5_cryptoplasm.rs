//! Cryptoplasm as rules revision 5 holds it: its "you may" was asked twice, one
//! question inside the other. Fixed in revision 6 (`COMPAT(rules_revision 6)`).
//! A verbatim copy of the definition from before the fix, so a record from
//! before it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::CRYPTOPLASM,
    oracle_id = "e7bef318-2720-45bc-b663-aafd724bc511",
    scryfall_id = "15a31710-c1d6-45e4-9dbe-a75453a74da0",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Cryptoplasm",
        mana_cost = mana!("{1}{U}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SHAPESHIFTER],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::Upkeep,
            whose: PlayerRel::You
        },
        &[Effect::MayDo {
            effects: &[Effect::MayDo {
                effects: &[Effect::BecomeCopy {
                    subject: TargetSlot::This,
                    subject_filter: None,
                    original: TargetSpec::Object(&Filter::ANOTHER_CREATURE),
                    original_is_second_target: false,
                    until_eot: false,
                    mods: &[CopyMod::KeepResolvingAbility]
                }]
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(
            &Filter::ANOTHER_CREATURE
        )))
    ),],
);
