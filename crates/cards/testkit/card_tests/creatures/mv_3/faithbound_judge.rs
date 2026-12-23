//! Faithbound Judge: three judgments before it moves, and three more for the
//! accused.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("830e3e37-a80c-4b0e-b9af-393ad4ca01d7")
}
use baylee_cards_dsl::counters::JUDGMENT;

/// "If this creature has two or fewer judgment counters on it, put a judgment
/// counter on it", and with three "it can attack as though it didn't have
/// defender".
#[test]
fn the_judge_waits_for_three_counters() {
    let mut e = kit::game_now(SEED, &[card(), index::GRIZZLY_BEARS], &[], &[], &[]);
    let judge = kit::obj(&e, P0, card());
    kit::set_counters(&mut e, judge, JUDGMENT, 1);
    kit::next_main(&mut e, P0);
    assert_eq!(counters_on(&e, judge, JUDGMENT), 2);
    let able = kit::attackers_offered(&mut e);
    assert!(!able.contains(&judge), "a defender with two");
    for _ in 0..2 {
        kit::next_main(&mut e, P0);
        assert_eq!(counters_on(&e, judge, JUDGMENT), 3, "and never a fourth");
    }
    assert!(kit::attackers_offered(&mut e).contains(&judge));
    kit::declare(&mut e, &[judge]);
    assert!(!kit::tapped(&e, judge), "vigilance");
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 16);
}

/// Sinner's Judgment, cast from my graveyard for its disturb cost, on the
/// second of three players.
fn accused() -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = Duel::table(SEED, forest(), 3).hand(0, &[card()]).start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let curse = kit::into_graveyard(&mut e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::White, 7)]);
    e.apply(P0, PlayerAction::CastSpell { card: curse })
        .expect("disturb");
    kit::aim_player(&mut e, P1);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, curse), Zone::Battlefield);
    (e, curse)
}

/// "Put a judgment counter on this Aura. Then if there are three or more
/// judgment counters on it, enchanted player loses the game."
#[test]
fn the_third_judgment_ends_the_accuseds_game() {
    let (mut e, curse) = accused();
    kit::set_counters(&mut e, curse, JUDGMENT, 1);
    kit::next_main(&mut e, P0);
    assert_eq!(counters_on(&e, curse, JUDGMENT), 2);
    assert!(!e.state().has_left(P1));
    pass_until(&mut e, |e| e.state().has_left(P1));
    assert_eq!(e.state().turn.active, P0, "in my upkeep");
    assert!(!e.state().has_left(P0) && !e.state().has_left(PlayerId::new(2)));
}

/// "If Sinner's Judgment would be put into a graveyard from anywhere, exile it
/// instead."
#[test]
fn a_destroyed_judgment_is_exiled() {
    let (mut e, curse) = accused();
    kill(&mut e, curse);
    assert_eq!(kit::zone_of(&e, curse), Zone::Exile);
}
