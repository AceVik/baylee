//! Sorrow's Path as rules revision 8 holds it: The blockers could be controlled
//! by different opponents when chosen. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static OPPONENT_BLOCKING_CREATURE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Blocking,
    Filter::ControlledByOpponent,
]);

card!(
    index = index::SORROW_S_PATH,
    oracle_id = "5419eae0-3c12-4748-9cf8-d927752e527e",
    scryfall_id = "9347f02e-270b-44da-988c-d99a0fc5dfcb",
    coverage = Coverage::Implemented,
    faces = &[face!(name = "Sorrow's Path", types = TypeSet::LAND,)],
    abilities = &[
        activated!(
            Cost::TAP,
            &[Effect::SwapBlockers],
            targets = Some(TargetReq::exactly(
                TargetSpec::Object(&OPPONENT_BLOCKING_CREATURE),
                2
            ))
        ),
        triggered!(
            Trigger::BecomesTapped(&Filter::This),
            &[
                Effect::DealDamage {
                    amount: Amount::Fixed(2),
                    target: TargetSpec::Player(PlayerRel::You),
                },
                Effect::DealDamageEach {
                    amount: Amount::Fixed(2),
                    filter: &Filter::YOUR_CREATURE,
                },
            ]
        ),
    ],
);
