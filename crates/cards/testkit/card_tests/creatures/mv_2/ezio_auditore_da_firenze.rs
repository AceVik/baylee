//! Ezio Auditore da Firenze: cheap Assassins once he has hit, and a player at
//! ten life or less who loses the game.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3017ac79-37f1-4cc1-8efd-4add027618a2")
}

/// Ezio attacks the opponent, who is at `life` and blocks nothing; his
/// trigger is on the stack.
fn hits(life: i32) -> Engine<RegistryLookup> {
    let hand = [index::ROYAL_ASSASSIN, index::GRIZZLY_BEARS];
    let mut e = kit::game_now(SEED, &[card()], &[], &hand, &[]);
    kit::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    assert!(
        !kit::castable(&e, P0, index::ROYAL_ASSASSIN),
        "{{1}}{{B}}{{B}}"
    );
    e.dev_state_mut(P0).expect("the harness may set up").players[1].life = life;
    let ezio = kit::obj(&e, P0, card());
    kit::attack(&mut e, &[ezio]);
    kit::block(&mut e, &[]);
    pass_until(&mut e, |e| !stack_is_empty(e));
    assert_eq!(kit::life(&e, P1), life - 3);
    e
}

/// "Assassin spells you cast have freerunning {B}{B}."
#[test]
fn an_assassin_costs_two_black_once_he_has_hit() {
    let mut e = hits(20);
    kit::through_combat(&mut e);
    kit::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    assert!(kit::castable(&e, P0, index::ROYAL_ASSASSIN));
    assert!(!kit::castable(&e, P0, index::GRIZZLY_BEARS), "no Assassin");
}

/// "Whenever Ezio deals combat damage to a player, you may pay
/// {W}{U}{B}{R}{G} if that player has 10 or less life. When you do, that
/// player loses the game."
#[test]
fn a_player_at_ten_life_loses_the_game() {
    let mut e = hits(13);
    kit::float(&mut e, P0, &ManaColor::ALL.map(|color| (color, 1)));
    assert_eq!(kit::until_asked(&mut e), P0);
    kit::yes_no(&mut e, true);
    assert!(!stack_is_empty(&e), "a trigger of its own");
    pass_until(&mut e, |e| matches!(e.pending(), Pending::GameOver(_)));
}

/// At eleven life nothing can be paid.
#[test]
fn a_player_at_eleven_life_is_safe() {
    let mut e = hits(14);
    kit::float(&mut e, P0, &ManaColor::ALL.map(|color| (color, 1)));
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 11);
}
