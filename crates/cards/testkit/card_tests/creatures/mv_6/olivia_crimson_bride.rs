//! Olivia, Crimson Bride, played: a dead creature joins the attack and stays while a legendary Vampire does.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("8922a91e-3d15-4351-8d77-e0d6bc4de82e")
}

#[test]
fn the_returned_creature_attacks_and_is_exiled_once_olivia_is_gone() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[gray_ogre()], &[gray_ogre()]);
    let olivia = kit::obj(&e, P0, card());
    let ogre = kit::into_graveyard(&mut e, P0, gray_ogre());
    kit::into_graveyard(&mut e, P1, gray_ogre());
    kit::attackers_offered(&mut e);
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(olivia, Defender::Player(P1))],
        },
    )
    .unwrap();
    assert_eq!(
        pass_until_targets(&mut e, P0),
        vec![ogre],
        "a creature card in your graveyard"
    );
    kit::aim(&mut e, &[ogre], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Battlefield);
    assert!(kit::tapped(&e, ogre));
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 20 - 3 - 2, "it was attacking");
    assert_eq!(
        kit::zone_of(&e, ogre),
        Zone::Battlefield,
        "Olivia is a legendary Vampire"
    );

    kill(&mut e, olivia);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Exile);
}
