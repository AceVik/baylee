//! `demonic_junker.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// One creature of each player at most, and the counters only for a creature
/// of its controller's.
#[test]
fn a_creature_of_ones_own_is_paid_with_counters() {
    let junker = card_index("88075828-a76e-412d-b738-182f50e3a133");
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    for own in [true, false] {
        let mine: &[CardIndex] = if own { &[bears] } else { &[] };
        let mut e = lk::game_now(SEED, mine, &[giant, bears], &[junker], &[]);
        let theirs = lk::obj(&e, P1, giant);
        let spared = lk::obj(&e, P1, bears);
        let mut doomed = vec![theirs];
        doomed.extend(own.then(|| lk::obj(&e, P0, bears)));
        lk::float(&mut e, P0, &[(ManaColor::Black, 7)]);
        cast_with_floating(&mut e, P0, junker);
        lk::resolve_with(&mut e, &doomed);
        for dead in doomed {
            assert_eq!(lk::zone_of(&e, dead), Zone::Graveyard);
        }
        assert_eq!(lk::zone_of(&e, spared), Zone::Battlefield);
        let vehicle = lk::obj(&e, P0, junker);
        let counters = counters_on(&e, vehicle, CounterKind::P1P1);
        assert_eq!(counters, if own { 2 } else { 0 });
    }
}
