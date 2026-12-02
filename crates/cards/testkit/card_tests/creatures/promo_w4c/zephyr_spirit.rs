//! Zephyr Spirit — {5}{U} — Creature — Spirit (0/6)
//! "When this creature blocks, return it to its owner's hand."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn zephyr_spirit() -> CardIndex {
    card_index("ff640343-6980-4668-a41f-0f01b0bbc0f2")
}

#[test]
fn zephyr_spirit_bounces_itself_when_it_blocks() {
    let mut e = lk::game(54, &[zephyr_spirit()], &[grizzly_bears()], &[], &[]);
    let spirit = lk::obj(&e, lk::P0, zephyr_spirit());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    reach_their_main_phase(&mut e, lk::P1);
    let _ = lk::attack(&mut e, &[bears]);
    lk::block(&mut e, &[(spirit, bears)]);
    lk::through_combat(&mut e);

    assert!(in_hand(&e, lk::P0, zephyr_spirit()).is_some());
    assert!(on_battlefield(&e, lk::P0, zephyr_spirit()).is_none());
    assert!(on_battlefield(&e, lk::P1, grizzly_bears()).is_some());
    assert_eq!(lk::damage_on(&e, bears), 0);
    assert_eq!(lk::life(&e, lk::P0), 20);
}
