//! `crates/cards/sets/2004/src/chk/gutwrencher_oni.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn gutwrencher_oni() -> CardIndex {
    card_index("73af8406-4447-41b2-9cec-1b471759f09c")
}

/// Gutwrencher Oni ({3}{B}{B} 5/4 Demon Spirit):
/// "Trample. At the beginning of your upkeep, discard a card if you don't
/// control an Ogre."
#[test]
fn gutwrencher_oni_forces_upkeep_discard_without_your_ogre() {
    let mut e = Duel::new(SEED, swamp())
        .battlefield(0, &[gutwrencher_oni()])
        // Opponent's Ogre does not satisfy "if you don't control an Ogre".
        .battlefield(1, &[index::GRAY_OGRE])
        .hand(0, &[swamp(), plains(), island()])
        .start();
    keep_mulligans(&mut e);

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(player, lk::P0);
    assert_eq!((min, max), (1, 1));
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![options[0]],
        },
    )
    .unwrap();
    reach_main_phase(&mut e, lk::P0);

    assert_eq!(hand_size(&e, lk::P0), 2, "discarded 1 card on upkeep");
}

#[test]
fn gutwrencher_oni_tramples_and_skips_discard_when_you_control_an_ogre() {
    let mut e = Duel::new(SEED, swamp())
        .battlefield(0, &[gutwrencher_oni(), index::GRAY_OGRE])
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .hand(0, &[swamp(), plains(), island()])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, lk::P0);

    assert_eq!(
        hand_size(&e, lk::P0),
        3,
        "controlling an Ogre prevents the upkeep discard"
    );

    let oni = lk::obj(&e, lk::P0, gutwrencher_oni());
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);

    let offer = lk::attack(&mut e, &[oni]);
    assert!(lk::may_block(&offer, bears, oni));
    lk::block(&mut e, &[(bears, oni)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(
        lk::life(&e, lk::P1),
        17,
        "5/4 with Trample blocked by 2/2 deals 3 excess damage to defender"
    );
}
