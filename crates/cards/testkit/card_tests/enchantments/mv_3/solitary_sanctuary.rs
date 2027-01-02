//! `solitary_sanctuary.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "Whenever you tap an untapped creature an opponent controls": not one of
/// yours, and not one that is tapped already.
#[test]
fn tapping_theirs_makes_yours_grow() {
    let sanctuary = card_index("4c0a8eed-f2e2-4821-8011-6e6ad2081936");
    let (bears, tap) = (index::GRIZZLY_BEARS, index::PRESSURE_POINT);
    let mut e = lk::game_now(SEED, &[bears], &[bears], &[sanctuary, tap, tap], &[]);
    let (mine, theirs) = (lk::obj(&e, P0, bears), lk::obj(&e, P1, bears));
    lk::float(&mut e, P0, &[(ManaColor::White, 7)]);
    cast_with_floating(&mut e, P0, sanctuary);
    lk::go_on(&mut e);
    lk::aim(&mut e, &[theirs], &[]);
    lk::go_on(&mut e);
    lk::aim(&mut e, &[mine], &[]);
    lk::settle(&mut e);
    assert!(lk::tapped(&e, theirs));
    assert_eq!(counters_on(&e, theirs, CounterKind::Stun), 1);
    assert_eq!(counters_on(&e, mine, CounterKind::P1P1), 1);
    for target in [theirs, mine] {
        lk::cast_at(&mut e, P0, tap, &[target], &[]);
        assert_eq!(counters_on(&e, mine, CounterKind::P1P1), 1);
    }
}
