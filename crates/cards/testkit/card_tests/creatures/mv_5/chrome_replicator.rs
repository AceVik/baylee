//! Chrome Replicator: a second Construct beside two of a name.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("f379fa0b-e9fc-4307-a574-a0c95e5e7f72")
}

/// "If you control two or more nonland, nontoken permanents with the same name
/// as one another": two Bears, not two Forests and not two different creatures.
#[test]
fn two_of_a_name_bring_a_construct() {
    let (bears, forest) = (index::GRIZZLY_BEARS, index::FOREST);
    for (board, tokens) in [
        ([bears, bears], 1),
        ([forest, forest], 0),
        ([bears, index::HILL_GIANT], 0),
    ] {
        let mut e = kit::game_now(SEED, &board, &[bears], &[card()], &[]);
        kit::cast_at(&mut e, P0, card(), &[], &[]);
        assert_eq!(tokens_of(&e, P0).len(), tokens, "{board:?}");
    }
}
