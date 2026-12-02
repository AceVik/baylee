//! Nezumi Cutthroat — {1}{B} — Creature — Rat Warrior (2/1)
//! "Fear; This creature can't block."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn nezumi_cutthroat() -> CardIndex {
    card_index("a323a3af-8a74-433c-8994-707a09ef3a0c")
}

fn iron_myr() -> CardIndex {
    card_index("6c5cbab6-ee27-46f5-97a7-df85698d1e9f")
}

#[test]
fn nezumi_cutthroat_has_fear_and_cannot_block() {
    let mut e = lk::game(
        22,
        &[nezumi_cutthroat()],
        &[grizzly_bears(), scathe_zombies(), iron_myr()],
        &[],
        &[],
    );
    let cutthroat = lk::obj(&e, lk::P0, nezumi_cutthroat());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());
    let zombies = lk::obj(&e, lk::P1, scathe_zombies());
    let myr = lk::obj(&e, lk::P1, iron_myr());

    let blocks = lk::attack(&mut e, &[cutthroat]);
    assert!(!lk::may_block(&blocks, bears, cutthroat));
    assert!(lk::may_block(&blocks, zombies, cutthroat));
    assert!(lk::may_block(&blocks, myr, cutthroat));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 18);

    reach_their_main_phase(&mut e, lk::P1);
    let p1_blocks = lk::attack(&mut e, &[bears]);
    assert!(!lk::may_block(&p1_blocks, cutthroat, bears));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P0), 18);
}
