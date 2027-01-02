//! `strixhaven_stadium.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// The tenth point counter takes them all off, and the player who was hit
/// loses the game.
#[test]
fn the_tenth_point_ends_it_for_the_player_hit() {
    let stadium = card_index("2ed0c6fc-b8b4-47da-a04b-1d995bdeecb0");
    for points in [8, 9] {
        let mut e = lk::game_now(SEED, &[stadium, index::SAVANNAH_LIONS], &[], &[], &[]);
        let id = lk::obj(&e, P0, stadium);
        lk::set_counters(&mut e, id, baylee_cards_dsl::counters::POINT, points);
        let lions = lk::obj(&e, P0, index::SAVANNAH_LIONS);
        lk::attack(&mut e, &[lions]);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::GameOver(_)) || lk::life(e, P1) < 20 && stack_is_empty(e)
        });
        let over = matches!(e.pending(), Pending::GameOver(_));
        assert_eq!(over, points == 9, "{points} points before");
    }
}
