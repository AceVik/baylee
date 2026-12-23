//! Brimaz, King of Oreskos: a Cat Soldier attacks beside him, or blocks what
//! he blocks.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("49471b65-be9d-4ded-b2e5-dfc81b306b54")
}

/// "Whenever Brimaz attacks, create a 1/1 white Cat Soldier creature token with
/// vigilance that's attacking."
#[test]
fn attacking_he_brings_a_cat_that_attacks() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let brimaz = kit::obj(&e, P0, card());
    kit::attack(&mut e, &[brimaz]);
    let [cat] = tokens_of(&e, P0)[..] else {
        panic!("one Cat Soldier")
    };
    assert!(!kit::tapped(&e, cat), "not \"tapped and attacking\"");
    kit::block(&mut e, &[]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 16);
}

/// "Whenever Brimaz blocks a creature, create a 1/1 white Cat Soldier creature
/// token with vigilance that's blocking that creature."
#[test]
fn blocking_he_brings_a_cat_that_blocks_the_same_creature() {
    let ogre = index::HILL_GIANT;
    let mut e = kit::game_now(SEED, &[ogre], &[card()], &[], &[]);
    let (giant, brimaz) = (kit::obj(&e, P0, ogre), kit::obj(&e, P1, card()));
    let offer = kit::attack(&mut e, &[giant]);
    assert!(kit::may_block(&offer, brimaz, giant));
    kit::block(&mut e, &[(brimaz, giant)]);
    kit::settle(&mut e);
    let [cat] = tokens_of(&e, P1)[..] else {
        panic!("one Cat Soldier")
    };
    assert_eq!(e.state().combat.blockers_of(giant), [brimaz, cat]);
    // Its 3 damage goes to Brimaz; it is dealt 3 + 1.
    for _ in 0..20 {
        let (seat, action) = match e.pending().clone() {
            _ if e.state().turn.phase == Phase::SecondMain => break,
            Pending::Priority { player, .. } => (player, PlayerAction::PassPriority),
            Pending::ChooseNumber { player, max, .. } => (player, PlayerAction::ChooseNumber(max)),
            other => panic!("not asked here: {other:?}"),
        };
        e.apply(seat, action).unwrap();
    }
    assert_eq!(kit::zone_of(&e, giant), Zone::Graveyard);
    assert_eq!(kit::life(&e, P1), 20);
}
