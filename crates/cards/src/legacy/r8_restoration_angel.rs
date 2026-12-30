//! Restoration Angel as rules revision 8 holds it: The optional effect was
//! declined by choosing no target. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes::creature;

static NON_ANGEL_CREATURE_YOU_CONTROL: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::HasSubtype(creature::ANGEL)),
    Filter::ControlledByYou,
]);

card!(
    index = index::RESTORATION_ANGEL,
    oracle_id = "dfbd3afc-9905-4cff-a4f4-df08a4d0a7fa",
    scryfall_id = "f17f85d3-58e5-4128-90c5-98b524256af8",
    faces = &[face!(
        name = "Restoration Angel",
        mana_cost = mana!("{3}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[creature::ANGEL],
        power = Some(3),
        toughness = Some(4),
    )],
    color_identity = ColorSet::from_slice(&[Color::White]),
    keywords = KeywordSet::FLASH.union(KeywordSet::FLYING),
    coverage = Coverage::Implemented,
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::blink_to_you(TargetSpec::Object(
            &NON_ANGEL_CREATURE_YOU_CONTROL
        ))],
        targets = Some(TargetReq {
            spec: TargetSpec::Object(&NON_ANGEL_CREATURE_YOU_CONTROL),
            min: 0,
            max: 1,
            count_is_x: false,
            count_is_times_kicked: false,
            distinct_mana_values: false,
            chooser: baylee_cards_dsl::TargetChooser::Controller,
        })
    )],
);
