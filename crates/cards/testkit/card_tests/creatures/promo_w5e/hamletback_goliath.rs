//! `crates/cards/sets/2007/src/lrw/hamletback_goliath.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn hamletback_goliath() -> CardIndex {
    card_index("ae45b04e-c52d-45e1-a752-0b76f64d7c8d")
}

#[test]
fn hamletback_goliath_gains_counters_equal_to_entering_power() {
    let (mut e, p0, _p1) = cr_start(
        Duel::new(SEED, mountain())
            .battlefield(0, &[hamletback_goliath()])
            .hand(0, &[earth_elemental()]),
    );
    let goliath = on_battlefield(&e, p0, hamletback_goliath()).expect("Goliath");
    float_all_mana(&mut e, p0, 5);
    cast_with_floating(&mut e, p0, earth_elemental());
    pass_until(&mut e, stack_is_empty);

    assert_eq!(counters_on(&e, goliath, CounterKind::P1P1), 4);
    assert_eq!(pt(&e, goliath), (10, 10));
}
