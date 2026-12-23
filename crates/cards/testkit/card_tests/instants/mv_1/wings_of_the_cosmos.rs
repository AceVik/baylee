//! Wings of the Cosmos, played: a tapped creature rises to block a flyer.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("afa9cf24-cd02-41f5-9141-f6ff6f27d528")
}

#[test]
fn the_creature_grows_flies_and_untaps() {
    let mut e = kit::game_now(SEED, &[gray_ogre()], &[], &[card()], &[]);
    let ogre = kit::obj(&e, P0, gray_ogre());
    kit::attack(&mut e, &[ogre]);
    kit::block(&mut e, &[]);
    assert!(kit::tapped(&e, ogre));
    pass_until(&mut e, |e| {
        e.state().turn.phase == Phase::SecondMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    kit::cast_at(&mut e, P0, card(), &[ogre], &[]);
    assert!(!kit::tapped(&e, ogre));
    assert_eq!(pt(&e, ogre), (3, 5));
    assert!(keywords(&e, ogre).contains(baylee_cards_dsl::KeywordSet::FLYING));
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(pt(&e, ogre), (2, 2));
    assert!(!keywords(&e, ogre).contains(baylee_cards_dsl::KeywordSet::FLYING));
}
