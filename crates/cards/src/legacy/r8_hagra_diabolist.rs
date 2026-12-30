//! Hagra Diabolist as rules revision 8 holds it: The optional effect was
//! declined by choosing no target. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use crate::filters::{YOUR_ALLIES, YOUR_ALLY};
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes::creature;

card!(
    index = index::HAGRA_DIABOLIST,
    oracle_id = "5e2c1e0e-0a10-416a-9b50-96ee0cbbc24e",
    scryfall_id = "c303e7e2-cb22-4dea-889f-d03e2494ed0f",
    faces = &[face!(
        name = "Hagra Diabolist",
        mana_cost = mana!("{4}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[creature::OGRE, creature::SHAMAN, creature::ALLY],
        power = Some(3),
        toughness = Some(2),
    )],
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    abilities = &[triggered!(
        Trigger::EntersBattlefield(&YOUR_ALLIES),
        &[Effect::LoseLife {
            amount: Amount::CountOf {
                filter: &YOUR_ALLY,
                zone: ZoneSel::Battlefield,
            },
            target: PlayerRel::Chosen,
        }],
        targets = Some(TargetReq::up_to_one(TargetSpec::AnyPlayer))
    )],
);
