//! `cards/sets/2006/src/tsp/mangara_of_corondor.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn mangara_of_corondor() -> CardIndex {
    card_index("7a5789b3-68a2-4079-8ec5-3b5e1d2c739b")
}

#[test]
fn mangara_of_corondor_exiles_itself_and_target_permanent() {
    let mut e = lk::game(
        SEED,
        &[mangara_of_corondor()],
        &[sol_ring()],
        &[],
        &[],
    );
    let mangara = lk::obj(&e, lk::P0, mangara_of_corondor());
    let ring = lk::obj(&e, lk::P1, sol_ring());

    lk::use_ability(&mut e, lk::P0, mangara_of_corondor(), 0, &[ring], &[]);
    assert_eq!(lk::zone_of(&e, mangara), Zone::Exile);
    assert_eq!(lk::zone_of(&e, ring), Zone::Exile);
}
