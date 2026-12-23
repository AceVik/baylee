//! Skophos Maze-Warden, played: whoever his Labyrinth leads astray may meet him.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7d9b7fca-9514-4aea-be51-b6c8debb3de4")
}

#[test]
fn he_fights_what_the_labyrinth_targets() {
    let mut e = kit::game_now(
        SEED,
        &[card(), labyrinth_of_skophos()],
        &[gray_ogre()],
        &[],
        &[],
    );
    let warden = kit::obj(&e, P0, card());
    let ogre = kit::obj(&e, P1, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 1)]);
    kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
    assert_eq!(pt(&e, warden), (4, 3));
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == P1),
    );
    e.apply(
        P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![(ogre, Defender::Player(P0))],
        },
    )
    .unwrap();
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P0),
    );
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 4)]);
    activate(&mut e, P0, labyrinth_of_skophos(), 1);
    kit::aim(&mut e, &[ogre], &[]);
    assert_eq!(kit::until_asked(&mut e), P0);
    kit::yes_no(&mut e, true);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Graveyard);
    assert_eq!(kit::damage_on(&e, warden), 2);
}
