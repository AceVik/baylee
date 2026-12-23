//! `cards/creatures/mv_2/joined_researchers.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn an_opponent_with_more_cards_prepares_it_at_the_end_step() {
    for (theirs, prepared) in [(vec![index::SOL_RING], true), (vec![], false)] {
        let card = index::JOINED_RESEARCHERS;
        let mut e = kit::game_now(SEED, &[card], &[], &[], &theirs);
        let id = kit::obj(&e, P0, card);
        pass_until(&mut e, |e| e.state().turn.active == P1);
        assert_eq!(kit::is_prepared(&e, id), prepared);
    }
}
