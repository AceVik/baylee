//! `cards/sets/2008/src/eve/crag_puca.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn crag_puca() -> CardIndex {
    card_index("b51d2c70-204b-4321-a589-f00a3e49fab4")
}

#[test]
fn crag_puca_switches_power_and_toughness_until_eot() {
    let mut e = lk::game(SEED, &[crag_puca()], &[], &[], &[]);
    let puca = lk::obj(&e, lk::P0, crag_puca());
    assert_eq!(pt(&e, puca), (2, 4));

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    activate(&mut e, lk::P0, crag_puca(), 0);
    lk::settle(&mut e);
    assert_eq!(pt(&e, puca), (4, 2));

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, puca), (2, 4));
}
