//! `cards/sets/2006/src/tsp/ivory_giant.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn ivory_giant() -> CardIndex {
    card_index("38132f50-9e2d-433b-9f2f-9bd0a7925b68")
}

#[test]
fn ivory_giant_suspends_five_and_taps_all_nonwhite_creatures_on_etb() {
    let mut e = lk::game(
        SEED,
        &[grizzly_bears()],
        &[llanowar_elves(), serra_angel()],
        &[ivory_giant()],
        &[],
    );
    let card = in_hand(&e, lk::P0, ivory_giant()).unwrap();
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    e.apply(lk::P0, PlayerAction::Suspend { card }).unwrap();
    assert_eq!(counters_on(&e, card, CounterKind::Time), 5);

    for _ in 0..4 {
        reach_their_main_phase(&mut e, lk::P1);
        reach_their_main_phase(&mut e, lk::P0);
    }
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);

    let giant = lk::obj(&e, lk::P0, ivory_giant());
    let p0_bear = lk::obj(&e, lk::P0, grizzly_bears());
    let p1_elf = lk::obj(&e, lk::P1, llanowar_elves());
    let p1_angel = lk::obj(&e, lk::P1, serra_angel());

    assert_eq!(pt(&e, giant), (3, 4));
    assert!(lk::tapped(&e, p0_bear));
    assert!(lk::tapped(&e, p1_elf));
    assert!(!lk::tapped(&e, p1_angel), "white creature untouched");
    assert!(!lk::tapped(&e, giant));
}
