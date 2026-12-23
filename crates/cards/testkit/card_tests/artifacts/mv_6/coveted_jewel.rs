//! Coveted Jewel, played: it goes to whoever gets through, once for the whole attack.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("98492d7d-3b9e-4ae1-ac45-1b508d6d2670")
}

#[test]
fn an_unblocked_attack_takes_it_with_three_cards() {
    let mut e = kit::game_now(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[gray_ogre(), index::CENTAUR_COURSER],
        &[card()],
        &[],
    );
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 6)]);
    let hand = kit::cards_in_hand(&e, P0);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert_eq!(kit::cards_in_hand(&e, P0), hand + 2, "cast one, drew three");
    let jewel = kit::obj(&e, P0, card());
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let ogre = kit::obj(&e, P1, gray_ogre());
    let courser = kit::obj(&e, P1, index::CENTAUR_COURSER);
    activate(&mut e, P0, card(), 1);
    if let Pending::ChooseColor { player, .. } = e.pending().clone() {
        e.apply(player, PlayerAction::ChooseColor(ManaColor::Red))
            .unwrap();
    }
    assert!(kit::tapped(&e, jewel));
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == P1),
    );
    let theirs = kit::cards_in_hand(&e, P1);
    e.apply(
        P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![
                (ogre, Defender::Player(P0)),
                (courser, Defender::Player(P0)),
            ],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    kit::block(&mut e, &[(bears, ogre)]);
    kit::settle(&mut e);
    assert_eq!(
        kit::cards_in_hand(&e, P1),
        theirs + 3,
        "one creature got through"
    );
    assert_eq!(e.state().object(jewel).unwrap().controller, P1);
    assert!(!kit::tapped(&e, jewel), "untapped for its new controller");
}

/// "Whenever one or more creatures an opponent controls attack you and aren't
/// blocked": two that get through are one trigger.
#[test]
fn two_unblocked_attackers_are_one_trigger() {
    let attackers = [gray_ogre(), index::CENTAUR_COURSER];
    let mut e = kit::game_now(SEED, &[card()], &attackers, &[], &[]);
    let jewel = kit::obj(&e, P0, card());
    let attackers = attackers.map(|c| (kit::obj(&e, P1, c), Defender::Player(P0)));
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == P1),
    );
    let theirs = kit::cards_in_hand(&e, P1);
    e.apply(
        P1,
        PlayerAction::DeclareAttackers {
            attackers: attackers.to_vec(),
        },
    )
    .unwrap();
    kit::through_combat(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P1), theirs + 3);
    assert_eq!(e.state().object(jewel).unwrap().controller, P1);
}

#[test]
fn an_attack_wholly_blocked_leaves_it() {
    let mut e = kit::game_now(
        SEED,
        &[card(), index::GRIZZLY_BEARS],
        &[gray_ogre()],
        &[],
        &[],
    );
    let jewel = kit::obj(&e, P0, card());
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let ogre = kit::obj(&e, P1, gray_ogre());
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == P1),
    );
    let theirs = kit::cards_in_hand(&e, P1);
    e.apply(
        P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![(ogre, Defender::Player(P0))],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    kit::block(&mut e, &[(bears, ogre)]);
    kit::settle(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P1), theirs);
    assert_eq!(e.state().object(jewel).unwrap().controller, P0);
}
