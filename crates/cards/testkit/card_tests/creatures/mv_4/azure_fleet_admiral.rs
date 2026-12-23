//! Azure Fleet Admiral: the monarch's creatures let it pass.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("b39f228f-d146-49c6-bab4-5304e0f742d8")
}

/// While its controller is the monarch the opponent's Bears may block it, and
/// once the opponent has taken the crown they may not.
#[test]
fn the_monarchs_creatures_cannot_block_it() {
    for (monarch, may) in [(P0, true), (P1, false)] {
        let bears = index::GRIZZLY_BEARS;
        let mut e = kit::game_now(SEED, &[], &[bears], &[card()], &[]);
        kit::cast_at(&mut e, P0, card(), &[], &[]);
        assert_eq!(e.state().monarch, Some(P0));
        kit::next_main(&mut e, P0);
        e.dev_state_mut(P0).unwrap().monarch = Some(monarch);
        let (own, blocker) = (kit::obj(&e, P0, card()), kit::obj(&e, P1, bears));
        let offer = kit::attack(&mut e, &[own]);
        assert_eq!(kit::may_block(&offer, blocker, own), may);
    }
}
