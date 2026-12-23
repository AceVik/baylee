//! Gideon Jura: the target opponent's creatures attack him on their next
//! turn, also one that came after the ability; -2 destroys a tapped creature;
//! 0 makes him a 6/6 nothing hurts.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7340dbcb-4b26-4038-be8c-a89e76294221")
}

/// A Raging Goblin cast on that very turn has to attack Gideon beside the
/// Giant: who is meant is asked as the attackers are declared.
#[test]
fn every_creature_of_that_turn_attacks_gideon() {
    let theirs = [index::RAGING_GOBLIN];
    let mut e = kit::game_now(SEED, &[card()], &[index::HILL_GIANT], &[], &theirs);
    let gideon = kit::obj(&e, P0, card());
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::use_ability(&mut e, P0, card(), 0, &[], &[P1]);
    assert_eq!(counters_on(&e, gideon, CounterKind::Loyalty), 8);
    kit::next_main(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P1, index::RAGING_GOBLIN, &[], &[]);
    let goblin = kit::obj(&e, P1, index::RAGING_GOBLIN);
    kit::attackers_offered(&mut e);
    let to = |who: ObjectId, what: Defender| (who, what);
    let face = Defender::Player(P0);
    let him = Defender::Planeswalker(gideon);
    for wrong in [
        vec![],
        vec![to(giant, him)],
        vec![to(giant, him), to(goblin, face)],
    ] {
        assert!(
            e.apply(
                P1,
                PlayerAction::DeclareAttackers {
                    attackers: wrong.clone()
                }
            )
            .is_err(),
            "{wrong:?} leaves a requirement out"
        );
    }
    e.apply(
        P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![to(giant, him), to(goblin, him)],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(counters_on(&e, gideon, CounterKind::Loyalty), 4);
}

/// The turn after that one asks for nothing.
#[test]
fn the_requirement_is_over_after_that_turn() {
    let theirs = [index::RAGING_GOBLIN];
    let mut e = kit::game_now(SEED, &[card()], &[index::WALL_OF_STONE], &[], &theirs);
    kit::use_ability(&mut e, P0, card(), 0, &[], &[P1]);
    kit::next_main(&mut e, P1);
    pass_until(&mut e, |e| e.state().turn.phase == Phase::SecondMain);
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P1, index::RAGING_GOBLIN, &[], &[]);
    kit::next_main(&mut e, P0);
    kit::next_main(&mut e, P1);
    kit::attackers_offered(&mut e);
    e.apply(P1, PlayerAction::DeclareAttackers { attackers: vec![] })
        .unwrap();
}

#[test]
fn zero_makes_him_a_creature_nothing_hurts() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[index::SHOCK]);
    let gideon = kit::obj(&e, P0, card());
    kit::use_ability(&mut e, P0, card(), 2, &[], &[]);
    assert_eq!(pt(&e, gideon), (6, 6));
    kit::pass_once(&mut e);
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P1, index::SHOCK, &[gideon], &[]);
    assert_eq!(kit::damage_on(&e, gideon), 0);
    assert_eq!(counters_on(&e, gideon, CounterKind::Loyalty), 6);
}

#[test]
fn minus_two_wants_a_tapped_creature() {
    let mut e = kit::game_now(
        SEED,
        &[card(), index::ICY_MANIPULATOR],
        &[index::HILL_GIANT],
        &[],
        &[],
    );
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    assert!(!kit::offered(&e, card(), P0, 1), "nothing is tapped");
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 1)]);
    kit::use_ability(&mut e, P0, index::ICY_MANIPULATOR, 0, &[giant], &[]);
    kit::use_ability(&mut e, P0, card(), 1, &[giant], &[]);
    assert_eq!(kit::zone_of(&e, giant), Zone::Graveyard);
}
