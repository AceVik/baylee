//! Ending a turn or a combat phase, instructions to another player, and a
//! named permanent that connives, as the house AI values them.

use super::*;
use crate::worth::{Aim, Origin};
use baylee_cards_dsl::{Amount, Effect, Filter, PlayerRel, TargetSpec};

const ME: PlayerId = PlayerId::new(0);
const THEM: PlayerId = PlayerId::new(1);

fn worth(v: &PlayerView, effect: Effect, aim: Aim) -> Option<i64> {
    let origin = Origin {
        id: obj(90),
        object: None,
    };
    agent().effects_worth(v, origin, &[effect], aim, 0)
}

/// `attacker` swings with a 5/5 at the other seat, unblocked.
fn attack_by(attacker: PlayerId) -> PlayerView {
    let mut v = view(0, &[20, 20], vec![permanent(obj(1), attacker, 5)]);
    v.active = attacker;
    v.phase = baylee_view::Phase::Combat;
    v.step = baylee_view::Step::DeclareBlockers;
    v.combat.attackers = vec![baylee_view::AttackerView {
        creature: obj(1),
        defending: Defender::Player(if attacker == ME { THEM } else { ME }),
        blocked: false,
    }];
    v
}

#[test]
fn ending_combat_or_the_turn_is_good_for_the_side_that_is_attacked() {
    for effect in [Effect::EndCombatPhase, Effect::EndTheTurn] {
        assert!(worth(&attack_by(THEM), effect, Aim::Source).is_some_and(|n| n > 0));
        assert!(worth(&attack_by(ME), effect, Aim::Source).is_some_and(|n| n < 0));
    }
    let mut main = attack_by(THEM);
    main.phase = baylee_view::Phase::SecondMain;
    main.combat.attackers.clear();
    assert_eq!(worth(&main, Effect::EndCombatPhase, Aim::Source), Some(0));
}

#[test]
fn what_another_player_is_told_to_do_counts_against_an_enemy() {
    static GAIN: &[Effect] = &[Effect::gain_life(4)];
    let v = view(0, &[20, 20], vec![permanent(obj(1), THEM, 3)]);
    let told = |who| Effect::AsPlayer { who, effects: GAIN };
    let mine = worth(&v, told(PlayerRel::You), Aim::Source).expect("a value");
    assert!(mine > 0);
    assert_eq!(
        worth(&v, told(PlayerRel::ControllerOfTarget), Aim::Object(obj(1))),
        Some(-mine)
    );
    let connives = Effect::ConniveObject {
        target: TargetSpec::EventObject,
        amount: Amount::Fixed(1),
    };
    assert!(worth(&v, connives, Aim::Source).is_some_and(|n| n > 0));
}

#[test]
fn permanents_going_home_are_worth_what_changes_hands() {
    static NONTOKEN: Filter = Filter::Not(&Filter::IsToken);
    let mut stolen = permanent(obj(1), THEM, 4);
    stolen.owner = ME;
    // Whether it is a token is read from its public identity, which a
    // permanent without a card or a token does not show.
    let anonymous = view(0, &[20, 20], vec![stolen.clone()]);
    let home = Effect::PermanentsToOwners { filter: &NONTOKEN };
    assert_eq!(worth(&anonymous, home, Aim::Source), None);
    stolen.card = Some(hand_card(1, "Grizzly Bears").card);
    let v = view(
        0,
        &[20, 20],
        vec![stolen.clone(), permanent(obj(2), THEM, 9)],
    );
    assert!(worth(&v, home, Aim::Source).is_some_and(|n| n > 0));
    stolen.owner = THEM;
    stolen.controller = ME;
    let v = view(0, &[20, 20], vec![stolen]);
    assert!(worth(&v, home, Aim::Source).is_some_and(|n| n < 0));
}
