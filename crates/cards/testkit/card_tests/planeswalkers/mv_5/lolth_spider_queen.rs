//! Lolth, Spider Queen: a dead creature is loyalty, and her emblem makes
//! every wound eight.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7a8edf45-206e-4d0e-bd69-06f1ca70d17c")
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

fn loyalty(e: &Engine<RegistryLookup>, id: ObjectId) -> u16 {
    counters_on(e, id, CounterKind::Loyalty)
}

/// "Whenever a creature you control dies, put a loyalty counter on Lolth."
/// and "0: You draw a card and you lose 1 life."
#[test]
fn she_gains_loyalty_from_your_dead_and_draws_for_a_life() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[card(), bears], &[index::HILL_GIANT], &[], &[]);
    let lolth = kit::obj(&e, P0, card());
    kit::set_counters(&mut e, lolth, CounterKind::Loyalty, 5);
    let (mine, theirs) = (kit::obj(&e, P0, bears), kit::obj(&e, P1, index::HILL_GIANT));
    kill(&mut e, theirs);
    kit::settle(&mut e);
    assert_eq!(loyalty(&e, lolth), 5, "not a creature you control");
    kill(&mut e, mine);
    kit::settle(&mut e);
    assert_eq!(loyalty(&e, lolth), 6);
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    assert_eq!((kit::cards_in_hand(&e, P0), kit::life(&e, P0)), (1, 19));
}

/// "−3: Create two 2/1 black Spider creature tokens with reach and menace."
#[test]
fn two_spiders_with_reach_and_menace() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let lolth = kit::obj(&e, P0, card());
    kit::set_counters(&mut e, lolth, CounterKind::Loyalty, 5);
    kit::use_ability(&mut e, P0, card(), 2, &[], &[]);
    let spiders = tokens_of(&e, P0);
    assert_eq!((spiders.len(), loyalty(&e, lolth)), (2, 2));
    let both = KeywordSet::REACH.union(KeywordSet::MENACE);
    assert!(
        spiders
            .iter()
            .all(|s| pt(&e, *s) == (2, 1) && keywords(&e, *s).contains(both))
    );
}

/// The emblem: "Whenever an opponent is dealt combat damage by one or more
/// creatures you control, if that player lost less than 8 life this turn,
/// they lose life equal to the difference": one trigger for two attackers,
/// and none once 8 are gone.
#[test]
fn the_emblem_makes_the_life_lost_eight() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    for (attackers, life) in [(&[bears, giant][..], 12), (&[giant, giant, giant][..], 11)] {
        let mut board = vec![card()];
        board.extend_from_slice(attackers);
        let mut e = kit::game_now(SEED, &board, &[], &[], &[]);
        let lolth = kit::obj(&e, P0, card());
        kit::set_counters(&mut e, lolth, CounterKind::Loyalty, 9);
        kit::use_ability(&mut e, P0, card(), 3, &[], &[]);
        let all = kit::attackers_offered(&mut e);
        assert_eq!(all.len(), attackers.len());
        swing(&mut e, &all);
        kit::through_combat(&mut e);
        assert_eq!(kit::life(&e, P1), life);
    }
}
