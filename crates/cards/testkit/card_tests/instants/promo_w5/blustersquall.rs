//! `sets/2012/src/rtr/blustersquall.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn blustersquall() -> CardIndex {
    card_index("2dfad8c3-1973-4fc8-971d-f66cacd88070")
}

/// Blustersquall (`2dfad8c3-1973-4fc8-971d-f66cacd88070`) — {U} Instant (Overload {3}{U}):
/// "Tap target creature you don't control." / Overload taps each creature you don't control.
#[test]
fn blustersquall_taps_one_targeted_or_all_opposing_creatures_when_overloaded() {
    let mut e = lk::game(
        SEED,
        &[index::SAVANNAH_LIONS],
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[blustersquall(), blustersquall()],
        &[],
    );
    let lions = lk::obj(&e, P0, index::SAVANNAH_LIONS);
    let bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, P1, index::HILL_GIANT);

    // Normal mode ({U}): tap one creature you don't control.
    lk::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    lk::cast_modal(&mut e, P0, blustersquall(), 0, 0, &[bears], &[]);
    assert!(lk::tapped(&e, bears));
    assert!(!lk::tapped(&e, giant));
    assert!(!lk::tapped(&e, lions));

    // Untap opponent's Bears on their turn, then come back to P0's turn and Overload ({3}{U}).
    reach_their_main_phase(&mut e, P1);
    reach_their_main_phase(&mut e, P0);
    assert!(!lk::tapped(&e, bears));

    lk::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    lk::cast_modal(&mut e, P0, blustersquall(), 1, 0, &[], &[]);
    assert!(lk::tapped(&e, bears));
    assert!(lk::tapped(&e, giant));
    assert!(
        !lk::tapped(&e, lions),
        "overload spares creatures you control"
    );
}
