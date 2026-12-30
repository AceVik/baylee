use super::super::theirs;
use super::{Game, game, p};
use crate::choice::{DEPLOY_CREATURE, Pending, PlayerAction};
use crate::engine::testkit::{pass_until, reach_main_phase};
use crate::object::Status;
use baylee_core::generated::index::GRIZZLY_BEARS;
use baylee_core::ids::{Defender, ObjectId};

#[test]
fn cr809_only_the_two_borders_can_attack_at_first() {
    let mut g = game(&[GRIZZLY_BEARS]);
    for (i, foe) in [(0, 5), (2, 3), (3, 2), (5, 0)] {
        assert_eq!(
            crate::combat::defender_options(&g.state, p(i)),
            [Defender::Player(p(foe))]
        );
    }
    for i in [1, 4] {
        assert!(crate::combat::defender_options(&g.state, p(i)).is_empty());
    }
    g.apply(p(2), PlayerAction::Concede).unwrap();
    // The emperor could already reach 3. General 3 could not reach 1.
    assert_eq!(
        crate::combat::defender_options(&g.state, p(1)),
        [Defender::Player(p(3))]
    );
    assert!(crate::combat::defender_options(&g.state, p(3)).is_empty());
}

#[test]
fn cr506_choose_just_one_defending_player_before_combat_priority() {
    let mut g = game(&[GRIZZLY_BEARS]);
    g.apply(p(0), PlayerAction::Concede).unwrap();
    g.apply(p(2), PlayerAction::Concede).unwrap();
    pass_until(&mut g, |g| {
        matches!(g.pending(), Pending::ChoosePlayer { .. })
    });
    assert!(
        matches!(g.pending(), Pending::ChoosePlayer { options, .. } if options == &[p(3), p(5)])
    );
    assert!(g.apply(p(1), PlayerAction::ChoosePlayer(p(4))).is_err());
    g.apply(p(1), PlayerAction::ChoosePlayer(p(5))).unwrap();
    assert_eq!(g.state.selected_defender(), Some(p(5)));
    pass_until(&mut g, |g| {
        matches!(g.pending(), Pending::ChooseAttackers { .. })
    });
    let bear = theirs(&g, p(1), GRIZZLY_BEARS);
    let attack = |n| PlayerAction::DeclareAttackers {
        attackers: vec![(bear, Defender::Player(p(n)))],
    };
    assert!(g.apply(p(1), attack(3)).is_err());
    g.apply(p(1), attack(5)).unwrap();
    pass_until(&mut g, |g| {
        matches!(g.pending(), Pending::ChooseBlockers { .. })
    });
    assert_eq!(g.pending().asked(), Some(p(5)));
}

pub(super) fn deploy(g: &mut Game) -> ObjectId {
    let source = theirs(g, p(1), GRIZZLY_BEARS);
    let activate = PlayerAction::ActivateAbility {
        source,
        ability_index: DEPLOY_CREATURE,
    };
    assert!(g.apply(p(1), activate.clone()).is_err());
    reach_main_phase(g, p(1));
    assert!(
        matches!(g.pending(), Pending::Priority { legal, .. } if legal.abilities.contains(&(source, DEPLOY_CREATURE)))
    );
    g.apply(p(1), activate).unwrap();
    assert!(
        matches!(g.pending(), Pending::ChooseTargets { player_options, .. } if player_options == &[p(0), p(2)])
    );
    let target = |seat| PlayerAction::ChooseTargets {
        objects: vec![],
        players: vec![p(seat)],
    };
    for bad in [1, 3, 4] {
        assert!(g.apply(p(1), target(bad)).is_err());
    }
    g.apply(p(1), target(0)).unwrap();
    let obj = g.state.object(source).unwrap();
    assert_eq!(obj.controller, p(1));
    assert!(obj.status.contains(Status::TAPPED));
    assert!(!g.state.zones.stack_is_empty());
    source
}

#[test]
fn cr804_no_deployment_after_both_teammates_leave() {
    let mut g = game(&[GRIZZLY_BEARS]);
    let source = theirs(&g, p(1), GRIZZLY_BEARS);
    for seat in [0, 2] {
        g.apply(p(seat), PlayerAction::Concede).unwrap();
    }
    reach_main_phase(&mut g, p(1));
    assert!(
        matches!(g.pending(), Pending::Priority { legal, .. } if !legal.abilities.contains(&(source, DEPLOY_CREATURE)))
    );
    assert!(
        g.apply(
            p(1),
            PlayerAction::ActivateAbility {
                source,
                ability_index: DEPLOY_CREATURE
            }
        )
        .is_err()
    );
    assert!(
        !g.state
            .object(source)
            .unwrap()
            .status
            .contains(Status::TAPPED)
    );
}

#[test]
fn cr804_tap_target_and_transfer_control_through_the_stack() {
    let mut g = game(&[GRIZZLY_BEARS]);
    let source = deploy(&mut g);
    pass_until(&mut g, |g| g.state.zones.stack_is_empty());
    let obj = g.state.object(source).unwrap();
    assert_eq!(
        (obj.owner, obj.base_controller, obj.controller),
        (p(1), p(1), p(0))
    );
    assert!(obj.status.contains(Status::TAPPED));
    g.apply(p(0), PlayerAction::Concede).unwrap();
    assert_eq!(g.state.object(source).unwrap().controller, p(1));
}

#[test]
fn cr804_departed_target_does_not_get_the_creature() {
    let mut g = game(&[GRIZZLY_BEARS]);
    let source = deploy(&mut g);
    g.apply(p(0), PlayerAction::Concede).unwrap();
    pass_until(&mut g, |g| g.state.zones.stack_is_empty());
    assert_eq!(g.state.object(source).unwrap().controller, p(1));
}
