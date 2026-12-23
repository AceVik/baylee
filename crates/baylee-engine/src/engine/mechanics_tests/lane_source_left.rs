//! A permanent that left the battlefield and came back is a new object
//! (CR 400.7). An ability of the old one that says "until this leaves", "for
//! as long as you control this" or "if this is on the battlefield" does
//! nothing for it, however the old one went: while the ability or a copy of
//! it waited on the stack, before a trigger got there, or before a delayed
//! trigger was due.
//!
//! Every case is played with a source that never left too, and at revision 5,
//! where an instruction inside the ability took the new object for the old one
//! and goes on doing so.

use super::*;
use crate::zone::{Zone, ZoneLocation};
use baylee_cards_dsl::prelude::triggered;
use baylee_cards_dsl::{
    Amount, ChooseMove, ChooseZone, Condition, DelayedStep, DelayedTriggerWhen, Duration,
    ExileUntil, Filter, PlayerRel, TargetReq, TargetSpec, Trigger, TriggerRemember, ZoneRef,
};
use baylee_core::preset::RULES_REVISION;

const DRIVER: u32 = 99_640;
const ASKER: u32 = 99_641;
const BODY: u32 = 99_642;

const CREATURE: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
const THEIRS: TargetSpec = TargetSpec::Object(&Filter::OPPONENT_CREATURE);
const HERE: Condition = Condition::SourceInZone(ZoneRef::Battlefield);
const GAIN: Effect = Effect::gain_life(5);
const LOSE: Effect = Effect::LoseLife {
    amount: Amount::Fixed(1),
    target: PlayerRel::You,
};

/// Every asking ability of this file triggers on a loss of life.
const LOSS: Trigger = Trigger::LosesLife(PlayerRel::You);

const LOSES: u32 = 0;
const BLINKS: u32 = 1;
const LOSES_THEN_BLINKS: u32 = 2;
const COPIES: u32 = 3;
static DRIVES: &[AbilityDef] = &[
    free(&[LOSE], None),
    free(
        &[Effect::blink_to_owner(CREATURE)],
        Some(TargetReq::one(CREATURE)),
    ),
    free(
        &[LOSE, Effect::blink_to_owner(CREATURE)],
        Some(TargetReq::one(CREATURE)),
    ),
    free(
        &[Effect::CopyTargetAbility],
        Some(TargetReq::one(TargetSpec::AbilityOnStack(&Filter::Any))),
    ),
];

/// How the source of a trigger goes before the trigger resolves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Goes {
    /// It stays.
    Never,
    /// While the trigger waits on the stack.
    Waiting,
    /// After it triggered, before it is on the stack.
    Before,
}

const WAYS: [Goes; 3] = [Goes::Never, Goes::Waiting, Goes::Before];

fn table(revision: u16, seed: u64, asks: &'static [AbilityDef]) -> Bench {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let mut engine = bench_at(
        revision,
        seed,
        vec![
            plain(
                DRIVER,
                face("Left Driver", "{0}", TypeSet::ARTIFACT),
                DRIVES,
            ),
            plain(ASKER, creature_face("Left Asker", "{0}", 2, 2), asks),
            plain(BODY, creature_face("Left Body", "{0}", 3, 3), &[]),
        ],
        [
            Seat::with(&[DRIVER, ASKER]),
            Seat::with(&[BODY]).holding(&[BODY]),
        ],
    );
    to_main(&mut engine, me());
    engine
}

fn aim(engine: &mut Bench, objects: Vec<ObjectId>, players: Vec<PlayerId>) {
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(me(), PlayerAction::ChooseTargets { objects, players })
        .expect("a target it offers");
}

fn drive(engine: &mut Bench, ability: u32, target: Option<ObjectId>) {
    let driver = the(engine, ZoneLocation::Battlefield, DRIVER);
    activate(engine, me(), driver, ability);
    if let Some(target) = target {
        aim(engine, vec![target], vec![]);
    }
}

fn blink(engine: &mut Bench) {
    let asker = the(engine, ZoneLocation::Battlefield, ASKER);
    drive(engine, BLINKS, Some(asker));
}

/// Passes until `n` objects are left on the stack and I hold priority.
fn down_to(engine: &mut Bench, n: usize) {
    walk_until(engine, |e| {
        e.state().zones.list(ZoneLocation::Stack).len() == n
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
    });
}

/// The asker triggers, its source gone before the trigger is on the stack if
/// `goes` says so, and the trigger waits there alone, aimed at `target` if it
/// asks for one.
fn trigger(engine: &mut Bench, goes: Goes, target: Option<ObjectId>) -> ObjectId {
    let asker = the(engine, ZoneLocation::Battlefield, ASKER);
    if goes == Goes::Before {
        drive(engine, LOSES_THEN_BLINKS, Some(asker));
    } else {
        drive(engine, LOSES, None);
    }
    if let Some(target) = target {
        aim(engine, vec![target], vec![]);
    }
    let waiting = |e: &Bench| {
        let &[only] = e.state().zones.list(ZoneLocation::Stack).as_slice() else {
            return None;
        };
        e.state()
            .object(only)
            .and_then(|object| object.ability)
            .is_some_and(|ability| ability.source == asker)
            .then_some(only)
    };
    walk_until(engine, |e| {
        waiting(e).is_some()
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
    });
    waiting(engine).expect("the trigger")
}

/// The trigger of a source that goes `goes` resolves.
fn play(engine: &mut Bench, goes: Goes, target: Option<ObjectId>) {
    let asker = the(engine, ZoneLocation::Battlefield, ASKER);
    trigger(engine, goes, target);
    if goes == Goes::Waiting {
        blink(engine);
    }
    settle(engine, me());
    assert_eq!(
        the(engine, ZoneLocation::Battlefield, ASKER),
        asker,
        "it is there again"
    );
}

/// "Whenever you lose life, you gain 5 life if this is on the battlefield",
/// said by the instruction.
static INSIDE: &[AbilityDef] = &[triggered!(
    LOSS,
    &[Effect::IfCondition {
        condition: HERE,
        then: &[GAIN],
        otherwise: &[],
    }]
)];

/// The same as the trigger's own condition (CR 603.4).
static ITS_OWN: &[AbilityDef] = &[triggered!(LOSS, &[GAIN], condition = Some(HERE))];

/// Whether the ability of a permanent that went `goes` still acts: below
/// revision 6 the condition inside an ability never noticed. A trigger's own
/// condition always did.
fn acts(asks: &[AbilityDef], revision: u16, goes: Goes) -> bool {
    goes == Goes::Never || (revision < 6 && !std::ptr::eq(asks, ITS_OWN))
}

/// Asked by the instruction and by the trigger itself.
#[test]
fn if_this_is_on_the_battlefield_is_no_for_the_one_that_came_back() {
    for (seed, asks) in [(7450, INSIDE), (7451, ITS_OWN)] {
        for revision in [5, RULES_REVISION] {
            for goes in WAYS {
                let mut engine = table(revision, seed, asks);
                let before = life(&engine, me());
                play(&mut engine, goes, None);
                let gained = if acts(asks, revision, goes) { 5 } else { 0 };
                assert_eq!(
                    life(&engine, me()),
                    before - 1 + gained,
                    "seed {seed}, revision {revision}, {goes:?}"
                );
            }
        }
    }
}

/// A copy of such a trigger speaks of the same permanent (CR 707.10), made
/// before that one left or after.
#[test]
fn a_copy_of_the_trigger_asks_for_the_same_permanent() {
    for (seed, asks) in [(7452, INSIDE), (7458, ITS_OWN)] {
        for revision in [5, RULES_REVISION] {
            for (goes, copy_first) in [
                (Goes::Never, true),
                (Goes::Waiting, true),
                (Goes::Waiting, false),
                (Goes::Before, true),
            ] {
                let mut engine = table(revision, seed, asks);
                let before = life(&engine, me());
                let original = trigger(&mut engine, goes, None);
                if !copy_first {
                    blink(&mut engine);
                    down_to(&mut engine, 1);
                }
                drive(&mut engine, COPIES, Some(original));
                walk_until(&mut engine, |e| {
                    let stack = e.state().zones.list(ZoneLocation::Stack);
                    let copied = |&id: &ObjectId| {
                        e.state().object(id).is_some_and(|object| {
                            object.riders.contains(&crate::object::Rider::AbilityCopy)
                        })
                    };
                    stack.iter().any(copied)
                        && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
                });
                if copy_first && goes == Goes::Waiting {
                    blink(&mut engine);
                }
                settle(&mut engine, me());
                let gained = if acts(asks, revision, goes) { 10 } else { 0 };
                assert_eq!(
                    life(&engine, me()),
                    before - 1 + gained,
                    "seed {seed}, revision {revision}, {goes:?}, copied first: {copy_first}"
                );
            }
        }
    }
}

/// "Exile target creature until this leaves the battlefield", "target creature
/// phases out until this leaves the battlefield" and "gain control of target
/// creature for as long as you control this": over before they begin
/// (CR 610.3b, 610.4, 611.2b). Older games knew that of a source that left
/// while the trigger waited, and only the last of one that left before.
#[test]
fn what_lasts_as_long_as_the_source_does_not_begin_for_the_new_one() {
    static EXILES: &[AbilityDef] = &[triggered!(
        LOSS,
        &[Effect::ExileLinked {
            target: THEIRS,
            until: Some(ExileUntil::SourceLeavesBattlefield),
        }],
        targets = Some(TargetReq::one(THEIRS))
    )];
    static TAKES: &[AbilityDef] = &[triggered!(
        LOSS,
        &[Effect::GainControlEx {
            target: THEIRS,
            to: PlayerRel::You,
            duration: Duration::WhileYouControlSource,
            untap: false,
            haste_until_eot: false,
        }],
        targets = Some(TargetReq::one(THEIRS))
    )];
    static PHASES: &[AbilityDef] = &[triggered!(
        LOSS,
        &[Effect::PhaseOutUntilSourceLeaves {
            tap_on_phase_in: false,
        }],
        targets = Some(TargetReq::one(THEIRS))
    )];
    for (seed, asks) in [(7453, EXILES), (7454, TAKES), (7459, PHASES)] {
        for revision in [5, RULES_REVISION] {
            for goes in WAYS {
                let mut engine = table(revision, seed, asks);
                let body = the(&engine, ZoneLocation::Battlefield, BODY);
                play(&mut engine, goes, Some(body));
                let object = engine.state().object(body).expect("a card");
                let taken = object.zone == Zone::Exile
                    || object.controller == me()
                    || object.status.contains(crate::object::Status::PHASED_OUT);
                let expected = match goes {
                    Goes::Never => true,
                    Goes::Waiting => false,
                    Goes::Before => revision < 6 && seed != 7454,
                };
                assert_eq!(
                    taken, expected,
                    "seed {seed}, revision {revision}, {goes:?}"
                );
            }
        }
    }
}

/// "You gain 5 life at the beginning of the next end step if this is still on
/// the battlefield": a delayed trigger has nothing on the stack while its
/// source goes, and asks for the permanent that made it all the same
/// (CR 603.7c).
#[test]
fn a_delayed_trigger_asks_for_the_permanent_that_made_it() {
    static LATER: &[AbilityDef] = &[triggered!(
        LOSS,
        &[Effect::RegisterDelayedTrigger {
            when: DelayedTriggerWhen::AtStep {
                step: DelayedStep::EndStep,
                whose: None,
                this_turn_only: false,
                recurring: false,
            },
            condition: Some(&HERE),
            targets: None,
            remember: TriggerRemember::None,
            effects: &[GAIN],
        }]
    )];
    let ends = |e: &Bench| {
        e.state().turn.step == crate::turn::Step::End
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
    };
    for revision in [5, RULES_REVISION] {
        // It stays, goes in the main phase, or goes once the trigger waits.
        for goes in [Goes::Never, Goes::Before, Goes::Waiting] {
            let mut engine = table(revision, 7455, LATER);
            let before = life(&engine, me());
            drive(&mut engine, LOSES, None);
            settle(&mut engine, me());
            if goes == Goes::Before {
                blink(&mut engine);
                settle(&mut engine, me());
            }
            walk_until(&mut engine, ends);
            let waits = !engine.state().zones.stack_is_empty();
            assert_eq!(
                waits,
                goes != Goes::Before,
                "revision {revision}, {goes:?}: it triggers"
            );
            if goes == Goes::Waiting {
                blink(&mut engine);
            }
            settle(&mut engine, me());
            let gained = if goes == Goes::Never { 5 } else { 0 };
            assert_eq!(
                life(&engine, me()),
                before - 1 + gained,
                "revision {revision}, {goes:?}"
            );
        }
    }
}

/// "Target opponent reveals their hand. You choose a card from it and exile it
/// until this leaves the battlefield", as the reader writes it
/// (`scriptgen/lane_zones_exiled_with.rs`): nothing is chosen for the one
/// that came back.
#[test]
fn a_card_of_a_hand_is_not_held_by_the_one_that_came_back() {
    const OPPONENT: TargetSpec = TargetSpec::AnyOpponent;
    static HOLDS: &[AbilityDef] = &[free(
        &[Effect::IfCondition {
            condition: HERE,
            then: &[Effect::CaptureAffected {
                first: &[Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Hand(PlayerRel::Chosen),
                    filter: &Filter::Any,
                    min: 1,
                    max: Amount::Fixed(1),
                    reveal_chosen: false,
                    movement: ChooseMove::Exile,
                    not_chosen_movement: ChooseMove::None,
                    then: &[],
                    for_unchosen: &[],
                }],
                then: &[Effect::HoldRemembered(ZoneRef::Hand)],
            }],
            otherwise: &[],
        }],
        Some(TargetReq::one(OPPONENT)),
    )];
    for revision in [5, RULES_REVISION] {
        for goes in [Goes::Never, Goes::Waiting] {
            let mut engine = table(revision, 7456, HOLDS);
            let held = the(&engine, ZoneLocation::Hand(them()), BODY);
            let zone = |engine: &Bench| engine.state().object(held).expect("a card").zone;
            let asker = the(&engine, ZoneLocation::Battlefield, ASKER);
            activate(&mut engine, me(), asker, 0);
            aim(&mut engine, vec![], vec![them()]);
            if goes == Goes::Waiting {
                blink(&mut engine);
            }
            if acts(HOLDS, revision, goes) {
                walk_until(&mut engine, |e| {
                    matches!(e.pending(), Pending::ChooseCards { .. })
                });
                let objects = vec![held];
                engine
                    .apply(me(), PlayerAction::ChooseObjects { objects })
                    .expect("a card of that hand");
            }
            settle(&mut engine, me());
            let expected = if acts(HOLDS, revision, goes) {
                Zone::Exile
            } else {
                Zone::Hand
            };
            assert_eq!(zone(&engine), expected, "revision {revision}, {goes:?}");
            blink(&mut engine);
            settle(&mut engine, me());
            assert_eq!(zone(&engine), Zone::Hand, "back once its holder is gone");
        }
    }
}

/// "Its owner shuffles this into their library", as the reader writes it
/// (`scriptgen/effects.rs`): the one that came back stays, in older games too,
/// where the move itself knew it, and its owner shuffles all the same
/// (CR 701.24c).
#[test]
fn the_one_that_came_back_is_not_shuffled_into_the_library() {
    static SHUFFLED_IN: &[AbilityDef] = &[free(
        &[
            Effect::IfCondition {
                condition: HERE,
                then: &[Effect::PutSourceOnTopOfLibrary],
                otherwise: &[],
            },
            Effect::ShuffleLibrary {
                who: PlayerRel::OwnerOfSource,
            },
        ],
        None,
    )];
    for revision in [5, RULES_REVISION] {
        for goes in [Goes::Never, Goes::Waiting] {
            let mut engine = table(revision, 7457, SHUFFLED_IN);
            let asker = the(&engine, ZoneLocation::Battlefield, ASKER);
            let start = engine.state().journal.last_seq();
            activate(&mut engine, me(), asker, 0);
            if goes == Goes::Waiting {
                blink(&mut engine);
            }
            settle(&mut engine, me());
            let expected = if goes == Goes::Never {
                Zone::Library
            } else {
                Zone::Battlefield
            };
            assert_eq!(
                engine.state().object(asker).expect("a card").zone,
                expected,
                "revision {revision}, {goes:?}"
            );
            let shuffles = engine
                .state()
                .journal
                .entries()
                .iter()
                .filter(|entry| entry.seq > start)
                .filter(|entry| {
                    matches!(
                        entry.event,
                        crate::event::GameEvent::Shuffled {
                            player,
                            zone: Zone::Library
                        } if player == me()
                    )
                })
                .count();
            assert_eq!(shuffles, 1, "revision {revision}, {goes:?}");
        }
    }
}
