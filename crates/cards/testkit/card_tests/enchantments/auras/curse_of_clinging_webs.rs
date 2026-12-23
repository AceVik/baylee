//! Curse of Clinging Webs, played: the cursed player's dead creatures are exiled and feed your Spiders.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d063f1d4-eb6b-40fa-97b7-f15ea53397fb")
}

#[test]
fn their_dead_creature_is_exiled_and_you_get_a_spider() {
    let mut e = kit::game_now(SEED, &[gray_ogre()], &[gray_ogre()], &[card()], &[]);
    let mine = kit::obj(&e, P0, gray_ogre());
    let theirs = kit::obj(&e, P1, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::Green, 3)]);
    kit::cast_at(&mut e, P0, card(), &[], &[P1]);

    kill(&mut e, mine);
    kit::settle(&mut e);
    assert_eq!(
        kit::zone_of(&e, mine),
        Zone::Graveyard,
        "you are not cursed"
    );
    assert!(tokens_of(&e, P0).is_empty());

    kill(&mut e, theirs);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Exile);
    let spiders = tokens_of(&e, P0);
    assert_eq!(spiders.len(), 1, "you create it, not the cursed player");
    assert_eq!(pt(&e, spiders[0]), (1, 2));
    assert!(tokens_of(&e, P1).is_empty());
}
