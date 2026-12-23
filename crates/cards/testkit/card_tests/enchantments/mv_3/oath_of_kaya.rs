//! Oath of Kaya, played: three to begin with, two for an attack on a planeswalker of yours, however large.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("8b3febb9-0597-46af-b005-982f1a31c83e")
}

#[test]
fn an_attack_on_the_planeswalker_costs_the_attacker_two_once() {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[gray_ogre(), index::CENTAUR_COURSER, grizzly_bears()],
        &[card(), index::JACE_BELEREN],
        &[],
    );
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::White, 2),
            (ManaColor::Black, 1),
            (ManaColor::Blue, 3),
        ],
    );
    kit::cast_at(&mut e, P0, index::JACE_BELEREN, &[], &[]);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[], &[P1]);
    kit::settle(&mut e);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (23, 17));
    let jace = kit::obj(&e, P0, index::JACE_BELEREN);
    let [ogre, courser, bears] =
        [gray_ogre(), index::CENTAUR_COURSER, grizzly_bears()].map(|c| kit::obj(&e, P1, c));
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == P1),
    );
    e.apply(
        P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![
                (ogre, Defender::Planeswalker(jace)),
                (courser, Defender::Planeswalker(jace)),
                (bears, Defender::Player(P0)),
            ],
        },
    )
    .unwrap();
    kit::settle(&mut e);
    assert_eq!(
        (kit::life(&e, P0), kit::life(&e, P1)),
        (25, 15),
        "two attackers, one attack"
    );
}

#[test]
fn an_attack_on_you_is_no_attack_on_a_planeswalker() {
    let mut e = kit::game_now(SEED, &[card()], &[gray_ogre()], &[], &[]);
    let ogre = kit::obj(&e, P1, gray_ogre());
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
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), 20);
}
