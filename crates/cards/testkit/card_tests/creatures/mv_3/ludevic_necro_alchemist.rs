//! Ludevic, Necro-Alchemist: whoever's turn it is may draw when somebody
//! other than his controller was hurt.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3b9d587c-39d2-44a2-9802-e4217ed389c0")
}

/// Casts a Shock of P0's at `at` with P0 holding priority.
fn shock(e: &mut Engine<RegistryLookup>, at: PlayerId) {
    kit::float(e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(e, P0, index::SHOCK);
    kit::aim(e, &[], &[at]);
}

/// Passes to the end of the turn: who was asked to draw, saying yes.
fn asked_at_the_end(e: &mut Engine<RegistryLookup>) -> Option<PlayerId> {
    let turn = e.state().turn.active;
    pass_until(e, |e| {
        matches!(e.pending(), Pending::YesNo { .. }) || e.state().turn.active != turn
    });
    let Pending::YesNo { player, .. } = e.pending().clone() else {
        return None;
    };
    let before = kit::cards_in_hand(e, player);
    kit::yes_no(e, true);
    assert_eq!(kit::cards_in_hand(e, player), before + 1);
    Some(player)
}

#[test]
fn the_player_whose_turn_it_is_may_draw() {
    let shocks = [index::SHOCK; 3];
    let mut e = kit::game_now(SEED, &[card()], &[], &shocks, &[]);
    shock(&mut e, P1);
    assert_eq!(asked_at_the_end(&mut e), Some(P0));
    reach_their_main_phase(&mut e, P1);
    assert_eq!(
        asked_at_the_end(&mut e),
        None,
        "nobody lost life in that turn"
    );

    reach_their_main_phase(&mut e, P1);
    kit::pass_once(&mut e);
    shock(&mut e, P1);
    assert_eq!(asked_at_the_end(&mut e), Some(P1), "that player, not you");

    kit::next_main(&mut e, P0);
    shock(&mut e, P0);
    assert_eq!(asked_at_the_end(&mut e), None, "a player other than you");
}
