//! `sets/2012/src/rtr/downsize.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn downsize() -> CardIndex {
    card_index("46537bac-b1eb-4c02-ba43-6c6b16c7729c")
}

/// Downsize (`46537bac-b1eb-4c02-ba43-6c6b16c7729c`) — {U} Instant (Overload {2}{U}):
/// "Target creature you don't control gets -4/-0 until end of turn." / Overload affects all
/// creatures you don't control.
#[test]
fn downsize_shrinks_one_targeted_or_all_opposing_creatures_when_overloaded() {
    let mut e = lk::game(
        SEED,
        &[index::SAVANNAH_LIONS],
        &[index::CRAW_WURM, index::HILL_GIANT],
        &[downsize(), downsize()],
        &[],
    );
    let lions = lk::obj(&e, P0, index::SAVANNAH_LIONS);
    let wurm = lk::obj(&e, P1, index::CRAW_WURM);
    let giant = lk::obj(&e, P1, index::HILL_GIANT);

    // Normal mode ({U}): -4/-0 on target opposing creature only.
    lk::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    lk::cast_modal(&mut e, P0, downsize(), 0, 0, &[wurm], &[]);
    assert_eq!(
        e.state().object(wurm).unwrap().characteristics().power,
        Some(2)
    );
    assert_eq!(
        e.state().object(giant).unwrap().characteristics().power,
        Some(3)
    );
    assert_eq!(
        e.state().object(lions).unwrap().characteristics().power,
        Some(2)
    );

    // Next P0 turn, normal powers restored; cast Overloaded ({2}{U}) to shrink both opponents.
    reach_their_main_phase(&mut e, P1);
    reach_their_main_phase(&mut e, P0);
    assert_eq!(
        e.state().object(wurm).unwrap().characteristics().power,
        Some(6)
    );

    lk::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    lk::cast_modal(&mut e, P0, downsize(), 1, 0, &[], &[]);
    assert_eq!(
        e.state().object(wurm).unwrap().characteristics().power,
        Some(2)
    );
    assert_eq!(
        e.state().object(giant).unwrap().characteristics().power,
        Some(-1)
    );
    assert_eq!(
        e.state().object(lions).unwrap().characteristics().power,
        Some(2)
    );
}
