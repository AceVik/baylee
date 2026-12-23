//! Verity Circle, played: it taps a creature and draws for it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("1b80b910-c0e6-42e3-929c-2b4c85c850fe")
}

#[test]
fn its_own_tapping_draws_a_card() {
    let mut e = kit::game_now(SEED, &[card()], &[gray_ogre(), air_elemental()], &[], &[]);
    let [ogre, flier] = [gray_ogre(), air_elemental()].map(|c| kit::obj(&e, P1, c));
    kit::float(&mut e, P0, &[(ManaColor::Blue, 10)]);
    let hand = kit::cards_in_hand(&e, P0);
    activate(&mut e, P0, card(), 1);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is asked for, got {:?}", e.pending())
    };
    assert!(!options.contains(&flier));
    kit::aim(&mut e, &[ogre], &[]);
    assert_eq!(kit::until_asked(&mut e), P0);
    kit::yes_no(&mut e, true);
    kit::settle(&mut e);
    assert!(kit::tapped(&e, ogre));
    assert_eq!(kit::cards_in_hand(&e, P0), hand + 1);
    kit::use_ability(&mut e, P0, card(), 1, &[ogre], &[]);
    assert_eq!(
        kit::cards_in_hand(&e, P0),
        hand + 1,
        "it was tapped already: it did not become tapped"
    );
}
