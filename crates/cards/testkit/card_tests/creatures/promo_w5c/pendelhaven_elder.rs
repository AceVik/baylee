//! `cards/sets/2006/src/tsp/pendelhaven_elder.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn pendelhaven_elder() -> CardIndex {
    card_index("867379cb-a084-4c84-97ee-557fb60814cd")
}

#[test]
fn pendelhaven_elder_pumps_only_your_one_one_creatures_until_eot() {
    let mut e = lk::game(
        SEED,
        &[pendelhaven_elder(), llanowar_elves(), grizzly_bears()],
        &[llanowar_elves()],
        &[],
        &[],
    );
    let elder = lk::obj(&e, lk::P0, pendelhaven_elder());
    let elf = lk::obj(&e, lk::P0, llanowar_elves());
    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    let their_elf = lk::obj(&e, lk::P1, llanowar_elves());

    activate(&mut e, lk::P0, pendelhaven_elder(), 0);
    lk::settle(&mut e);

    assert_eq!(pt(&e, elder), (2, 3));
    assert_eq!(pt(&e, elf), (2, 3));
    assert_eq!(pt(&e, bear), (2, 2), "2/2 is not 1/1");
    assert_eq!(pt(&e, their_elf), (1, 1), "opponent's 1/1 untouched");

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, elder), (1, 1));
    assert_eq!(pt(&e, elf), (1, 1));
}
