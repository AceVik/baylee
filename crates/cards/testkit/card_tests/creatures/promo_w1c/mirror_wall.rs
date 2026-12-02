//! `cards/creatures/jud/mirror_wall.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn mirror_wall() -> CardIndex {
    card_index("c4ab446a-97e4-46a5-89a8-180a0bf3447c")
}

/// Mirror Wall ({3}{U} 3/4 Wall):
/// "Defender"
/// "{W}: This creature can attack this turn as though it didn't have defender."
#[test]
fn mirror_wall_cannot_attack_unless_activated_for_this_turn_only() {
    let mut e = lk::game(SEED, &[mirror_wall()], &[], &[], &[]);
    let wall = lk::obj(&e, lk::P0, mirror_wall());

    assert_eq!(pt(&e, wall), (3, 4));
    assert!(keywords(&e, wall).contains(KeywordSet::DEFENDER));
    assert!(!lk::offered(&e, mirror_wall(), lk::P0, 0));

    let offered = lk::attackers_offered(&mut e);
    assert!(!offered.contains(&wall));
    e.apply(lk::P0, PlayerAction::DeclareAttackers { attackers: vec![] })
        .unwrap();
    lk::through_combat(&mut e);

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);

    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    assert!(lk::offered(&e, mirror_wall(), lk::P0, 0));
    activate(&mut e, lk::P0, mirror_wall(), 0);
    lk::settle(&mut e);

    let _ = lk::attack(&mut e, &[wall]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 17);

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);

    let next_offered = lk::attackers_offered(&mut e);
    assert!(
        !next_offered.contains(&wall),
        "permission to attack expires at end of turn"
    );
    e.apply(lk::P0, PlayerAction::DeclareAttackers { attackers: vec![] })
        .unwrap();
    lk::through_combat(&mut e);
}
