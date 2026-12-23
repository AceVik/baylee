//! Mister Negative: trades lives and is paid for the loss.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const NEGATIVE: CardIndex = index::MISTER_NEGATIVE;

/// Seat 0 at `mine` and seat 1 at `theirs` after the exchange; the cards seat
/// 0 drew.
#[track_caller]
fn exchanged(mine: i32, theirs: i32, yes: bool) -> (i32, i32, usize) {
    let mut e = kit::game_now(SEED, &[], &[], &[NEGATIVE], &[]);
    let state = e.dev_state_mut(P0).expect("the harness may set up");
    state.players[0].life = mine;
    state.players[1].life = theirs;
    e.refresh_offer();
    kit::float(&mut e, P0, &[(ManaColor::White, 6), (ManaColor::Black, 1)]);
    e.apply(
        P0,
        PlayerAction::CastSpell {
            card: in_hand(&e, P0, NEGATIVE).unwrap(),
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseTargets { .. } | Pending::YesNo { .. }
        )
    });
    if matches!(e.pending(), Pending::ChooseTargets { .. }) {
        kit::aim(&mut e, &[], &[P1]);
    }
    assert_eq!(kit::until_asked(&mut e), P0);
    kit::yes_no(&mut e, yes);
    kit::settle(&mut e);
    (
        kit::life(&e, P0),
        kit::life(&e, P1),
        kit::cards_in_hand(&e, P0),
    )
}

/// "You may exchange life totals with target opponent. If you lost life this
/// way, draw that many cards": what the opponent lost draws nothing.
#[test]
fn only_what_you_lose_is_drawn() {
    assert_eq!(exchanged(20, 15, true), (15, 20, 5));
    assert_eq!(exchanged(9, 15, true), (15, 9, 0));
    assert_eq!(exchanged(20, 15, false), (20, 15, 0));
}
