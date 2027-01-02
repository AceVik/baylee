//! `the_ooze.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// "Create a Mutagen token for each +1/+1 counter on it", also where the
/// creature goes back to the hand.
#[test]
fn counters_become_mutagen() {
    let ooze = card_index("82a6fa6f-13c2-4ea3-bec2-c51b56b2783b");
    let bears = index::GRIZZLY_BEARS;
    let mut e = lk::game_now(SEED, &[ooze, bears], &[], &[index::UNSUMMON], &[]);
    let id = lk::obj(&e, P0, bears);
    lk::set_counters(&mut e, id, CounterKind::P1P1, 2);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    lk::cast_at(&mut e, P0, index::UNSUMMON, &[id], &[]);
    assert_eq!(lk::token_names(&e, P0), ["Mutagen", "Mutagen"]);
}
