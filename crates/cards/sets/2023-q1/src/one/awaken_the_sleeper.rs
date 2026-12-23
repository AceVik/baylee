//! Awaken the Sleeper — {3}{R} — Sorcery
//! Oracle: Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn. If it's equipped, you may destroy all Equipment attached to that creature.
//! Set: ONE #119 — Phyrexia: All Will Be One | Scryfall ID: 3b92f866-2522-4f2a-a5ca-7d01ad79b927 | Oracle ID: d4df1710-7402-45a7-966f-b51ddc087fbe
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static EQUIPMENT: Filter = Filter::HasSubtype(subtypes::artifact::EQUIPMENT);

card!(
    index = index::AWAKEN_THE_SLEEPER,
    oracle_id = "d4df1710-7402-45a7-966f-b51ddc087fbe",
    scryfall_id = "3b92f866-2522-4f2a-a5ca-7d01ad79b927",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Awaken the Sleeper",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::GainControlEx {
                target: TargetSpec::Object(&Filter::CREATURE),
                to: PlayerRel::You,
                duration: Duration::UntilEndOfTurn,
                untap: true,
                haste_until_eot: true
            },
            Effect::IfTargetMatches {
                filter: &Filter::Equipped,
                then: &[Effect::MayDo {
                    effects: &[Effect::DestroyAllAttachedToTarget {
                        filter: &EQUIPMENT,
                        destroy_target: false
                    }]
                }]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
