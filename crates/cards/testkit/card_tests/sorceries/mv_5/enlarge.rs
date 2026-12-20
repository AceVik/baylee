//! `sorceries/mv_5/enlarge.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn enlarge() -> CardIndex {
    card_index("405cd74a-6b44-4a80-b53c-ff1406d8ff45")
}

/// "Target creature gets +7/+7 and gains trample until end of turn. It must be
/// blocked this turn if able.": nine power into an 0/8 Wall, one tramples over.
#[test]
fn enlarge_forces_a_block_and_tramples_over_it() {
    let mut e = lk::game_now(
        SEED,
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[index::WALL_OF_STONE],
        &[enlarge()],
        &[],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, P0, index::HILL_GIANT);
    let wall = lk::obj(&e, P1, index::WALL_OF_STONE);
    lk::float(
        &mut e,
        P0,
        &[(ManaColor::Green, 2), (ManaColor::Colorless, 3)],
    );
    lk::cast_at(&mut e, P0, enlarge(), &[bears], &[]);
    assert_eq!(pt(&e, bears), (9, 9));
    assert!(!keywords(&e, giant).contains(KeywordSet::TRAMPLE));
    lk::must_be_blocked(&mut e, bears, giant, wall);
    lk::through_combat(&mut e);
    assert_eq!(
        lk::life(&e, P1),
        20 - 3 - 1,
        "the Giant unblocked and the Bears' ninth point"
    );
}
