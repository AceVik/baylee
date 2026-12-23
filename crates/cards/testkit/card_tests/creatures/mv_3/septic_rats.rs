//! Septic Rats: poison from its bites makes the next bite bigger.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c7335845-ace9-402d-a5be-3bfe3fe9b089")
}

/// Player 0 attacks player 1 with exactly these; nothing has blocked yet.
#[track_caller]
fn swing(e: &mut Engine<RegistryLookup>, attackers: &[ObjectId]) {
    let able = kit::attackers_offered(e);
    assert!(
        attackers.iter().all(|a| able.contains(a)),
        "they may attack"
    );
    let at = |a: &ObjectId| (*a, Defender::Player(P1));
    let attackers = attackers.iter().map(at).collect();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
}

/// "Whenever this creature attacks, if defending player is poisoned, it gets
/// +1/+1 until end of turn": the first attack poisons, the second is bigger.
#[test]
fn the_rats_grow_against_a_poisoned_player() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let rats = kit::obj(&e, P0, card());
    swing(&mut e, &[rats]);
    kit::settle(&mut e);
    assert_eq!(pt(&e, rats), (2, 2), "nobody is poisoned");
    kit::through_combat(&mut e);
    let poison = |e: &Engine<RegistryLookup>| e.state().players[1].poison;
    assert_eq!((poison(&e), kit::life(&e, P1)), (2, 20), "infect");
    kit::next_main(&mut e, P0);
    swing(&mut e, &[rats]);
    kit::settle(&mut e);
    assert_eq!(pt(&e, rats), (3, 3));
    kit::through_combat(&mut e);
    assert_eq!(poison(&e), 5);
}
