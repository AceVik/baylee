//! A triggered ability an effect creates may say "target" twice (CR 603.3d,
//! CR 603.7, CR 603.12): "When you do, target Dinosaur you control deals
//! damage equal to its power to another target creature" (*Itzquinth,
//! Firstborn of Gishath*).
//!
//! - Both are chosen as the ability is put on the stack, one question after
//!   the other, and each instruction reads its own.
//! - Without anything for one of them the ability is not put on the stack,
//!   and nobody is asked for the other.
//! - One of them that is no longer legal does not save the other (CR 608.2b).
//! - Whoever chose them committed at most one crime (CR 700.13).

use super::*;
use crate::event::GameEvent;
use crate::object::Status;
use baylee_cards_dsl::effect::{DelayedStep, DelayedTriggerWhen, ReflexiveWhen, TriggerRemember};
use baylee_cards_dsl::{Filter, TargetSlot, TargetSpec};

const HORN: u32 = 7659;
const MINE: u32 = 7660;
const THEIRS: u32 = 7661;

const AT_ONCE: u32 = 0;
const AT_THE_END: u32 = 1;
const BOTH_THEIRS: u32 = 2;

const YOURS: TargetReq = TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE));
const AN_OPPONENTS: TargetReq = TargetReq::one(TargetSpec::Object(&Filter::OPPONENT_CREATURE));

/// Destroys the first and taps the second.
static ONE_AND_THE_OTHER: &[Effect] = &[
    Effect::AlsoTarget(AN_OPPONENTS),
    Effect::destroy(TargetSpec::Object(&Filter::CREATURE)),
    Effect::TapTargetSlot(TargetSlot::Second),
];

const fn when_you_do(targets: TargetReq) -> Effect {
    Effect::ReflexiveTrigger {
        when: ReflexiveWhen::Always,
        once: true,
        condition: None,
        targets: Some(targets),
        remember: TriggerRemember::None,
        effects: ONE_AND_THE_OTHER,
    }
}

static HORN_ABILITIES: &[AbilityDef] = &[
    free(&[when_you_do(YOURS)], None),
    free(
        &[Effect::RegisterDelayedTrigger {
            when: DelayedTriggerWhen::AtStep {
                step: DelayedStep::EndStep,
                whose: None,
                this_turn_only: false,
                recurring: false,
            },
            condition: None,
            targets: Some(YOURS),
            remember: TriggerRemember::None,
            effects: ONE_AND_THE_OTHER,
        }],
        None,
    ),
    free(&[when_you_do(AN_OPPONENTS)], None),
];

fn table(theirs: &[u32]) -> Bench {
    let creature = |index, name| {
        card(
            index,
            creature_face(name, "{1}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        )
    };
    let mut engine = bench_now(
        7_659,
        vec![
            card(
                HORN,
                face("Horn", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                HORN_ABILITIES,
            ),
            creature(MINE, "Mine"),
            creature(THEIRS, "Theirs"),
        ],
        [Seat::with(&[HORN, MINE]), Seat::with(theirs)],
    );
    to_main(&mut engine, me());
    engine
}

/// Passes priority until targets are asked for, or nothing is left to do.
/// What may be chosen, where anything is.
fn next_question(engine: &mut Bench) -> Option<Vec<ObjectId>> {
    for _ in 0..200 {
        match engine.pending().clone() {
            Pending::ChooseTargets {
                player, options, ..
            } => {
                assert_eq!(player, me(), "its controller chooses");
                return Some(options);
            }
            Pending::Priority { .. } if engine.state().zones.stack_is_empty() => return None,
            pending => assert!(walk_past(engine, &pending), "{pending:?}"),
        }
    }
    panic!("it never ends: {:?}", engine.pending());
}

fn blow(engine: &mut Bench, ability: u32) {
    let horn = the(engine, ZoneLocation::Battlefield, HORN);
    activate(engine, me(), horn, ability);
}

fn aim(engine: &mut Bench, at: ObjectId) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![at],
                players: vec![],
            },
        )
        .expect("a legal target");
}

fn crimes(engine: &Bench) -> usize {
    engine
        .journal()
        .entries()
        .iter()
        .filter(|entry| {
            matches!(entry.event, GameEvent::CommittedCrime { player, .. } if player == me())
        })
        .count()
}

fn tapped(engine: &Bench, id: ObjectId) -> bool {
    engine
        .state()
        .object(id)
        .is_some_and(|o| o.zone == Zone::Battlefield && o.status.contains(Status::TAPPED))
}

fn gone(engine: &Bench, id: ObjectId) -> bool {
    engine
        .state()
        .object(id)
        .is_none_or(|o| o.zone != Zone::Battlefield)
}

#[test]
fn both_are_asked_for_and_each_instruction_reads_its_own() {
    let mut engine = table(&[THEIRS]);
    let mine = the(&engine, ZoneLocation::Battlefield, MINE);
    let theirs = the(&engine, ZoneLocation::Battlefield, THEIRS);
    blow(&mut engine, AT_ONCE);
    assert_eq!(next_question(&mut engine), Some(vec![mine]));
    aim(&mut engine, mine);
    assert_eq!(crimes(&engine), 0, "the other is still to be chosen");
    assert_eq!(next_question(&mut engine), Some(vec![theirs]));
    aim(&mut engine, theirs);
    assert_eq!(crimes(&engine), 1);
    assert_eq!(next_question(&mut engine), None);
    assert!(gone(&engine, mine) && tapped(&engine, theirs));
    assert_eq!(crimes(&engine), 1, "and not again as it resolves");
}

#[test]
fn a_delayed_trigger_asks_for_both_as_well() {
    let mut engine = table(&[THEIRS]);
    let mine = the(&engine, ZoneLocation::Battlefield, MINE);
    let theirs = the(&engine, ZoneLocation::Battlefield, THEIRS);
    blow(&mut engine, AT_THE_END);
    assert_eq!(next_question(&mut engine), None, "not before the end step");
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    assert_eq!(next_question(&mut engine), Some(vec![mine]));
    aim(&mut engine, mine);
    assert_eq!(next_question(&mut engine), Some(vec![theirs]));
    aim(&mut engine, theirs);
    assert_eq!(next_question(&mut engine), None);
    assert!(gone(&engine, mine) && tapped(&engine, theirs));
}

#[test]
fn without_anything_for_the_second_nobody_is_asked_for_the_first() {
    let mut engine = table(&[]);
    let mine = the(&engine, ZoneLocation::Battlefield, MINE);
    blow(&mut engine, AT_ONCE);
    assert_eq!(next_question(&mut engine), None);
    assert!(!gone(&engine, mine));
    assert_eq!(crimes(&engine), 0);
}

#[test]
fn one_that_left_does_not_save_the_other() {
    for (leaves, stays) in [(MINE, THEIRS), (THEIRS, MINE)] {
        let mut engine = table(&[THEIRS]);
        let mine = the(&engine, ZoneLocation::Battlefield, MINE);
        let theirs = the(&engine, ZoneLocation::Battlefield, THEIRS);
        blow(&mut engine, AT_ONCE);
        next_question(&mut engine);
        aim(&mut engine, mine);
        next_question(&mut engine);
        aim(&mut engine, theirs);
        let left = the(&engine, ZoneLocation::Battlefield, leaves);
        engine
            .state
            .move_object(
                left,
                ZoneLocation::Hand(if leaves == MINE { me() } else { them() }),
                ZonePosition::Top,
                Cause::DevCommand,
            )
            .expect("it leaves in response");
        assert_eq!(next_question(&mut engine), None);
        if stays == MINE {
            assert!(gone(&engine, mine), "still destroyed");
        } else {
            assert!(tapped(&engine, theirs), "still tapped");
        }
    }
}

#[test]
fn two_of_theirs_are_one_crime() {
    let mut engine = table(&[THEIRS, THEIRS]);
    let theirs = objects(&engine, ZoneLocation::Battlefield, THEIRS);
    blow(&mut engine, BOTH_THEIRS);
    assert_eq!(next_question(&mut engine), Some(theirs.clone()));
    aim(&mut engine, theirs[0]);
    next_question(&mut engine);
    aim(&mut engine, theirs[1]);
    assert_eq!(crimes(&engine), 1);
    assert_eq!(next_question(&mut engine), None);
    assert!(gone(&engine, theirs[0]) && tapped(&engine, theirs[1]));
}
