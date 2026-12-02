#[allow(clippy::wildcard_imports)]
use super::*;

#[test]
fn shimmering_citadel_enters_tapped_makes_wu_and_exhaust_draws_two_once() {
    let mut e = prepared(&[index::SHIMMERING_CITADEL], &[], &[]);
    let citadel = play_land(&mut e, P0, index::SHIMMERING_CITADEL);
    assert!(entered_tapped(&e, citadel));
    kit1::walk_to_next_own_main(&mut e, P0);
    assert!(!is_tapped(&e, citadel));
    kit2::float(&mut e, P0, ManaColor::White, 4);
    kit2::float(&mut e, P0, ManaColor::Blue, 1);

    let hand_before = e.state().zones.list(ZoneLocation::Hand(P0)).len();
    let life_before = kit2::life(&e, P0);
    let abilities = kit1::offered(&e, citadel);
    let exhaust = *abilities.last().expect("exhaust ability offered");
    kit1::activate_object(&mut e, P0, citadel, exhaust);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(P0)).len(),
        hand_before + 2,
        "Exhaust draws two cards"
    );
    assert_eq!(kit2::life(&e, P0), life_before + 1);
    assert_eq!(
        e.state()
            .object(citadel)
            .unwrap()
            .counters
            .get(baylee_cards_dsl::counters::DEPLETION),
        1
    );

    // Exhaust can only be activated once.
    kit1::walk_to_next_own_main(&mut e, P0);
    assert!(
        !kit1::offered(&e, citadel).contains(&exhaust),
        "exhaust cannot be activated a second time"
    );
}
