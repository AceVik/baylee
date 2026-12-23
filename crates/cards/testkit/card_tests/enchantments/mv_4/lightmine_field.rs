//! Lightmine Field, played: each attacker is dealt as much as there are attackers, on either side.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("20490b29-4f08-48a2-bf54-2ba118e746ac")
}

#[test]
fn each_attacker_takes_the_number_of_attackers() {
    let mut e = kit::game_now(
        SEED,
        &[
            card(),
            index::CRAW_WURM,
            index::CENTAUR_COURSER,
            gray_ogre(),
        ],
        &[index::AEGIS_TURTLE],
        &[],
        &[],
    );
    let [wurm, courser, ogre] =
        [index::CRAW_WURM, index::CENTAUR_COURSER, gray_ogre()].map(|c| kit::obj(&e, P0, c));
    let turtle = kit::obj(&e, P1, index::AEGIS_TURTLE);
    kit::attack(&mut e, &[wurm, courser]);
    kit::settle(&mut e);
    assert_eq!(
        (kit::damage_on(&e, wurm), kit::damage_on(&e, courser)),
        (2, 2)
    );
    assert_eq!(
        (kit::damage_on(&e, ogre), kit::damage_on(&e, turtle)),
        (0, 0)
    );
}

#[test]
fn a_lone_attacker_of_the_opponent_takes_one() {
    let mut e = kit::game_now(SEED, &[card()], &[index::CENTAUR_COURSER], &[], &[]);
    let courser = kit::obj(&e, P1, index::CENTAUR_COURSER);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == P1),
    );
    e.apply(
        P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![(courser, Defender::Player(P0))],
        },
    )
    .unwrap();
    kit::settle(&mut e);
    assert_eq!(kit::damage_on(&e, courser), 1);
}
