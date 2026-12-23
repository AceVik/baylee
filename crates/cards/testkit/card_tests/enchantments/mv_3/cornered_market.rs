//! Cornered Market: a name on the battlefield is taken, a basic land's is
//! not.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("1784bbaa-67b1-4bd1-bf77-53da2bfbf7fc")
}

/// The Bears of the other player lock yours out; the Giant and a second Forest
/// go on.
#[test]
fn a_name_on_the_battlefield_is_taken() {
    let (bears, forest, tower) = (index::GRIZZLY_BEARS, index::FOREST, index::BAYOU);
    let hand = [bears, index::HILL_GIANT, forest, tower];
    let board = [card(), forest, tower];
    let mut e = kit::game_now(SEED, &board, &[bears], &hand, &[]);
    kit::float(&mut e, P0, &[(ManaColor::Green, 2), (ManaColor::Red, 4)]);
    assert!(!kit::castable(&e, P0, bears), "their Bears are out");
    assert!(kit::castable(&e, P0, index::HILL_GIANT));
    let held = |c| in_hand(&e, P0, c).expect("in hand");
    let Pending::Priority { legal, .. } = e.pending() else {
        panic!("nobody is asked: {:?}", e.pending());
    };
    assert!(legal.lands.contains(&held(forest)), "a basic land");
    assert!(!legal.lands.contains(&held(tower)), "a nonbasic one");
}
