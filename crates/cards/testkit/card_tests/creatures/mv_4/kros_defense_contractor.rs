//! Kros, Defense Contractor: a shield for a stranger, who has to fight for it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("debeb004-3157-43cf-95fd-220777417ff7")
}

/// To my next upkeep, where the shield is asked for.
fn to_the_shield(e: &mut Engine<RegistryLookup>) {
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseTargets { .. }));
}

/// "Put a shield counter on target creature an opponent controls" and "tap
/// that creature and goad it. It gains trample until your next turn."
#[test]
fn a_shielded_creature_is_tapped_goaded_and_tramples() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[card(), bears], &[bears], &[], &[]);
    let theirs = kit::obj(&e, P1, bears);
    reach_their_main_phase(&mut e, P1);
    to_the_shield(&mut e);
    assert_eq!(aim_at(&mut e, P0, theirs), [theirs], "only an opponent's");
    kit::settle(&mut e);
    assert_eq!(counters_on(&e, theirs, CounterKind::Shield), 1);
    assert!(kit::tapped(&e, theirs));
    let tramples =
        |e: &Engine<RegistryLookup>| keywords_of(e, theirs).contains(KeywordSet::TRAMPLE);
    assert!(tramples(&e));
    reach_their_main_phase(&mut e, P1);
    let able = kit::attackers_offered(&mut e);
    assert_eq!(able, [theirs]);
    let nobody = PlayerAction::DeclareAttackers { attackers: vec![] };
    assert!(e.apply(P1, nobody).is_err(), "a goaded creature attacks");
    let attackers = vec![(theirs, Defender::Player(P0))];
    e.apply(P1, PlayerAction::DeclareAttackers { attackers })
        .expect("I am the only one it can attack");
    assert!(tramples(&e), "until my next turn");
    to_the_shield(&mut e);
    assert!(!tramples(&e));
}

/// "A creature you don't control": counters I put on my own creature do
/// nothing to it.
#[test]
fn my_own_creature_is_left_alone() {
    let (bears, elixir) = (index::GRIZZLY_BEARS, index::BATTLEGROWTH);
    let mut e = kit::game_now(SEED, &[card(), bears], &[bears], &[elixir, elixir], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    for (seat, touched) in [(P0, false), (P1, true)] {
        let bears = kit::obj(&e, seat, bears);
        kit::cast_at(&mut e, P0, elixir, &[bears], &[]);
        kit::settle(&mut e);
        assert_eq!(counters_on(&e, bears, CounterKind::P1P1), 1);
        assert_eq!(kit::tapped(&e, bears), touched);
    }
}
