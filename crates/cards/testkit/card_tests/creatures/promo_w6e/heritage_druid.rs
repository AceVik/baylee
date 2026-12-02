//! `crates/cards/sets/2008/src/mor/heritage_druid.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn heritage_druid() -> CardIndex {
    card_index("0b7f9c71-6f3c-4056-9bed-04b9f2296f3b")
}

#[test]
fn heritage_druid_taps_three_elves_including_summoning_sick_for_ggg() {
    let (mut e, p0, _p1) = cr_start(
        Duel::new(SEED, forest())
            .battlefield(0, &[llanowar_elves(), llanowar_elves()])
            .hand(0, &[heritage_druid()]),
    );
    let elves = all_on_battlefield(&e, p0, llanowar_elves());
    float_all_mana(&mut e, p0, 1);
    cast_with_floating(&mut e, p0, heritage_druid());
    pass_until(&mut e, stack_is_empty);

    let druid = on_battlefield(&e, p0, heritage_druid()).expect("Heritage Druid");
    activate(&mut e, p0, heritage_druid(), 0);
    choose_objects(&mut e, p0, vec![druid, elves[0], elves[1]]);

    assert!(is_tapped(&e, druid));
    assert!(is_tapped(&e, elves[0]));
    assert!(is_tapped(&e, elves[1]));
    assert_eq!(
        e.state().players[0].mana_pool.available(ManaColor::Green),
        3
    );
}
