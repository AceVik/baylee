//! Monstrous Step, played: one creature grows, another has to stand in its way.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("af045109-ed00-469f-814b-c759c0c5357c")
}

#[test]
fn the_giant_grows_and_the_thopter_has_to_block_it() {
    let mut e = kit::game_now(
        SEED,
        &[gray_ogre()],
        &[ornithopter(), index::HILL_GIANT],
        &[card()],
        &[],
    );
    let ogre = kit::obj(&e, P0, gray_ogre());
    let thopter = kit::obj(&e, P1, ornithopter());
    kit::float(&mut e, P0, &[(ManaColor::Green, 5)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[thopter], &[]);
    kit::aim(&mut e, &[ogre], &[]);
    kit::settle(&mut e);
    assert_eq!(pt(&e, ogre), (9, 9));
    let blocks = kit::attack(&mut e, &[ogre]);
    assert!(kit::may_block(&blocks, thopter, ogre));
    assert!(
        e.apply(P1, PlayerAction::DeclareBlockers { blockers: vec![] })
            .is_err(),
        "the thopter is able, so it blocks"
    );
    kit::block(&mut e, &[(thopter, ogre)]);
    kit::through_combat(&mut e);
    assert_eq!(kit::zone_of(&e, thopter), Zone::Graveyard);
}

#[test]
fn nobody_has_to_be_told_to_block() {
    let mut e = kit::game_now(SEED, &[gray_ogre()], &[ornithopter()], &[card()], &[]);
    let ogre = kit::obj(&e, P0, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::Green, 5)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[], &[]);
    kit::aim(&mut e, &[ogre], &[]);
    kit::settle(&mut e);
    assert_eq!(pt(&e, ogre), (9, 9));
    kit::attack(&mut e, &[ogre]);
    kit::block(&mut e, &[]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 11);
}

#[test]
fn it_cycles_for_two() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    let step = in_hand(&e, P0, card()).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    let before = kit::cards_in_hand(&e, P0);
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: step,
            ability_index: 1,
        },
    )
    .unwrap();
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, step), Zone::Graveyard);
    assert_eq!(kit::cards_in_hand(&e, P0), before);
}
