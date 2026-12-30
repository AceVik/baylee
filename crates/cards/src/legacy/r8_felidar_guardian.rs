//! Felidar Guardian as rules revision 8 holds it: The permanent returned under
//! the ability controller's control. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[Filter::Another, Filter::ControlledByYou]);

card!(
    index = index::FELIDAR_GUARDIAN,
    oracle_id = "33869ba6-13e5-4e48-8963-92f7965648fb",
    scryfall_id = "44bdbed8-5d21-4bf5-8a32-9623b1139c85",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Felidar Guardian",
        mana_cost = mana!("{3}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::CAT, subtypes::creature::BEAST],
        power = Some(1),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::MayDo {
            effects: &[Effect::Blink {
                target: TargetSpec::Object(&TARGET1),
                owner_control: false
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
    ),],
);
