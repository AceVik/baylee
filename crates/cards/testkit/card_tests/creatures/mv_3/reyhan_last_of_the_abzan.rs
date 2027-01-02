//! `reyhan_last_of_the_abzan.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// "If it had one or more +1/+1 counters on it, you may put that many +1/+1
/// counters on target creature": of Reyhan too, as it last was.
#[test]
fn its_counters_go_on() {
    let reyhan = card_index("3e7df01c-75af-440d-97fd-1b1b794281b9");
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let mut e = lk::game_now(SEED, &[bears, giant], &[], &[reyhan, index::MURDER], &[]);
    let target = lk::obj(&e, P0, bears);
    lk::float(&mut e, P0, &[(ManaColor::Black, 5), (ManaColor::Green, 1)]);
    cast_with_floating(&mut e, P0, reyhan);
    lk::settle(&mut e);
    let id = lk::obj(&e, P0, reyhan);
    assert_eq!(pt(&e, id), (3, 3));
    cast_with_floating(&mut e, P0, index::MURDER);
    lk::aim(&mut e, &[id], &[]);
    lk::go_on(&mut e);
    lk::aim(&mut e, &[target], &[]);
    lk::go_on(&mut e);
    lk::may(&mut e, P0, true);
    lk::settle(&mut e);
    assert_eq!(pt(&e, target), (5, 5));
}
