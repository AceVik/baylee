//! `cards/creatures/promo_w3/putrid_raptor.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn putrid_raptor() -> CardIndex {
    card_index("31b43ad8-a20b-4948-bfd2-56d7fe1a78f0")
}

/// Putrid Raptor ({4}{B}{B} 4/4 Zombie Dinosaur Beast):
/// "Morph—Discard a Zombie card."
#[test]
fn putrid_raptor_turns_face_up_by_discarding_a_zombie_card() {
    // Without a Zombie in hand, cannot turn face up.
    let mut e_no_zombie = lk::game(SEED, &[], &[], &[putrid_raptor(), grizzly_bears()], &[]);
    lk::float(&mut e_no_zombie, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e_no_zombie, lk::P0, putrid_raptor());
    if matches!(e_no_zombie.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e_no_zombie, CastModeKind::Disguise);
        e_no_zombie
            .apply(lk::P0, PlayerAction::ChooseMode(slot))
            .unwrap();
    }
    lk::settle(&mut e_no_zombie);
    assert!(
        !lk::offered(
            &e_no_zombie,
            putrid_raptor(),
            lk::P0,
            baylee_engine::choice::TURN_FACE_UP
        ),
        "non-Zombie card in hand does not satisfy Morph—Discard a Zombie card"
    );

    // With Scathe Zombies in hand, discarding it turns Putrid Raptor face up as 4/4.
    let mut e = lk::game(SEED, &[], &[], &[putrid_raptor(), scathe_zombies()], &[]);
    let zombie = in_hand(&e, lk::P0, scathe_zombies()).unwrap();
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, putrid_raptor());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let raptor = lk::obj(&e, lk::P0, putrid_raptor());
    assert!(
        e.state()
            .object(raptor)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, raptor), (2, 2));

    assert!(lk::offered(
        &e,
        putrid_raptor(),
        lk::P0,
        baylee_engine::choice::TURN_FACE_UP
    ));
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: raptor,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        panic!("expected Zombie discard prompt, got {:?}", e.pending());
    };
    assert!(options.contains(&zombie));
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![zombie],
        },
    )
    .unwrap();

    assert_eq!(lk::zone_of(&e, zombie), Zone::Graveyard);
    assert!(
        !e.state()
            .object(raptor)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, raptor), (4, 4));
}
