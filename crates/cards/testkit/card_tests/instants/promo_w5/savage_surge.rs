//! `sets/2012/src/rtr/savage_surge.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn savage_surge() -> CardIndex {
    card_index("0acbc9a6-0de0-4096-b35c-1a586a1312ea")
}

/// Savage Surge (`0acbc9a6-0de0-4096-b35c-1a586a1312ea`) — {1}{G} Instant:
/// "Target creature gets +2/+2 until end of turn. Untap that creature."
#[test]
fn savage_surge_pumps_target_until_end_of_turn_and_untaps_it() {
    let mut e = lk::game(
        SEED,
        &[index::LLANOWAR_ELVES],
        &[],
        &[savage_surge()],
        &[],
    );
    let elves = lk::obj(&e, P0, index::LLANOWAR_ELVES);

    lk::use_ability(&mut e, P0, elves, 0, &[], &[]);
    assert!(lk::tapped(&e, elves));

    lk::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    lk::cast_at(&mut e, P0, savage_surge(), &[elves], &[]);

    assert!(!lk::tapped(&e, elves), "target creature untapped");
    let c = e.state().object(elves).unwrap().characteristics();
    assert_eq!((c.power, c.toughness), (Some(3), Some(3)));

    reach_their_main_phase(&mut e, P1);
    let c = e.state().object(elves).unwrap().characteristics();
    assert_eq!((c.power, c.toughness), (Some(1), Some(1)), "pump wears off at cleanup");
}
