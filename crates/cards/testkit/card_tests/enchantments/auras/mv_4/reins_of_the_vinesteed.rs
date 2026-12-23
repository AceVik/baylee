//! Reins of the Vinesteed: from a dead Goblin to a living one.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("db616096-ce15-4c32-b8ff-0fda4dd3b0de")
}

/// "Attached to a creature that shares a creature type with that creature":
/// the other Goblin takes it, and the Giant is not offered.
#[test]
fn it_passes_from_a_dead_goblin_to_a_living_one() {
    let (raiders, brigade) = (index::MONS_S_GOBLIN_RAIDERS, index::GOBLIN_BALLOON_BRIGADE);
    let board = [raiders, brigade, index::HILL_GIANT];
    let mut e = kit::game_now(SEED, &board, &[], &[card()], &[]);
    let (first, second) = (kit::obj(&e, P0, raiders), kit::obj(&e, P0, brigade));
    let giant = kit::obj(&e, P0, index::HILL_GIANT);
    kit::cast_at(&mut e, P0, card(), &[first], &[]);
    assert_eq!(pt(&e, first), (3, 3));
    bury(&mut e, &[first]);
    kit::pass_once(&mut e);
    kit::resolve_with(&mut e, &[giant, second]);
    let reins = kit::obj(&e, P0, card());
    assert_eq!(e.state().object(reins).unwrap().attached_to, Some(second));
    assert_eq!((pt(&e, second), pt(&e, giant)), ((3, 3), (3, 3)));
}
