//! Graxiplon: only a player with three creatures of one kind may block it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("b81ed78a-1bcc-4a98-8d06-6c9fdff0a8d3")
}

/// "This creature can't be blocked unless defending player controls three or
/// more creatures that share a creature type."
#[test]
fn it_is_blockable_only_by_a_player_with_three_of_a_kind() {
    let (bears, elves, giant) = (
        index::GRIZZLY_BEARS,
        index::LLANOWAR_ELVES,
        index::HILL_GIANT,
    );
    for (theirs, blockable) in [
        (&[bears, bears, bears][..], true),
        (&[bears, bears, elves, giant][..], false),
    ] {
        let mut e = kit::game_now(SEED, &[card()], theirs, &[], &[]);
        let graxiplon = kit::obj(&e, P0, card());
        let blocker = kit::obj(&e, P1, bears);
        let blocks = kit::attack(&mut e, &[graxiplon]);
        assert_eq!(
            kit::may_block(&blocks, blocker, graxiplon),
            blockable,
            "{}",
            theirs.len()
        );
    }
}
