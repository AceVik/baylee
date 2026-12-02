//! `crates/cards/sets/2007/src/lrw/adder_staff_boggart.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn adder_staff_boggart() -> CardIndex {
    card_index("c95e75fb-2bf2-431c-b7ca-d84236bffe5c")
}

#[test]
fn adder_staff_boggart_clashes_and_gains_counter_on_win() {
    let (mut e, p0, _p1) =
        cr_start(Duel::new(SEED, forest()).hand(0, &[adder_staff_boggart(), serra_angel()]));
    let _ = hand_to_library_top(&mut e, p0, serra_angel());
    float_all_mana(&mut e, p0, 2);
    cast_with_floating(&mut e, p0, adder_staff_boggart());
    settle_clash(&mut e);

    let boggart = on_battlefield(&e, p0, adder_staff_boggart()).expect("Boggart");
    assert_eq!(counters_on(&e, boggart, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, boggart), (3, 2));
}
