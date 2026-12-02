//! `cards/creatures/lgn/wall_of_deceit.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn wall_of_deceit() -> CardIndex {
    card_index("73714a40-5e8d-4aea-87fe-5aa0db53d6ff")
}

/// Wall of Deceit ({1}{U} 0/5 Wall):
/// "Defender"
/// "{3}: Turn this creature face down."
/// "Morph {U}"
#[test]
fn wall_of_deceit_turns_face_down_to_attack_then_flips_back_for_morph_cost() {
    let mut e = lk::game(SEED, &[wall_of_deceit()], &[], &[], &[]);
    let wall = lk::obj(&e, lk::P0, wall_of_deceit());

    assert_eq!(pt(&e, wall), (0, 5));
    assert!(keywords(&e, wall).contains(KeywordSet::DEFENDER));

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    activate(&mut e, lk::P0, wall_of_deceit(), 0);
    lk::settle(&mut e);

    assert!(
        e.state()
            .object(wall)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, wall), (2, 2));
    assert!(!keywords(&e, wall).contains(KeywordSet::DEFENDER));

    let _ = lk::attack(&mut e, &[wall]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 18);

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: wall,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();

    assert!(
        !e.state()
            .object(wall)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, wall), (0, 5));
    assert!(keywords(&e, wall).contains(KeywordSet::DEFENDER));
}
