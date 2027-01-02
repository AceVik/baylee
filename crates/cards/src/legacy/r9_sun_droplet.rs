//! Sun Droplet as rules revision 9 holds it: it triggers only with a counter on
//! it, which the card does not ask for. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SUN_DROPLET,
    oracle_id = "1820af5c-9cc2-4b77-b4ca-86084442f087",
    scryfall_id = "466e2a5d-f230-4e32-a92c-15df9d220966",
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Sun Droplet",
        mana_cost = mana!("{2}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        triggered!(
            Trigger::PlayerDealtDamage(PlayerRel::You),
            &[Effect::AddCounter {
                kind: CounterKind::Charge,
                amount: Amount::EventAmount
            }]
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::EachPlayer
            },
            &[Effect::MayDo {
                effects: &[
                    Effect::RemoveCounterSelf {
                        kind: CounterKind::Charge,
                        n: 1
                    },
                    Effect::gain_life(1)
                ]
            }],
            condition = Some(Condition::CountersOnSelf(CounterKind::Charge, 1))
        ),
    ],
);
