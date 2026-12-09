//! `cards/sets/2008/src/ala/outrider_of_jhess.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn outrider_of_jhess() -> CardIndex {
    card_index("ccfe72b2-8a9a-4ad6-ab1d-676bb376b0ac")
}

#[test]
fn outrider_of_jhess_exalted_buffs_lone_attacker_but_not_group_attack() {
    let mut e = lk::game(
        SEED,
        &[outrider_of_jhess(), llanowar_elves()],
        &[],
        &[],
        &[],
    );
    let outrider = lk::obj(&e, lk::P0, outrider_of_jhess());
    let elf = lk::obj(&e, lk::P0, llanowar_elves());

    let _ = lk::attack(&mut e, &[elf]);
    assert_eq!(
        pt(&e, elf),
        (2, 2),
        "exalted gives +1/+1 when attacking alone"
    );
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 18);

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    assert_eq!(pt(&e, elf), (1, 1));

    let _ = lk::attack(&mut e, &[outrider, elf]);
    assert_eq!(pt(&e, outrider), (2, 2));
    assert_eq!(pt(&e, elf), (1, 1));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 15);
}
