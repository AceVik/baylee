//! Descendant of Kiyomaro — {1}{W}{W} — Creature — Human Soldier (2/3)
//! "As long as you have more cards in hand than each opponent, this creature gets +1/+2
//!  and has 'Whenever this creature deals combat damage, you gain 3 life.'"

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn descendant_of_kiyomaro() -> CardIndex {
    card_index("bbf07bec-9c02-455b-885d-7cb5fc77b5de")
}

fn ornithopter() -> CardIndex {
    card_index("a3a98bc9-caa0-49b7-951c-fe4e4f54e4ba")
}

#[test]
fn descendant_of_kiyomaro_gets_buff_and_lifegain_only_while_holding_more_cards() {
    let mut e = lk::game(
        14,
        &[descendant_of_kiyomaro()],
        &[],
        &[ornithopter(), plains()],
        &[island()],
    );
    let descendant = lk::obj(&e, lk::P0, descendant_of_kiyomaro());
    assert_eq!(pt(&e, descendant), (3, 5));

    let _ = lk::attack(&mut e, &[descendant]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 17);
    assert_eq!(lk::life(&e, lk::P0), 23);

    cast_with_floating(&mut e, lk::P0, ornithopter());
    lk::settle(&mut e);
    assert_eq!(pt(&e, descendant), (2, 3));

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let p0_h = e.state().zones.list(ZoneLocation::Hand(lk::P0)).len();
    let p1_h = e.state().zones.list(ZoneLocation::Hand(lk::P1)).len();
    assert!(p0_h <= p1_h);
    let _ = lk::attack(&mut e, &[descendant]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P0), 23);
}
