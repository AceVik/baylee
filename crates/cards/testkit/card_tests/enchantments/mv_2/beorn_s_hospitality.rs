//! `beorn_s_hospitality.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// It gains the ability that makes it as big as your lands are many, so it
/// grows with them and can lose the ability again: with every ability gone it
/// is a 0/0 under its counter. Below rules revision 10 the size was the
/// effect's own and stayed.
#[test]
fn its_size_is_an_ability_it_can_lose() {
    let bear = index::BEORN_S_HOSPITALITY;
    let forest = forest();
    for (revision, left) in [(9, (4, 4)), (10, (1, 1))] {
        let mine = [bear, forest, forest];
        let hand = [forest, index::DRESS_DOWN];
        let mut e = lk::game_at(revision, SEED, &mine, &[], &hand, &[]);
        let id = lk::obj(&e, P0, bear);
        lk::float(&mut e, P0, &[(ManaColor::Green, 7)]);
        lk::use_ability(&mut e, P0, bear, 1, &[], &[]);
        assert_eq!(pt(&e, id), (2, 2), "two lands");
        play_land(&mut e, P0, forest);
        assert_eq!(pt(&e, id), (3, 3), "one more, revision {revision}");
        lk::aim(&mut e, &[id], &[]);
        lk::settle(&mut e);
        assert_eq!(pt(&e, id), (4, 4), "and a counter");
        lk::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
        lk::cast_at(&mut e, P0, index::DRESS_DOWN, &[], &[]);
        assert_eq!(pt(&e, id), left, "revision {revision}");
    }
}
