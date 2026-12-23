//! Phases and steps added to a turn (CR 500.8 to 500.10), played by cards
//! nobody printed.
//!
//! - An added beginning phase untaps, has an upkeep and a draw, and the turn
//!   then goes on where it was (*Sphinx of the Second Sun*).
//! - An upkeep added outside a beginning phase is one phase each, without the
//!   other two steps (*Obeka, Splitter of Seconds*, CR 500.10).
//! - "After the second main phase" stands behind every phase before it and
//!   comes to nothing once that phase is over (*World at War*).
//! - "At the beginning of that combat" and "only [those] can attack during
//!   that combat phase" are about the added combat and no other (*Moraug*,
//!   *Bumi, Unleashed*).
//! - An added end step is a step with triggers of its own and no cleanup
//!   before it; "if it's the first end step" ends the row (*Y'shtola Rhul*).

use super::*;
use crate::turn::Step;
use baylee_cards_dsl::{
    AddedPhase, Amount, Condition, Filter, PhasesAdded, PhasesAfter, PlayerRel, StepKind,
    TargetSpec, ThatCombat, Trigger, triggered,
};

const DIAL: u32 = 7638;
const HERALD: u32 = 7639;
const BEAR: u32 = 7640;
const LAMP: u32 = 7641;
const HAZE: u32 = 7642;
const FILLER: u32 = 7643;

const WAR: u32 = 0;
const BEGINNING: u32 = 1;
const TWO_UPKEEPS: u32 = 2;
const ONLY_ARTIFACTS: u32 = 3;
const ONLY_THIS: u32 = 4;
const ANOTHER_END: u32 = 5;
const NOW_AND_THAT_COMBAT: u32 = 6;

static A_CREATURE: TargetReq = TargetReq::one(TargetSpec::Object(&Filter::CREATURE));

static DIAL_ABILITIES: &[AbilityDef] = &[
    free(
        &[Effect::AddPhases(&PhasesAdded {
            phases: &[AddedPhase::Combat, AddedPhase::Main],
            times: Amount::Fixed(1),
            after: PhasesAfter::SecondMain,
            that_combat: ThatCombat::Begins(&[Effect::gain_life(100)]),
        })],
        None,
    ),
    free(
        &[Effect::AddPhases(&PhasesAdded {
            phases: &[AddedPhase::Beginning],
            times: Amount::Fixed(1),
            after: PhasesAfter::ThisPhase,
            that_combat: ThatCombat::Plain,
        })],
        None,
    ),
    free(
        &[Effect::AddPhases(&PhasesAdded {
            phases: &[AddedPhase::Upkeep],
            times: Amount::Fixed(2),
            after: PhasesAfter::ThisPhase,
            that_combat: ThatCombat::Plain,
        })],
        None,
    ),
    free(
        &[Effect::AddPhases(&PhasesAdded {
            phases: &[AddedPhase::Combat],
            times: Amount::Fixed(1),
            after: PhasesAfter::ThisPhase,
            that_combat: ThatCombat::OnlyMatching(&Filter::ARTIFACT),
        })],
        None,
    ),
    free(
        &[Effect::AddPhases(&PhasesAdded {
            phases: &[AddedPhase::Combat],
            times: Amount::Fixed(1),
            after: PhasesAfter::ThisPhase,
            that_combat: ThatCombat::OnlyTargets,
        })],
        Some(A_CREATURE),
    ),
    free(
        &[Effect::IfCondition {
            condition: Condition::FirstOfThisStep,
            then: &[Effect::AdditionalStep(StepKind::End)],
            otherwise: &[],
        }],
        None,
    ),
    free(
        &[Effect::AddPhases(&PhasesAdded {
            phases: &[AddedPhase::Combat],
            times: Amount::Fixed(1),
            after: PhasesAfter::ThisPhase,
            that_combat: ThatCombat::Begins(&[Effect::gain_life(100)]),
        })],
        None,
    ),
];
/// Counts upkeeps by tens and end steps by ones.
static HERALD_ABILITIES: &[AbilityDef] = &[
    triggered!(
        Trigger::StepBegin {
            step: StepKind::Upkeep,
            whose: PlayerRel::EachPlayer,
        },
        &[Effect::gain_life(10)]
    ),
    triggered!(
        Trigger::StepBegin {
            step: StepKind::End,
            whose: PlayerRel::EachPlayer,
        },
        &[Effect::gain_life(1)]
    ),
];
static HAZE_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::StepBegin {
        step: StepKind::Upkeep,
        whose: PlayerRel::EachPlayer,
    },
    &[Effect::AdditionalStep(StepKind::Upkeep)],
    condition = Some(Condition::TriggerOnly(&Condition::FirstOfThisStep))
)];
static LAMP_ABILITIES: &[AbilityDef] = &[paid(Cost::TAP, &[Effect::gain_life(1000)], None)];

fn board(mine: &[u32]) -> Bench {
    let artifact = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    bench_now(
        7_638,
        vec![
            artifact(DIAL, "Dial", DIAL_ABILITIES),
            artifact(HERALD, "Herald", HERALD_ABILITIES),
            artifact(LAMP, "Lamp", LAMP_ABILITIES),
            artifact(HAZE, "Haze", HAZE_ABILITIES),
            artifact(FILLER, "Filler", &[]),
            card(
                BEAR,
                creature_face("Bear", "{0}", 2, 2),
                KeywordSet::HASTE,
                &[],
            ),
        ],
        [Seat::with(mine).at(20), Seat::default().at(20)],
    )
}

fn turn_dial(engine: &mut Bench, index: u32) {
    let dial = the(engine, ZoneLocation::Battlefield, DIAL);
    activate(engine, me(), dial, index);
    settle(engine, me());
}

/// The steps somebody has priority in from here to the end of the turn, the
/// one now under way left out.
fn rest_of_turn(engine: &mut Bench) -> Vec<(Phase, Step)> {
    let at = |engine: &Bench| {
        let state = engine.state();
        let steps = &state.per_turn.added_steps;
        (
            (state.turn.phase, state.turn.step),
            (
                steps.upkeeps.begun,
                steps.end_steps.begun,
                state.per_turn.main_phases_begun,
                state.per_turn.combat_phases.begun,
            ),
        )
    };
    let turn = engine.state().turn.number;
    let mut now = at(engine);
    let mut seen = Vec::new();
    for _ in 0..400 {
        let pending = engine.pending().clone();
        assert!(walk_past(engine, &pending), "unexpected {pending:?}");
        if engine.state().turn.number != turn {
            return seen;
        }
        if at(engine) != now && matches!(engine.pending(), Pending::Priority { .. }) {
            now = at(engine);
            seen.push(now.0);
        }
    }
    panic!("the turn never ends");
}

/// The combat phase in which nobody attacks.
const COMBAT: [(Phase, Step); 2] = [
    (Phase::Combat, Step::CombatBegin),
    (Phase::Combat, Step::CombatEnd),
];
const MAIN: (Phase, Step) = (Phase::SecondMain, Step::Main);
const END: (Phase, Step) = (Phase::Ending, Step::End);

fn steps(parts: &[&[(Phase, Step)]]) -> Vec<(Phase, Step)> {
    parts.concat()
}

#[test]
fn a_whole_beginning_phase_untaps_and_draws_and_the_turn_goes_on() {
    let mut engine = board(&[DIAL, HERALD, LAMP]);
    to_main(&mut engine, me());
    let lamp = the(&engine, ZoneLocation::Battlefield, LAMP);
    activate(&mut engine, me(), lamp, 0);
    settle(&mut engine, me());
    let held = engine.state().zones.list(ZoneLocation::Hand(me())).len();
    let before = life(&engine, me());
    turn_dial(&mut engine, BEGINNING);
    let seen = rest_of_turn(&mut engine);
    assert_eq!(
        seen[..2],
        [
            (Phase::Beginning, Step::Upkeep),
            (Phase::Beginning, Step::Draw)
        ]
    );
    assert_eq!(seen[2..], steps(&[&COMBAT, &[MAIN, END]]));
    assert_eq!(
        life(&engine, me()) - before,
        21,
        "two upkeeps, mine and theirs"
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(me())).len(),
        held + 1
    );
    assert!(
        !engine
            .state()
            .object(lamp)
            .expect("the lamp stays")
            .status
            .contains(crate::object::Status::TAPPED)
    );
}

#[test]
fn an_upkeep_outside_a_beginning_phase_is_all_there_is_of_its_phase() {
    let mut engine = board(&[DIAL, HERALD, LAMP]);
    to_main(&mut engine, me());
    let lamp = the(&engine, ZoneLocation::Battlefield, LAMP);
    activate(&mut engine, me(), lamp, 0);
    settle(&mut engine, me());
    let held = engine.state().zones.list(ZoneLocation::Hand(me())).len();
    turn_dial(&mut engine, TWO_UPKEEPS);
    let upkeep = (Phase::Beginning, Step::Upkeep);
    assert_eq!(
        rest_of_turn(&mut engine),
        steps(&[&[upkeep, upkeep], &COMBAT, &[MAIN, END]])
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(me())).len(),
        held
    );
    assert!(
        engine
            .state()
            .object(lamp)
            .expect("the lamp stays")
            .status
            .contains(crate::object::Status::TAPPED)
    );
}

#[test]
fn after_the_second_main_phase_means_that_phase_and_no_other() {
    let after = steps(&[&COMBAT, &[MAIN, END]]);
    // From the first main phase, over the combat between.
    let mut engine = board(&[DIAL]);
    to_main(&mut engine, me());
    turn_dial(&mut engine, WAR);
    assert_eq!(
        rest_of_turn(&mut engine),
        steps(&[&COMBAT, &[MAIN], &after])
    );
    assert_eq!(life(&engine, me()), 120, "at that combat and not the other");
    // In that phase itself.
    let mut engine = board(&[DIAL]);
    walk_until(&mut engine, |e| {
        holds_priority_in(e, me(), Step::Main) && e.state().turn.phase == Phase::SecondMain
    });
    turn_dial(&mut engine, WAR);
    assert_eq!(rest_of_turn(&mut engine), after);
    assert_eq!(life(&engine, me()), 120);
    // Once it is over there is no such phase.
    let mut engine = board(&[DIAL]);
    walk_until(&mut engine, |e| {
        holds_priority_in(e, me(), Step::Main) && e.state().turn.phase == Phase::SecondMain
    });
    turn_dial(&mut engine, WAR);
    walk_until(&mut engine, |e| {
        holds_priority_in(e, me(), Step::CombatBegin)
    });
    turn_dial(&mut engine, WAR);
    assert_eq!(rest_of_turn(&mut engine), after[1..].to_vec());
    assert_eq!(life(&engine, me()), 120);
}

#[test]
fn two_of_them_each_have_their_own_combat() {
    let mut engine = board(&[DIAL]);
    to_main(&mut engine, me());
    turn_dial(&mut engine, WAR);
    turn_dial(&mut engine, NOW_AND_THAT_COMBAT);
    let one = steps(&[&COMBAT, &[MAIN]]);
    assert_eq!(
        rest_of_turn(&mut engine),
        steps(&[&COMBAT, &one, &one, &[END]])
    );
    assert_eq!(life(&engine, me()), 220);
}

fn may_attack(engine: &Bench) -> Vec<ObjectId> {
    let Pending::ChooseAttackers { attackers, .. } = engine.pending() else {
        panic!("attackers are declared: {:?}", engine.pending())
    };
    attackers.clone()
}

fn to_attack(engine: &mut Bench) {
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
}

#[test]
fn only_those_may_attack_in_that_combat_phase() {
    for (index, allowed) in [(ONLY_ARTIFACTS, 0), (ONLY_THIS, 1)] {
        let mut engine = board(&[DIAL, BEAR, BEAR]);
        to_main(&mut engine, me());
        let bears = objects(&engine, ZoneLocation::Battlefield, BEAR);
        let dial = the(&engine, ZoneLocation::Battlefield, DIAL);
        activate(&mut engine, me(), dial, index);
        if index == ONLY_THIS {
            engine
                .apply(
                    me(),
                    PlayerAction::ChooseObjects {
                        objects: vec![bears[1]],
                    },
                )
                .expect("a bear is chosen");
        }
        settle(&mut engine, me());
        if allowed > 0 {
            to_attack(&mut engine);
            assert_eq!(may_attack(&engine), [bears[1]]);
            let pending = engine.pending().clone();
            assert!(walk_past(&mut engine, &pending));
        }
        to_attack(&mut engine);
        assert_eq!(
            engine.state().per_turn.combat_phases.begun,
            2,
            "nobody is asked in a combat where nobody may attack"
        );
        assert_eq!(may_attack(&engine).len(), 2, "the turn's own combat");
    }
}

#[test]
fn an_added_end_step_has_its_triggers_and_no_cleanup_before_it() {
    let mut engine = board(&[DIAL, HERALD]);
    walk_until(&mut engine, |e| holds_priority_in(e, me(), Step::End));
    let before = life(&engine, me());
    turn_dial(&mut engine, ANOTHER_END);
    walk_until(&mut engine, |e| {
        e.state().per_turn.added_steps.end_steps.begun == 2 && holds_priority_in(e, me(), Step::End)
    });
    assert_eq!(life(&engine, me()) - before, 1);
    // It is not the first one of the turn.
    turn_dial(&mut engine, ANOTHER_END);
    assert!(rest_of_turn(&mut engine).is_empty());
}

#[test]
fn an_added_upkeep_step_comes_right_after_the_first_one() {
    let mut engine = board(&[HAZE, HERALD]);
    walk_until(&mut engine, |e| e.state().turn.active == them());
    let before = life(&engine, me());
    walk_until(&mut engine, |e| holds_priority_in(e, them(), Step::Draw));
    assert_eq!(life(&engine, me()) - before, 20);
    assert_eq!(engine.state().per_turn.added_steps.upkeeps.begun, 2);
}

#[test]
fn a_turn_with_nothing_added_is_hashed_as_it_always_was() {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let of = |what: &dyn Fn(&mut DefaultHasher)| {
        let mut hasher = DefaultHasher::new();
        what(&mut hasher);
        hasher.finish()
    };
    let mut steps = crate::state::coming_phases::AddedSteps::default();
    steps.upkeeps.begun = 1;
    steps.end_steps.begun = 1;
    assert_eq!(of(&|h| steps.hash(h)), of(&|_| {}));
    let coming = crate::state::coming_phases::ComingPhase::from(Phase::Combat);
    assert_eq!(of(&|h| coming.hash(h)), of(&|h| Phase::Combat.hash(h)));
    steps.upkeeps.to_come = 1;
    assert_ne!(of(&|h| steps.hash(h)), of(&|_| {}));
}
