//! Struggle for Project Purity: Brotherhood shares cards, Enclave answers an
//! attack with rad counters.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("5958e9e3-9457-48e1-afc1-a5c89e3b0ed0")
}

/// Three at the table, three Grizzly Bears on the second player's side: casts
/// it and chooses the `n`th word.
fn struggle(n: usize) -> Engine<RegistryLookup> {
    let bears = index::GRIZZLY_BEARS;
    let mut e = Duel::table(SEED, forest(), 3)
        .hand(0, &[card()])
        .battlefield(1, &[bears, bears, bears])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCastMode { .. })
    });
    e.apply(P0, PlayerAction::ChooseMode(n)).unwrap();
    kit::settle(&mut e);
    e
}

/// "Brotherhood — At the beginning of your upkeep, each opponent draws a card.
/// You draw a card for each card drawn this way."
#[test]
fn brotherhood_draws_me_a_card_for_each_opponents_card() {
    let mut e = struggle(0);
    reach_their_main_phase(&mut e, P1);
    pass_until(&mut e, |e| {
        e.state().turn.active == P0 && !stack_is_empty(e)
    });
    let p2 = PlayerId::new(2);
    let hands = |e: &Engine<RegistryLookup>| [P0, P1, p2].map(|p| kit::cards_in_hand(e, p));
    let before = hands(&e);
    kit::settle(&mut e);
    assert_eq!(hands(&e), [before[0] + 2, before[1] + 1, before[2] + 1]);
}

/// "Enclave — Whenever a player attacks you with one or more creatures, that
/// player gets twice that many rad counters." The third creature attacks
/// somebody else.
#[test]
fn enclave_gives_the_attacker_two_counters_a_creature() {
    let mut e = struggle(1);
    reach_their_main_phase(&mut e, P1);
    let bears = all_on_battlefield(&e, P1, index::GRIZZLY_BEARS);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let other = Defender::Player(PlayerId::new(2));
    let attackers = vec![
        (bears[0], Defender::Player(P0)),
        (bears[1], Defender::Player(P0)),
        (bears[2], other),
    ];
    e.apply(P1, PlayerAction::DeclareAttackers { attackers })
        .expect("they may attack");
    kit::settle(&mut e);
    let rad = [0, 1, 2].map(|p: usize| e.state().players[p].rad);
    assert_eq!(rad, [0, 4, 0]);
}
