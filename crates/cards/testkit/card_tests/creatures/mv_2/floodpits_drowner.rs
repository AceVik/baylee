//! `floodpits_drowner.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// The stunned creature goes into its owner's library, and the Drowner too
/// unless it has left: at every revision.
#[test]
fn both_go_into_their_libraries() {
    let drowner = index::FLOODPITS_DROWNER;
    for (revision, killed) in [(9, false), (9, true), (10, false), (10, true)] {
        let mine = [drowner];
        let theirs = [index::GRIZZLY_BEARS];
        let hand = [index::SHOCK];
        let mut e = lk::game_at(revision, SEED, &mine, &theirs, &[], &hand);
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

/// Two permanents of one owner are one shuffle (CR 701.24a), and Cosi's
/// Trickster ("whenever an opponent shuffles their library") sees one. Below
/// rules revision 10 it saw two.
#[test]
fn one_library_is_shuffled_once() {
    let drowner = index::FLOODPITS_DROWNER;
    let trickster = index::COSI_S_TRICKSTER;
    for (revision, shuffles) in [(9, 2), (10, 1)] {
        let mine = [drowner, index::GRIZZLY_BEARS];
        let mut e = lk::game_at(revision, SEED, &mine, &[trickster], &[], &[]);
        let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        lk::set_counters(&mut e, bears, CounterKind::Stun, 1);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
        lk::use_ability(&mut e, P0, drowner, 1, &[bears], &[]);
        let watcher = lk::obj(&e, P1, trickster);
        let seen = counters_on(&e, watcher, CounterKind::P1P1);
        assert_eq!(seen, shuffles, "revision {revision}");
    }
}
