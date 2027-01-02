//! `myth_realized.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// It gains an ability that sets its power and toughness, and can lose it
/// again: without one it is a 0/0. Below rules revision 10 the numbers stayed.
#[test]
fn its_size_is_an_ability_it_can_lose() {
    let myth = index::MYTH_REALIZED;
    for (revision, at) in [(9, Zone::Battlefield), (10, Zone::Graveyard)] {
        let mut e = lk::game_at(revision, SEED, &[myth], &[], &[index::DRESS_DOWN], &[]);
        let id = lk::obj(&e, P0, myth);
        lk::set_counters(&mut e, id, CounterKind::Lore, 3);
        lk::float(&mut e, P0, &[(ManaColor::White, 1), (ManaColor::Blue, 2)]);
        lk::use_ability(&mut e, P0, myth, 2, &[], &[]);
        assert_eq!(pt(&e, id), (3, 3), "revision {revision}");
        lk::cast_at(&mut e, P0, index::DRESS_DOWN, &[], &[]);
        assert_eq!(lk::zone_of(&e, id), at, "revision {revision}");
    }
}
