//! Warping Wurm as rules revision 0 plays it: the Partial definition without
//! its phase-in counter (completed in revision 1). A verbatim copy of the
//! definition from before the fix, so a record from before it replays with
//! the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::WARPING_WURM,
    oracle_id = "c54c1517-cf7c-4afb-92f8-70c9d1591b45",
    scryfall_id = "a2c41d0f-f1db-4797-b245-7de12ffa3a0d",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Blue]),
    keywords = KeywordSet::PHASING,
    coverage = Coverage::Partial(
        "phasing and upkeep trigger phasing out unless you pay {2}{G}{U}; no phase-in trigger ('Whenever this creature phases in, put a +1/+1 counter on it') exists yet",
    ),
    faces = &[face!(
        name = "Warping Wurm",
        mana_cost = mana!("{2}{G}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::WURM],
        power = Some(1),
        toughness = Some(1),
        keywords = KeywordSet::PHASING,
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::Upkeep,
            whose: PlayerRel::You,
        },
        &[Effect::PlayerMayPayManaOr {
            player: PlayerRel::You,
            cost: mana!("{2}{G}{U}"),
            effect: &Effect::PhaseOut { target: None },
        }],
    )],
);
