//! `crates/cards/sets/2008/src/mor/fertilid.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn fertilid() -> CardIndex {
    card_index("21f1c6d7-8289-44b2-b88f-c09e202be200")
}

#[test]
fn fertilid_enters_with_two_counters_and_ramps_target_player() {
    let (mut e, p0, p1) = cr_start(Duel::new(SEED, forest()).hand(0, &[fertilid()]));
    float_all_mana(&mut e, p0, 5);
    cast_with_floating(&mut e, p0, fertilid());
    pass_until(&mut e, stack_is_empty);
    let fert = on_battlefield(&e, p0, fertilid()).expect("Fertilid");
    assert_eq!(counters_on(&e, fert, CounterKind::P1P1), 2);
    assert_eq!(pt(&e, fert), (2, 2));

    activate(&mut e, p0, fertilid(), 0);
    choose_targets(&mut e, p0, vec![], vec![p1]);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!();
    };
    choose_objects(&mut e, p1, vec![options[0]]);
    pass_until(&mut e, stack_is_empty);

    assert_eq!(counters_on(&e, fert, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, fert), (1, 1));
    let land = on_battlefield(&e, p1, forest()).expect("opp Forest");
    assert!(is_tapped(&e, land));
}
