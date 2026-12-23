//! Geralf, the Fleshwright: each later Zombie of the turn is bigger.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("a62e6cf4-1adb-4c28-b24b-91287bb23e96")
}

/// "Whenever you cast a spell during your turn other than your first spell
/// that turn, create a 2/2 blue and black Zombie Rogue creature token." and
/// "Whenever a Zombie you control enters, put a +1/+1 counter on it for each
/// other Zombie that entered the battlefield under your control this turn."
#[test]
fn every_later_zombie_counts_the_earlier_ones() {
    let corpse = index::WALKING_CORPSE;
    let mut e = kit::game_now(SEED, &[card()], &[], &[corpse, corpse], &[]);
    let counters = |e: &Engine<RegistryLookup>, id| counters_on(e, id, CounterKind::P1P1);
    let two = [(ManaColor::Black, 1), (ManaColor::Colorless, 1)];

    let first = in_hand(&e, P0, corpse).unwrap();
    kit::float(&mut e, P0, &two);
    kit::cast_at(&mut e, P0, corpse, &[], &[]);
    assert!(tokens_of(&e, P0).is_empty(), "the first spell of the turn");
    assert_eq!(counters(&e, first), 0);

    let second = in_hand(&e, P0, corpse).unwrap();
    kit::float(&mut e, P0, &two);
    kit::cast_at(&mut e, P0, corpse, &[], &[]);
    let token = tokens_of(&e, P0);
    assert_eq!(token.len(), 1);
    assert_eq!(counters(&e, token[0]), 1, "the first corpse came before it");
    assert_eq!(counters(&e, second), 2, "the corpse and the token did");
    assert_eq!(counters(&e, first), 0);
}

/// "During your turn": a second spell on the opponent's turn makes nothing.
#[test]
fn spells_on_their_turn_make_no_zombie() {
    let bolt = index::LIGHTNING_BOLT;
    let mut e = kit::game_now(SEED, &[card()], &[], &[bolt, bolt], &[]);
    kit::to_step(&mut e, P0, Step::End);
    pass_until(&mut e, |e| {
        e.state().turn.active != P0
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });
    for _ in 0..2 {
        kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
        cast_with_floating(&mut e, P0, bolt);
        kit::aim(&mut e, &[], &[kit::P1]);
    }
    kit::settle(&mut e);
    assert!(tokens_of(&e, P0).is_empty());
}
