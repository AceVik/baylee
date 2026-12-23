//! Transcendence: no life is no loss, twenty life is one.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("f9279f8f-3d19-4f5b-b194-cb8c65313b7e")
}

/// A game in which player 0 has `life` and Transcendence on the battlefield, with `bolts`
/// Lightning Bolts in hand and the mana for them.
fn with_life(life: i32, bolts: usize) -> Engine<RegistryLookup> {
    let mut hand = vec![index::LIGHTNING_BOLT; bolts];
    hand.push(card());
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    let state = e.dev_state_mut(P0).expect("the harness may set up");
    state.players[0].life = life;
    e.refresh_offer();
    kit::float(&mut e, P0, &[(ManaColor::White, 6), (ManaColor::Red, 9)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    e
}

/// "You don't lose the game for having 0 or less life. Whenever you lose life, you gain 2 life for
/// each 1 life you lost."
#[test]
fn life_below_zero_is_survived_and_each_loss_comes_back_twice() {
    let mut e = with_life(2, 1);
    cast_with_floating(&mut e, P0, index::LIGHTNING_BOLT);
    kit::aim(&mut e, &[], &[P0]);
    kit::pass_once(&mut e);
    kit::pass_once(&mut e);
    assert_eq!(kit::life(&e, P0), -1, "the trigger is still on the stack");
    assert!(!matches!(e.pending(), Pending::GameOver(_)));
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P0), 5, "six for the three lost");
}

/// "When you have 20 or more life, you lose the game."
#[test]
fn twenty_life_loses_the_game() {
    let mut e = with_life(17, 1);
    kit::settle(&mut e);
    assert!(
        !matches!(e.pending(), Pending::GameOver(_)),
        "seventeen is safe"
    );
    cast_with_floating(&mut e, P0, index::LIGHTNING_BOLT);
    kit::aim(&mut e, &[], &[P0]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::GameOver(_)));
    let Pending::GameOver(result) = e.pending() else {
        unreachable!()
    };
    let other = baylee_engine::win::Victor::Player(P1);
    assert_eq!(result.winner, Some(other), "14 and six more are 20");
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
