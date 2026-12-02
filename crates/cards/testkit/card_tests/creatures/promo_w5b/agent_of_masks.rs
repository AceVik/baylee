//! `crates/cards/sets/2006/src/gpt/agent_of_masks.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn agent_of_masks() -> CardIndex {
    card_index("632ccf7e-eaf4-42a6-9069-6ad915d03a5b")
}

/// Agent of Masks ({3}{W}{B} 2/3 Human Advisor):
/// "At the beginning of your upkeep, each opponent loses 1 life. You gain life
/// equal to the life lost this way."
#[test]
fn agent_of_masks_drains_each_opponent_on_your_upkeep_only() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let p2 = PlayerId::new(2);
    let mut e = Duel::table(SEED, swamp(), 3)
        .battlefield(0, &[agent_of_masks()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, p0);

    // P0's turn 1 upkeep drained both opponents for 1 and gained P0 2 life.
    assert_eq!(lk::life(&e, p1), 19);
    assert_eq!(lk::life(&e, p2), 19);
    assert_eq!(lk::life(&e, p0), 22);

    // Opponent's upkeep does not trigger Agent of Masks.
    reach_their_main_phase(&mut e, p1);
    assert_eq!(lk::life(&e, p1), 19);
    assert_eq!(lk::life(&e, p2), 19);
    assert_eq!(lk::life(&e, p0), 22);
}
