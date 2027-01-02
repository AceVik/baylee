//! `floodpits_drowner.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// Both are shuffled in as one event, and a Drowner that has left is no
/// reason to keep the other.
#[test]
fn both_go_into_their_libraries() {
    let drowner = index::FLOODPITS_DROWNER;
    for killed in [false, true] {
        let mine = [drowner];
        let theirs = [index::GRIZZLY_BEARS];
        let hand = [index::SHOCK];
        let mut e = lk::game_at(10, SEED, &mine, &theirs, &[], &hand);
        let (fish, bears) = (
            lk::obj(&e, P0, drowner),
            lk::obj(&e, P1, index::GRIZZLY_BEARS),
        );
        lk::set_counters(&mut e, bears, CounterKind::Stun, 1);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
        lk::float(&mut e, P1, &[(ManaColor::Red, 1)]);
        activate(&mut e, P0, drowner, 1);
        lk::aim(&mut e, &[bears], &[]);
        if killed {
            lk::pass_once(&mut e);
            cast_with_floating(&mut e, P1, index::SHOCK);
            lk::aim(&mut e, &[fish], &[]);
        }
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, bears), Zone::Library);
        let left = if killed {
            Zone::Graveyard
        } else {
            Zone::Library
        };
        assert_eq!(lk::zone_of(&e, fish), left);
    }
}
