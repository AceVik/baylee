//! Tuktuk Scrapper as rules revision 8 holds it: The optional effect was
//! declined by choosing no target. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use crate::filters::{YOUR_ALLIES, YOUR_ALLY};
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes::creature;

card!(
    index = index::TUKTUK_SCRAPPER,
    oracle_id = "85cf2403-b419-4364-8ac9-67dd1ceddf9e",
    scryfall_id = "d3a84a2a-6384-497a-8ee2-de0fa74fcc80",
    faces = &[face!(
        name = "Tuktuk Scrapper",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[creature::GOBLIN, creature::ARTIFICER, creature::ALLY],
        power = Some(2),
        toughness = Some(2),
    )],
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    abilities = &[triggered!(
        Trigger::EntersBattlefield(&YOUR_ALLIES),
        &[
            Effect::destroy(TargetSpec::Object(&Filter::ARTIFACT)),
            Effect::IfCondition {
                condition: Condition::AmountAtLeast(
                    Amount::ThisWay(ThisWay::Died(&Filter::ARTIFACT)),
                    1,
                ),
                then: &[Effect::DealDamageToTargetController {
                    amount: Amount::CountOf {
                        filter: &YOUR_ALLY,
                        zone: ZoneSel::Battlefield,
                    },
                }],
                otherwise: &[],
            },
        ],
        targets = Some(TargetReq::up_to_one(TargetSpec::Object(&Filter::ARTIFACT)))
    )],
);
