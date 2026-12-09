//! `sets/2012/src/rtr/dynacharge.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn dynacharge() -> CardIndex {
    card_index("61869f52-51a8-4126-af06-5f5c3d80c28c")
}

/// Dynacharge (`61869f52-51a8-4126-af06-5f5c3d80c28c`) — {R} Instant (Overload {2}{R}):
/// "Target creature you control gets +2/+0 until end of turn." / Overload buffs every creature
/// you control.
#[test]
fn dynacharge_pumps_one_or_all_controlled_creatures_when_overloaded() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[index::HILL_GIANT],
        &[dynacharge(), dynacharge()],
        &[],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&e, P0, index::SAVANNAH_LIONS);
    let giant = lk::obj(&e, P1, index::HILL_GIANT);

    // Normal mode ({R}): +2/+0 on Bears only.
    lk::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    lk::cast_modal(&mut e, P0, dynacharge(), 0, 0, &[bears], &[]);
    assert_eq!(
        e.state().object(bears).unwrap().characteristics().power,
        Some(4)
    );
    assert_eq!(
        e.state().object(lions).unwrap().characteristics().power,
        Some(2)
    );
    assert_eq!(
        e.state().object(giant).unwrap().characteristics().power,
        Some(3)
    );

    // Next P0 turn, pump has worn off; cast Overloaded ({2}{R}) to buff all creatures P0 controls.
    reach_their_main_phase(&mut e, P1);
    reach_their_main_phase(&mut e, P0);
    assert_eq!(
        e.state().object(bears).unwrap().characteristics().power,
        Some(2)
    );

    lk::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    lk::cast_modal(&mut e, P0, dynacharge(), 1, 0, &[], &[]);
    assert_eq!(
        e.state().object(bears).unwrap().characteristics().power,
        Some(4)
    );
    assert_eq!(
        e.state().object(lions).unwrap().characteristics().power,
        Some(4)
    );
    assert_eq!(
        e.state().object(giant).unwrap().characteristics().power,
        Some(3)
    );
}
