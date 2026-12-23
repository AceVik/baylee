//! Time Stretch: two extra turns for the player it targets.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("72e56963-a9dd-44dc-a4d3-992b4d89dd28")
}

/// "Target player takes two extra turns after this one."
#[test]
fn the_target_player_takes_the_next_two_turns() {
    for (target, order) in [(P0, [P0, P0, P1, P0]), (P1, [P1, P1, P1, P0])] {
        let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
        kit::float(&mut e, P0, &[(ManaColor::Blue, 10)]);
        cast_with_floating(&mut e, P0, card());
        kit::aim_player(&mut e, target);
        kit::settle(&mut e);
        let whose = order.map(|_| {
            let turn = e.state().turn.number;
            pass_until(&mut e, |e| e.state().turn.number != turn);
            e.state().turn.active
        });
        assert_eq!(whose, order, "two extra turns, then the usual order");
    }
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
