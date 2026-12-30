//! Hagra Diabolist — {4}{B} — Creature — Ogre Shaman Ally
//! Oracle: Whenever this creature or another Ally you control enters, you may have target player lose life equal to the number of Allies you control.
//! Set: ZEN #95 — Zendikar | Scryfall ID: c303e7e2-cb22-4dea-889f-d03e2494ed0f | Oracle ID: 5e2c1e0e-0a10-416a-9b50-96ee0cbbc24e
// IMPLEMENTED — the trigger requires a target. Its controller decides
// whether to act on resolution (CR 603.3d, 603.5).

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
        &[Effect::MayDo {
            effects: &[Effect::LoseLife {
                amount: Amount::CountOf {
                    filter: &YOUR_ALLY,
                    zone: ZoneSel::Battlefield,
                },
                target: PlayerRel::Chosen,
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    )],
);
