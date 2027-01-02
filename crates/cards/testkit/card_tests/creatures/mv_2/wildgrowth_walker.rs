//! `wildgrowth_walker.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "Whenever a creature you control explores": once for each, whether a land
/// was found or not, and not for the creature of somebody else.
#[test]
fn every_exploring_of_yours_counts() {
    let walker = card_index("d80562c2-cf90-43a4-9721-28da40fdfeed");
    let scout = index::MERFOLK_BRANCHWALKER;
    for found in [index::FOREST, index::GRIZZLY_BEARS] {
        let mut e = lk::game_now(SEED, &[walker], &[], &[scout, found], &[scout]);
        let id = lk::obj(&e, P0, walker);
        lk::put_on_top(&mut e, P0, found);
        lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
        cast_with_floating(&mut e, P0, scout);
        lk::resolve_with(&mut e, &[]);
        assert_eq!((pt(&e, id), lk::life(&e, P0)), ((2, 4), 23));
        lk::next_main(&mut e, P1);
        lk::float(&mut e, P1, &[(ManaColor::Green, 2)]);
        cast_with_floating(&mut e, P1, scout);
        lk::resolve_with(&mut e, &[]);
        assert_eq!((pt(&e, id), lk::life(&e, P0)), ((2, 4), 23));
    }
}
