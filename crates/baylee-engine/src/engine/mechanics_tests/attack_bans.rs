//! "That player can't attack you or permanents you control during their next
//! turn" (`Effect::CantAttackPlayer`).

use super::*;
use crate::combat::{AttackRules, defender_options};
use baylee_cards_dsl::{CounterKind, Duration, PlayerRel};
use baylee_core::ids::Defender;

const HERALD: u32 = 99_770;
const BEAR: u32 = 99_771;
const WALKER: u32 = 99_772;

const fn banned(who: PlayerRel, permanents: bool, duration: Duration) -> Effect {
    let player = match who {
        PlayerRel::You => PlayerRel::Opponent,
        _ => PlayerRel::You,
    };
    Effect::CantAttackPlayer {
        who,
        player,
        permanents,
        duration,
    }
}
const NEXT_TURN: Duration = Duration::UntilEndOfYourNextTurn;
static HERALDS: &[AbilityDef] = &[
    free(&[banned(PlayerRel::Opponent, true, NEXT_TURN)], None),
    free(&[banned(PlayerRel::Opponent, false, NEXT_TURN)], None),
    free(
        &[banned(PlayerRel::You, false, Duration::UntilEndOfTurn)],
        None,
    ),
];
const AND_PERMANENTS: u32 = 0;
const ONLY_ME: u32 = 1;
const MYSELF_THIS_TURN: u32 = 2;

/// The Herald and a planeswalker of mine, a Bear of each player's.
fn board() -> Bench {
    let none = KeywordSet::EMPTY;
    let mut walker = face("Walker", "{3}", TypeSet::PLANESWALKER);
    walker.loyalty = Some(4);
    let mut engine = bench(
        770,
        vec![
            card(
                HERALD,
                face("Herald", "{0}", TypeSet::ARTIFACT),
                none,
                HERALDS,
            ),
            card(BEAR, creature_face("Bear", "{0}", 2, 2), none, &[]),
            card(WALKER, walker, none, &[]),
        ],
        [
            Seat::with(&[HERALD, BEAR]).holding(&[WALKER]),
            Seat::with(&[BEAR]).holding(&[BEAR]),
        ],
    );
    let walker = the(&engine, ZoneLocation::Hand(me()), WALKER);
    engine
        .state
        .move_object(
            walker,
            ZoneLocation::Battlefield,
            crate::zone::ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .expect("the Walker enters");
    // It was not cast, so nothing gave it its loyalty.
    let walker = engine.state.object_mut(walker).expect("in play");
    walker.counters.add(CounterKind::Loyalty, 4);
    to_main(&mut engine, me());
    engine
}

/// Whom `attacker` may attack: the other player, and a planeswalker.
fn may_attack(engine: &Bench, attacker: ObjectId) -> (bool, bool) {
    let state = engine.state();
    let controller = state.object(attacker).expect("in play").controller;
    let legal =
        AttackRules::new(state).defenders_for(attacker, &defender_options(state, controller));
    (
        legal.iter().any(|d| matches!(d, Defender::Player(_))),
        legal.iter().any(|d| matches!(d, Defender::Planeswalker(_))),
    )
}

fn bear_of(engine: &Bench, seat: PlayerId) -> ObjectId {
    objects(engine, ZoneLocation::Battlefield, BEAR)
        .into_iter()
        .find(|id| {
            engine
                .state()
                .object(*id)
                .is_some_and(|o| o.controller == seat)
        })
        .expect("a Bear")
}

fn ban(engine: &mut Bench, ability: u32) {
    let herald = the(engine, ZoneLocation::Battlefield, HERALD);
    activate(engine, me(), herald, ability);
    settle(engine, me());
}

/// The whole of their next turn and nothing else, whether the planeswalker
/// is meant or not.
#[test]
fn an_opponent_leaves_me_alone_for_a_turn() {
    for (ability, walker_too) in [(AND_PERMANENTS, true), (ONLY_ME, false)] {
        let mut engine = board();
        let bear = bear_of(&engine, them());
        ban(&mut engine, ability);
        assert_eq!(may_attack(&engine, bear), (true, true), "not their turn");
        to_main(&mut engine, them());
        assert_eq!(may_attack(&engine, bear), (false, !walker_too));
        to_main(&mut engine, me());
        to_main(&mut engine, them());
        assert_eq!(may_attack(&engine, bear), (true, true), "a turn later");
    }
}

/// A rule for the player: what comes under their control later is held by it
/// (CR 611.2c).
#[test]
fn a_creature_that_comes_later_is_held_too() {
    let mut engine = board();
    ban(&mut engine, AND_PERMANENTS);
    to_main(&mut engine, them());
    let late = the(&engine, ZoneLocation::Hand(them()), BEAR);
    engine
        .state
        .move_object(
            late,
            ZoneLocation::Battlefield,
            crate::zone::ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .expect("a second Bear");
    assert_eq!(may_attack(&engine, late), (false, false));
}

/// "You can't attack that player this turn."
#[test]
fn i_leave_an_opponent_alone_this_turn() {
    let mut engine = board();
    let (mine, theirs) = (bear_of(&engine, me()), bear_of(&engine, them()));
    assert_eq!(may_attack(&engine, mine), (true, false));
    ban(&mut engine, MYSELF_THIS_TURN);
    assert_eq!(may_attack(&engine, mine), (false, false));
    to_main(&mut engine, them());
    assert_eq!(may_attack(&engine, theirs), (true, true));
    to_main(&mut engine, me());
    assert_eq!(may_attack(&engine, mine), (true, false));
}
