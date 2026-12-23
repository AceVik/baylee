//! Fraying Line — {4} — Artifact
//! Oracle: When this artifact enters, put a rope counter on target creature you control.
//! Oracle: At the beginning of each player's upkeep, that player may pay {2}. If they do, they put a rope counter on a creature they control. Otherwise, exile this artifact and each creature without a rope counter on it, then remove all rope counters from all creatures.
//! Set: CLB #314 — Commander Legends: Battle for Baldur's Gate | Scryfall ID: 75bf7702-c97d-4b88-b815-769c4906e014 | Oracle ID: b69d2bd6-3e99-4c51-89af-0acedd48739e
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static UNROPED: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::HasCounter(counters::ROPE)),
]);

static LOST: Filter = Filter::Or(&[Filter::This, UNROPED]);

card!(
    index = index::FRAYING_LINE,
    oracle_id = "b69d2bd6-3e99-4c51-89af-0acedd48739e",
    scryfall_id = "75bf7702-c97d-4b88-b815-769c4906e014",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Fraying Line",
        mana_cost = mana!("{4}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::AddCounter {
                kind: counters::ROPE,
                amount: Amount::Fixed(1)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE)))
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::EachPlayer
            },
            &[Effect::PlayerMayPayThenElse {
                player: PlayerRel::EventPlayer,
                mana: Amount::Fixed(2),
                paid: &[Effect::PutCountersOnChosenControlled {
                    who: PlayerRel::EventPlayer,
                    filter: &Filter::CREATURE,
                    kind: counters::ROPE,
                    count: Amount::Fixed(1)
                }],
                unpaid: &[
                    Effect::ExileAll {
                        filter: &LOST,
                        linked: false
                    },
                    Effect::RemoveAllCountersFilter {
                        filter: &Filter::CREATURE,
                        kind: counters::ROPE
                    }
                ]
            }]
        ),
    ],
);
