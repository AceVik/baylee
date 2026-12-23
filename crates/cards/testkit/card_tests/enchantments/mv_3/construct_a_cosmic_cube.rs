//! `cards/enchantments/mv_3/construct_a_cosmic_cube.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// The second card of the turn makes a Villain and the seventh counter; the
/// sacrifice hands the opponent's next turn to the Cube's controller.
#[test]
fn the_seventh_counter_trades_the_cube_for_an_opponents_turn() {
    let cube = index::CONSTRUCT_A_COSMIC_CUBE;
    let mut e = kit::game_now(SEED, &[cube], &[], &[index::ANCESTRAL_RECALL], &[]);
    let id = kit::obj(&e, P0, cube);
    e.dev_state_mut(P0)
        .unwrap()
        .object_mut(id)
        .unwrap()
        .counters
        .set(baylee_cards_dsl::counters::PLAN, 6);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, P0, index::ANCESTRAL_RECALL);
    e.apply(P0, PlayerAction::ChoosePlayer(P0)).unwrap();
    kit::resolve_with(&mut e, &[]);
    assert_eq!(kit::zone_of(&e, id), Zone::Graveyard);
    let board = e.state().zones.list(ZoneLocation::Battlefield).clone();
    assert_eq!(board.len(), 1, "one Villain");
    assert_eq!(pt(&e, board[0]), (2, 1));
    assert!(keywords(&e, board[0]).contains(KeywordSet::MENACE));
    pass_until(&mut e, |e| {
        e.state().turn.active == P1
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P1)
    });
    assert_eq!(e.decision_actor(), Some(P0), "their turn, your decisions");
}
