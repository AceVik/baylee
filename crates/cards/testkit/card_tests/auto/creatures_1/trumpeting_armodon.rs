use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::{GRIZZLY_BEARS, JUMP, WALL_OF_STONE};

#[test]
fn trumpeting_armodon_requires_its_target_to_block_it_this_turn() {
    let armodon = card_index("7fc3c2a5-2754-4237-8a37-cb3166c20c3c");
    let (p0, p1) = (lk::P0, lk::P1);
    let mut engine = lk::game(SEED, &[armodon, GRIZZLY_BEARS], &[WALL_OF_STONE], &[], &[]);
    let elephant = lk::obj(&engine, p0, armodon);
    let other_attacker = lk::obj(&engine, p0, GRIZZLY_BEARS);
    let wall = lk::obj(&engine, p1, WALL_OF_STONE);
    lk::float(
        &mut engine,
        p0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    lk::use_ability(&mut engine, p0, armodon, 0, &[wall], &[]);

    let offer = lk::attack(&mut engine, &[elephant, other_attacker]);
    assert!(lk::may_block(&offer, wall, elephant));
    assert!(lk::may_block(&offer, wall, other_attacker));
    assert!(
        engine
            .apply(
                p1,
                PlayerAction::DeclareBlockers {
                    blockers: vec![(wall, other_attacker)]
                }
            )
            .is_err()
    );
    lk::block(&mut engine, &[(wall, elephant)]);
    lk::through_combat(&mut engine);

    reach_their_main_phase(&mut engine, p1);
    reach_their_main_phase(&mut engine, p0);
    lk::attack(&mut engine, &[elephant, other_attacker]);
    lk::block(&mut engine, &[(wall, other_attacker)]);
    lk::through_combat(&mut engine);
}

#[test]
fn trumpeting_armodon_does_not_require_a_block_that_is_illegal() {
    let armodon = card_index("7fc3c2a5-2754-4237-8a37-cb3166c20c3c");
    let (p0, p1) = (lk::P0, lk::P1);
    let mut engine = lk::game(
        SEED,
        &[armodon, GRIZZLY_BEARS],
        &[WALL_OF_STONE],
        &[JUMP],
        &[],
    );
    let elephant = lk::obj(&engine, p0, armodon);
    let other_attacker = lk::obj(&engine, p0, GRIZZLY_BEARS);
    let wall = lk::obj(&engine, p1, WALL_OF_STONE);
    lk::float(
        &mut engine,
        p0,
        &[
            (ManaColor::Green, 1),
            (ManaColor::Blue, 1),
            (ManaColor::Colorless, 1),
        ],
    );
    lk::use_ability(&mut engine, p0, armodon, 0, &[wall], &[]);
    lk::cast_at(&mut engine, p0, JUMP, &[elephant], &[]);

    let offer = lk::attack(&mut engine, &[elephant, other_attacker]);
    assert!(!lk::may_block(&offer, wall, elephant));
    assert!(lk::may_block(&offer, wall, other_attacker));
    lk::block(&mut engine, &[(wall, other_attacker)]);
    lk::through_combat(&mut engine);
    assert_eq!(lk::life(&engine, p1), 17);
}
