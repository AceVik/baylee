//! Masako the Humorless: flash, and your tapped creatures block as though
//! untapped.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("bb9e77c0-eb94-4bba-9b71-1935be280b75")
}

/// The bears attacked and are tapped; on the other turn they block, and stay
/// tapped. A tapped creature deals its combat damage as a blocker too.
#[test]
fn tapped_creatures_of_yours_block() {
    let own = [card(), index::GRIZZLY_BEARS];
    let mut e = kit::game_now(SEED, &own, &[index::GRAY_OGRE], &[], &[]);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let ogre = kit::obj(&e, P1, index::GRAY_OGRE);
    kit::attack(&mut e, &[bears]);
    kit::block(&mut e, &[]);
    kit::through_combat(&mut e);
    assert!(kit::tapped(&e, bears));
    let offer = kit::attack(&mut e, &[ogre]);
    assert_eq!(e.state().turn.active, P1);
    assert!(kit::may_block(&offer, bears, ogre));
    kit::block(&mut e, &[(bears, ogre)]);
    kit::through_combat(&mut e);
    assert_eq!(kit::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Graveyard);
    assert_eq!(kit::life(&e, P0), 20);
}

/// "Creatures you control": a tapped creature of the other player stays out.
#[test]
fn an_opponents_tapped_creature_does_not_block() {
    let own = [card(), index::GRIZZLY_BEARS, index::ICY_MANIPULATOR];
    let theirs = [index::GRAY_OGRE, index::HILL_GIANT];
    let mut e = kit::game_now(SEED, &own, &theirs, &[], &[]);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let ogre = kit::obj(&e, P1, index::GRAY_OGRE);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 1)]);
    kit::use_ability(&mut e, P0, index::ICY_MANIPULATOR, 0, &[giant], &[]);
    let offer = kit::attack(&mut e, &[bears]);
    assert!(kit::may_block(&offer, ogre, bears));
    assert!(!kit::may_block(&offer, giant, bears));
}

/// Flash: on the opponent's turn.
#[test]
fn it_comes_on_the_other_turn() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    pass_until(&mut e, |e| {
        e.state().turn.active == P1
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    assert!(kit::castable(&e, P0, card()));
}
