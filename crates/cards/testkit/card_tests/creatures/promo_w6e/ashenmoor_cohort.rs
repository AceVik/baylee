//! `crates/cards/sets/2008/src/shm/ashenmoor_cohort.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn ashenmoor_cohort() -> CardIndex {
    card_index("c627f1a8-9a57-4eb9-a8a5-2c285446fe97")
}

#[test]
fn ashenmoor_cohort_gets_plus_one_with_another_black_creature() {
    let (mut e, p0, _p1) = cr_start(
        Duel::new(SEED, swamp())
            .battlefield(0, &[ashenmoor_cohort()])
            .hand(0, &[festering_goblin()]),
    );
    let cohort = on_battlefield(&e, p0, ashenmoor_cohort()).expect("Cohort");
    assert_eq!(pt(&e, cohort), (4, 3));

    float_all_mana(&mut e, p0, 1);
    cast_with_floating(&mut e, p0, festering_goblin());
    pass_until(&mut e, stack_is_empty);
    assert_eq!(pt(&e, cohort), (5, 4));
}
