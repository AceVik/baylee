//! "Up to two target permanents phase out at the beginning of the next end
//! step": one delayed trigger about both (CR 603.7a), so nobody acts between
//! the one and the other, and what is gone by then is left out (CR 603.7c).
//! And control given by an effect that never ends is not given once more by
//! every repetition of it.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_cards_dsl::{
    DelayedStep, DelayedTriggerWhen, Filter, Modifier, TargetSpec, TriggerRemember,
};

const BEAR: u32 = 7630;
const TOOL: u32 = 7631;

static TOOL_ABILITIES: &[AbilityDef] = &[
    free(
        &[Effect::RegisterDelayedTrigger {
            when: DelayedTriggerWhen::AtStep {
                step: DelayedStep::EndStep,
                whose: None,
                this_turn_only: false,
                recurring: false,
            },
            condition: None,
            targets: None,
            remember: TriggerRemember::TargetsTogether,
            effects: &[Effect::WithRememberedObjects(&[Effect::PhaseOut {
                target: Some(TargetSpec::Object(&Filter::Any)),
            }])],
        }],
        Some(TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 2)),
    ),
    free(
        &[Effect::bounce(TargetSpec::Object(&Filter::CREATURE))],
        Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    ),
    free(
        &[Effect::PermanentsToOwners {
            filter: &Filter::CREATURE,
        }],
        None,
    ),
    free(
        &[Effect::CreateContinuousEffect {
            layer: baylee_cards_dsl::Layer::Control,
            filter: &Filter::This,
            modifier: Modifier::GainControl,
            duration: baylee_cards_dsl::Duration::UntilEndOfTurn,
        }],
        Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    ),
];

fn board() -> Bench {
    let mut engine = bench_now(
        7_630,
        vec![
            card(
                BEAR,
                creature_face("Bear", "{0}", 2, 2),
                KeywordSet::EMPTY,
                &[],
            ),
            card(
                TOOL,
                face("Tool", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                TOOL_ABILITIES,
            ),
        ],
        [
            Seat::with(&[TOOL, BEAR, BEAR, BEAR]).at(20),
            Seat::with(&[BEAR, TOOL]).at(20),
        ],
    );
    to_main(&mut engine, me());
    engine
}

fn mine(engine: &Bench) -> Vec<ObjectId> {
    objects(engine, ZoneLocation::Battlefield, BEAR)
        .into_iter()
        .filter(|&id| engine.state().object(id).unwrap().owner == me())
        .collect()
}

fn tool(engine: &Bench) -> ObjectId {
    objects(engine, ZoneLocation::Battlefield, TOOL)
        .into_iter()
        .find(|&id| engine.state().object(id).unwrap().owner == me())
        .expect("mine")
}

fn use_it(engine: &mut Bench, ability: u32, targets: Vec<ObjectId>) {
    let source = tool(engine);
    activate(engine, me(), source, ability);
    if !targets.is_empty() {
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: targets,
                    players: vec![],
                },
            )
            .expect("legal targets");
    }
    settle(engine, me());
}

fn away(engine: &Bench, bears: &[ObjectId]) -> Vec<bool> {
    bears
        .iter()
        .map(|&id| {
            engine
                .state()
                .object(id)
                .unwrap()
                .status
                .contains(crate::object::Status::PHASED_OUT)
        })
        .collect()
}

/// Passes to the end step's first trigger, and lets that one resolve.
fn at_the_end_step(engine: &mut Bench) {
    walk_until(engine, |e| {
        e.state().turn.step == crate::turn::Step::End && !e.state().zones.stack_is_empty()
    });
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Stack).len(),
        1,
        "one trigger, whatever it is about"
    );
    walk_until(engine, |e| e.state().zones.stack_is_empty());
}

#[test]
fn both_phase_out_with_one_trigger() {
    let mut engine = board();
    let bears = mine(&engine);
    use_it(&mut engine, 0, bears[..2].to_vec());
    assert_eq!(away(&engine, &bears), [false; 3]);
    at_the_end_step(&mut engine);
    assert_eq!(away(&engine, &bears), [true, true, false]);
}

#[test]
fn one_that_left_is_left_out() {
    let mut engine = board();
    let bears = mine(&engine);
    use_it(&mut engine, 0, bears[..2].to_vec());
    use_it(&mut engine, 1, vec![bears[0]]);
    at_the_end_step(&mut engine);
    assert_eq!(away(&engine, &bears[1..]), [true, false]);
}

/// What the effects say about who controls creatures, and who does.
fn control(engine: &Bench) -> (usize, Vec<PlayerId>) {
    (
        engine
            .state()
            .effects
            .iter()
            .filter(|fx| fx.modifier == Modifier::GainControl)
            .count(),
        objects(engine, ZoneLocation::Battlefield, BEAR)
            .into_iter()
            .map(|id| engine.state().object(id).unwrap().controller)
            .collect(),
    )
}

#[test]
fn control_that_does_not_end_is_given_once() {
    let mut engine = board();
    let theirs = objects(&engine, ZoneLocation::Battlefield, BEAR)
        .into_iter()
        .find(|&id| engine.state().object(id).unwrap().owner == them())
        .expect("theirs");
    let (none, before) = control(&engine);
    assert_eq!(none, 0);
    // Mine until end of turn, then theirs again whatever ends.
    use_it(&mut engine, 3, vec![theirs]);
    assert_eq!(engine.state().object(theirs).unwrap().controller, me());
    use_it(&mut engine, 2, vec![]);
    let (once, back) = control(&engine);
    assert_eq!((once, &back), (2, &before), "the theft and its answer");
    for _ in 0..3 {
        use_it(&mut engine, 2, vec![]);
    }
    assert_eq!(control(&engine), (2, before.clone()));
    // A later theft is answered by a later effect.
    use_it(&mut engine, 3, vec![theirs]);
    use_it(&mut engine, 2, vec![]);
    assert_eq!(control(&engine), (4, before));
}
