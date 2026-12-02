//! Scavenging Scarab — {3}{B} — Creature — Insect (3/3)
//! "This creature can't block."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn scavenging_scarab() -> CardIndex {
    card_index("3ce2f3ad-23b3-40fe-bb31-25dbe9d1150d")
}

#[test]
fn scavenging_scarab_can_attack_but_cannot_block() {
    let mut e = lk::game(40, &[scavenging_scarab()], &[savannah_lions()], &[], &[]);
    let scarab = lk::obj(&e, lk::P0, scavenging_scarab());
    let lions = lk::obj(&e, lk::P1, savannah_lions());
    assert_eq!(pt(&e, scarab), (3, 3));

    let _ = lk::attack(&mut e, &[scarab]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 17);

    reach_their_main_phase(&mut e, lk::P1);
    let blocks = lk::attack(&mut e, &[lions]);
    assert!(!lk::may_block(&blocks, scarab, lions));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P0), 18);
}
