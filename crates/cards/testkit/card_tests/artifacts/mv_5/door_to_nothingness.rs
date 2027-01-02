//! `door_to_nothingness.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};

/// "Target player loses the game": that player, not the one who pays.
#[test]
fn the_target_loses_the_game() {
    let door = card_index("b919cca5-88c0-4104-b54e-49644fbf78a5");
    let mut e = lk::game_now(SEED, &[door], &[], &[], &[]);
    lk::float(
        &mut e,
        P0,
        &[
            (ManaColor::White, 2),
            (ManaColor::Blue, 2),
            (ManaColor::Black, 2),
            (ManaColor::Red, 2),
            (ManaColor::Green, 2),
        ],
    );
    activate(&mut e, P0, door, 0);
    lk::aim(&mut e, &[], &[P1]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::GameOver(_)));
    let lost = |seat: PlayerId| e.state().players[usize::from(seat.get())].has_lost();
    assert!(lost(P1) && !lost(P0));
}
