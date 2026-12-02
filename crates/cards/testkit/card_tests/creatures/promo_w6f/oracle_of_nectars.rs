//! `cards/creatures/promo_w6f/oracle_of_nectars.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn oracle_of_nectars() -> CardIndex {
    card_index("f7ea8725-db0e-4ce5-ac77-7dfc2a4e9286")
}

/// Oracle of Nectars ({2}{G/W} 2/2 Elf Cleric):
/// "{X}, {T}: You gain X life."
#[test]
fn oracle_of_nectars_taps_and_spends_x_to_gain_x_life() {
    let mut e = lk::game(SEED, &[oracle_of_nectars()], &[], &[], &[]);
    let oracle = lk::obj(&e, lk::P0, oracle_of_nectars());
    assert_eq!(pt(&e, oracle), (2, 2));
    assert!(!lk::tapped(&e, oracle));

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 4)]);
    activate(&mut e, lk::P0, oracle_of_nectars(), 0);
    let Pending::ChooseNumber {
        player, min, max, ..
    } = e.pending().clone()
    else {
        panic!("expected ChooseNumber for X, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P0);
    assert_eq!((min, max), (0, 4));
    e.apply(player, PlayerAction::ChooseNumber(4)).unwrap();
    lk::settle(&mut e);

    assert!(lk::tapped(&e, oracle));
    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert_eq!(lk::life(&e, lk::P0), 24);
    assert_eq!(lk::life(&e, lk::P1), 20);
}
