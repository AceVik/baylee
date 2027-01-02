//! Suspend's and rebound's triggered abilities use the stack from rules
//! revision 10 (CR 702.62a, 702.88a): "at the beginning of your upkeep, if
//! this card is suspended, remove a time counter from it", "when the last
//! time counter is removed from this card, if it's exiled, you may play it"
//! and "at the beginning of your next upkeep, you may cast this card from
//! exile". Everybody gets priority while one of them waits, and countering it
//! keeps the counter, or the card, where it is. Below the revision nothing
//! went on the stack.

use super::testkit::{
    Duel, card_index, cast_from_hand, in_hand, keep_mulligans, on_battlefield, pass_until,
    quiet_creature, stack_is_empty,
};
use super::*;
use crate::choice::YesNoPrompt;
use crate::object::Rider;
use crate::turn::{Phase, Step};
use crate::zone::{Zone, ZoneLocation, ZonePosition};
use baylee_cards_dsl::CounterKind;
use baylee_core::ids::{AbilityRef, CardIndex, ObjectId};
use baylee_core::preset::HouseRules;

const SEED: u64 = 0x10e8_1ed5;
const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

type Game = Engine<super::testkit::RegistryLookup>;

/// Lotus Bloom: "Suspend 3—{0}".
fn lotus_bloom() -> CardIndex {
    card_index("04cf02dc-f053-414e-87d8-1537f25bcbf4")
}

/// Ephemerate, with rebound.
fn ephemerate() -> CardIndex {
    card_index("0fd57894-b917-41c8-a394-360d1d31b236")
}

/// "Counter target activated or triggered ability."
fn stifle() -> CardIndex {
    card_index("b3b00911-ece7-4484-bc36-f211ce72b6cc")
}

fn island() -> CardIndex {
    card_index("b2c6aa39-2d2a-459c-a555-fb48ba993373")
}

fn plains() -> CardIndex {
    card_index("bc71ebf6-2056-41f7-be35-b2e5c34afa99")
}

/// Seat 0's first main phase, with an Island and a Stifle for seat 1.
fn table(revision: u16, hand: &[CardIndex]) -> Game {
    let mut engine = Duel::new(SEED, plains())
        .house_rules(HouseRules {
            rules_revision: revision,
            ..HouseRules::default()
        })
        .battlefield(0, &[plains(), quiet_creature()])
        .battlefield(1, &[island()])
        .hand(0, hand)
        .hand(1, &[stifle()])
        .start();
    keep_mulligans(&mut engine);
    pass_until(&mut engine, |e| {
        e.state().turn.active == P0
            && matches!(e.state().turn.phase, Phase::FirstMain)
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });
    engine
}

/// Seat 0's Lotus Bloom in exile with `counters` time counters.
fn suspended(revision: u16, counters: u16) -> (Game, ObjectId) {
    let mut engine = table(revision, &[lotus_bloom()]);
    let card = in_hand(&engine, P0, lotus_bloom()).expect("Lotus Bloom in hand");
    engine
        .apply(P0, PlayerAction::Suspend { card })
        .expect("Suspend 3—{0} is paid with nothing");
    engine
        .dev_state_mut(P0)
        .expect("the harness may set boards up")
        .object_mut(card)
        .expect("in exile")
        .counters
        .set(CounterKind::Time, counters);
    engine.refresh_offer();
    (engine, card)
}

fn time_counters(engine: &Game, card: ObjectId) -> u16 {
    engine
        .state()
        .object(card)
        .map_or(0, |o| o.counters.get(CounterKind::Time))
}

/// The keyword ability on top of the stack, with the card it came from.
fn keyword_on_top(engine: &Game) -> Option<(ObjectId, u32, ObjectId)> {
    let top = *engine.state().zones.list(ZoneLocation::Stack).last()?;
    let ability = engine.state().object(top)?;
    let index = ability.riders.iter().find_map(|rider| match rider {
        Rider::KeywordTrigger(index) => Some(*index),
        _ => None,
    })?;
    Some((top, index, ability.ability?.source))
}

/// Passes to seat 0's next upkeep, where `player` has priority first.
fn to_my_upkeep(engine: &mut Game) {
    let turn = engine.state().turn.number;
    pass_until(engine, |e| {
        e.state().turn.number > turn
            && e.state().turn.active == P0
            && e.state().turn.step == Step::Upkeep
    });
}

fn pass(engine: &mut Game, player: PlayerId) {
    assert!(
        matches!(engine.pending(), Pending::Priority { player: p, .. } if *p == player),
        "{player:?} has priority, not {:?}",
        engine.pending()
    );
    engine.apply(player, PlayerAction::PassPriority).unwrap();
}

/// Seat 1 counters `ability` with Stifle, and both pass it through.
fn stifle_it(engine: &mut Game, ability: ObjectId) {
    pass(engine, P0);
    cast_from_hand(engine, P1, stifle());
    engine
        .apply(
            P1,
            PlayerAction::ChooseTargets {
                objects: vec![ability],
                players: vec![],
            },
        )
        .expect("the ability is a legal target");
    for _ in 0..12 {
        if stack_is_empty(engine) {
            return;
        }
        match engine.pending().clone() {
            Pending::Priority { player, legal } => {
                let paying = !engine
                    .state()
                    .zones
                    .list(ZoneLocation::Stack)
                    .iter()
                    .any(|id| *id == ability)
                    || legal.mana_abilities.is_empty()
                    || player == P0;
                let action = if paying {
                    PlayerAction::PassPriority
                } else {
                    PlayerAction::ActivateManaAbility {
                        source: legal.mana_abilities[0],
                    }
                };
                engine.apply(player, action).unwrap();
            }
            other => panic!("nothing else is asked: {other:?}"),
        }
    }
    panic!("the stack did not empty")
}

/// The counter goes as an ability of the card resolves, after both players
/// had priority over it.
#[test]
fn the_countdown_is_an_ability_on_the_stack() {
    let (mut engine, card) = suspended(10, 3);
    to_my_upkeep(&mut engine);
    let (_, index, source) = keyword_on_top(&engine).expect("the countdown waits on the stack");
    assert_eq!((index, source), (AbilityRef::SUSPEND_COUNTDOWN, card));
    assert_eq!(time_counters(&engine, card), 3, "nothing has resolved yet");
    pass(&mut engine, P0);
    assert_eq!(time_counters(&engine, card), 3, "seat 1 may respond");
    pass(&mut engine, P1);
    assert!(stack_is_empty(&engine));
    assert_eq!(time_counters(&engine, card), 2);
}

/// `COMPAT(rules_revision 10)`: the counter was gone before anybody had
/// priority, and the stack was empty.
#[test]
fn below_revision_10_the_countdown_skips_the_stack() {
    let (mut engine, card) = suspended(9, 3);
    to_my_upkeep(&mut engine);
    assert!(stack_is_empty(&engine));
    assert_eq!(time_counters(&engine, card), 2);
}

#[test]
fn a_countered_countdown_keeps_the_counter() {
    let (mut engine, card) = suspended(10, 2);
    to_my_upkeep(&mut engine);
    let (ability, ..) = keyword_on_top(&engine).expect("the countdown waits on the stack");
    stifle_it(&mut engine, ability);
    assert_eq!(time_counters(&engine, card), 2);
    assert_eq!(engine.state().turn.step, Step::Upkeep);
}

/// The last counter's removal is a second ability, and the card is offered as
/// that one resolves.
#[test]
fn the_cast_is_an_ability_of_its_own() {
    let (mut engine, card) = suspended(10, 1);
    to_my_upkeep(&mut engine);
    pass(&mut engine, P0);
    pass(&mut engine, P1);
    assert_eq!(time_counters(&engine, card), 0);
    let (_, index, source) = keyword_on_top(&engine).expect("the cast waits on the stack");
    assert_eq!((index, source), (AbilityRef::SUSPEND_CAST, card));
    pass(&mut engine, P0);
    pass(&mut engine, P1);
    assert!(
        matches!(
            engine.pending(),
            Pending::YesNo { player: P0, prompt: YesNoPrompt::CastWithoutPaying { card: c }, .. }
                if *c == card
        ),
        "its owner is asked as it resolves: {:?}",
        engine.pending()
    );
    engine.apply(P0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, P0, lotus_bloom()).is_some());
}

/// Countered, the second ability leaves the card in exile with no counter,
/// and no later upkeep finds it suspended (CR 702.62b).
#[test]
fn a_countered_cast_leaves_the_card_in_exile() {
    let (mut engine, card) = suspended(10, 1);
    to_my_upkeep(&mut engine);
    pass(&mut engine, P0);
    pass(&mut engine, P1);
    let (ability, index, _) = keyword_on_top(&engine).expect("the cast waits on the stack");
    assert_eq!(index, AbilityRef::SUSPEND_CAST);
    stifle_it(&mut engine, ability);
    assert_eq!(engine.state().object(card).unwrap().zone, Zone::Exile);
    to_my_upkeep(&mut engine);
    assert!(stack_is_empty(&engine));
}

/// The ability is about the card that was suspended: one that left exile in
/// response and was suspended again is a new object (CR 400.7).
#[test]
fn a_card_suspended_anew_in_response_keeps_its_counters() {
    let (mut engine, card) = suspended(10, 2);
    to_my_upkeep(&mut engine);
    keyword_on_top(&engine).expect("the countdown waits on the stack");
    let state = engine.dev_state_mut(P0).expect("the harness may");
    for to in [ZoneLocation::Hand(P0), ZoneLocation::Exile(P0)] {
        state
            .move_object(card, to, ZonePosition::Top, crate::event::Cause::Effect)
            .expect("it moves");
    }
    state
        .object_mut(card)
        .expect("in exile")
        .counters
        .set(CounterKind::Time, 2);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(time_counters(&engine, card), 2);
}

/// Each of two suspended cards has its own ability, and its owner orders them
/// (CR 603.3b).
#[test]
fn two_countdowns_are_ordered_by_their_owner() {
    let mut engine = {
        let mut engine = Duel::new(SEED, plains())
            .house_rules(HouseRules {
                rules_revision: 10,
                order_triggers: true,
                ..HouseRules::default()
            })
            .hand(0, &[lotus_bloom(), ephemerate()])
            .start();
        keep_mulligans(&mut engine);
        engine
    };
    for (card, counters) in [(lotus_bloom(), 1), (ephemerate(), 1)] {
        let id = in_hand(&engine, P0, card).expect("in hand");
        let state = engine.dev_state_mut(P0).expect("the harness may");
        state
            .move_object(
                id,
                ZoneLocation::Exile(P0),
                ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .expect("it is exiled");
        let object = state.object_mut(id).expect("in exile");
        object.counters.set(CounterKind::Time, counters);
        object.riders.push(Rider::Suspend);
    }
    engine.refresh_offer();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Arrange { .. })
    });
    let rows = engine.queued_triggers();
    assert_eq!(rows.len(), 2);
    assert!(
        rows.iter()
            .all(|row| row.loc.index == AbilityRef::SUSPEND_COUNTDOWN),
        "each row says which ability it is"
    );
}

/// Seat 0's Ephemerate, cast and exiled with rebound at `revision`.
fn rebounding(revision: u16) -> (Game, ObjectId) {
    let mut engine = table(revision, &[ephemerate()]);
    let creature = on_battlefield(&engine, P0, quiet_creature()).expect("seat 0's creature");
    cast_from_hand(&mut engine, P0, ephemerate());
    engine
        .apply(
            P0,
            PlayerAction::ChooseTargets {
                objects: vec![creature],
                players: vec![],
            },
        )
        .expect("the creature is targeted");
    pass_until(&mut engine, stack_is_empty);
    let card = engine.state().zones.list(ZoneLocation::Exile(P0))[0];
    (engine, card)
}

#[test]
fn rebound_is_an_ability_on_the_stack() {
    let (mut engine, card) = rebounding(10);
    to_my_upkeep(&mut engine);
    let (_, index, source) = keyword_on_top(&engine).expect("rebound waits on the stack");
    assert_eq!((index, source), (AbilityRef::REBOUND, card));
    pass(&mut engine, P0);
    pass(&mut engine, P1);
    assert!(
        matches!(
            engine.pending(),
            Pending::YesNo { player: P0, prompt: YesNoPrompt::CastWithoutPaying { card: c }, .. }
                if *c == card
        ),
        "its owner is asked as it resolves: {:?}",
        engine.pending()
    );
}

#[test]
fn a_countered_rebound_leaves_the_card_in_exile() {
    let (mut engine, card) = rebounding(10);
    to_my_upkeep(&mut engine);
    let (ability, ..) = keyword_on_top(&engine).expect("rebound waits on the stack");
    stifle_it(&mut engine, ability);
    assert_eq!(engine.state().object(card).unwrap().zone, Zone::Exile);
    to_my_upkeep(&mut engine);
    assert!(stack_is_empty(&engine), "its one chance is over");
}

/// `COMPAT(rules_revision 10)`: the cast was asked about as the upkeep began,
/// before anybody had priority.
#[test]
fn below_revision_10_rebound_skips_the_stack() {
    let (mut engine, card) = rebounding(9);
    let turn = engine.state().turn.number;
    while !matches!(engine.pending(), Pending::YesNo { .. }) {
        match engine.pending().clone() {
            Pending::Priority { player, .. } => {
                assert!(
                    engine.state().turn.number < turn + 2
                        || engine.state().turn.step != Step::Upkeep
                );
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseAttackers { player, .. } => engine
                .apply(player, PlayerAction::DeclareAttackers { attackers: vec![] })
                .unwrap(),
            Pending::ChooseBlockers { player, .. } => engine
                .apply(player, PlayerAction::DeclareBlockers { blockers: vec![] })
                .unwrap(),
            other => panic!("nothing else is asked: {other:?}"),
        }
    }
    assert!(stack_is_empty(&engine));
    assert!(matches!(
        engine.pending(),
        Pending::YesNo { prompt: YesNoPrompt::CastWithoutPaying { card: c }, .. } if *c == card
    ));
}
