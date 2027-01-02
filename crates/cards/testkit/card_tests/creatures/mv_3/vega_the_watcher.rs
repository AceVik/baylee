//! `vega_the_watcher.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "From anywhere other than your hand": another player's hand is one such
/// place. Below rules revision 10 any hand was yours.
#[test]
fn another_players_hand_is_not_your_hand() {
    let shaman = index::MINDCLAW_SHAMAN;
    for (revision, drawn) in [(9, 0), (10, 1)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::VEGA_THE_WATCHER],
            &[],
            &[shaman],
            &[index::DARK_RITUAL],
        );
        let ritual = in_hand(&e, P1, index::DARK_RITUAL).unwrap();
        lk::float(&mut e, P0, &[(ManaColor::Red, 5)]);
        let hand = lk::cards_in_hand(&e, P0);
        cast_with_floating(&mut e, P0, shaman);
        lk::resolve_with(&mut e, &[ritual]);
        assert_eq!(lk::zone_of(&e, ritual), Zone::Graveyard);
        assert_eq!(lk::cards_in_hand(&e, P0), hand - 1 + drawn);
    }
}
