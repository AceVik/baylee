//! "Choose one. If you control … as you cast this spell, you may choose both
//! instead" (`FaceDef::modes_instead`), played by a card nobody printed.
//!
//! - With the condition true as the modes are chosen, every set is offered: a
//!   mode alone, and both. Without it, one mode.
//! - Both are carried out though the condition has stopped being true since.
//! - Both modes' targets are asked for, and a mode with nothing to target
//!   takes the pair with it.

use super::*;
use crate::choice::CastModeKind;
use baylee_cards_dsl::{Condition, Filter, ModeCount, ModesInstead, SpellMode, TargetSpec};

const WILL: u32 = 7540;
const BANNER: u32 = 7541;
const BEAR: u32 = 7542;
const BREAK: u32 = 7543;

static MODES: &[SpellMode] = &[
    SpellMode {
        effects: &[Effect::gain_life(3)],
        targets: None,
        second_targets: None,
        cost_override: None,
        additional_cost: None,
        escalate: false,
        pawprints: 0,
    },
    SpellMode {
        effects: &[Effect::destroy(TargetSpec::Object(&Filter::CREATURE))],
        targets: Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
        second_targets: None,
        cost_override: None,
        additional_cost: None,
        escalate: false,
        pawprints: 0,
    },
];
static WILL_ABILITIES: &[AbilityDef] = &[AbilityDef::ModalSpell {
    modes: MODES,
    choose: ModeCount::ONE,
}];
static BREAK_ABILITIES: &[AbilityDef] = &[baylee_cards_dsl::spell!(
    &[Effect::destroy(TargetSpec::Object(&Filter::ARTIFACT))],
    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::ARTIFACT)))
)];

fn board(mine: &[u32], theirs: &[u32]) -> Bench {
    let mut engine = bench_now(
        7_540,
        vec![
            card(
                WILL,
                FaceDef {
                    modes_instead: Some(ModesInstead {
                        condition: Condition::ControlCount(&Filter::ARTIFACT, 1),
                        choose: ModeCount { min: 1, max: 2 },
                    }),
                    ..face("Will", "{0}", TypeSet::INSTANT)
                },
                KeywordSet::EMPTY,
                WILL_ABILITIES,
            ),
            card(
                BREAK,
                face("Break", "{0}", TypeSet::INSTANT),
                KeywordSet::EMPTY,
                BREAK_ABILITIES,
            ),
            card(
                BANNER,
                face("Banner", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                &[],
            ),
            card(
                BEAR,
                creature_face("Bear", "{0}", 2, 2),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [
            Seat::with(mine).holding(&[WILL, BREAK]).at(20),
            Seat::with(theirs).at(20),
        ],
    );
    to_main(&mut engine, me());
    engine
}

/// Begins to cast the Will; the ways it is offered in.
fn ways(engine: &mut Bench) -> Vec<CastModeKind> {
    let card = the(engine, ZoneLocation::Hand(me()), WILL);
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("the spell is castable");
    match engine.pending() {
        Pending::ChooseCastMode { options, .. } => options.iter().map(|o| o.kind).collect(),
        other => panic!("no mode question: {other:?}"),
    }
}

fn choose(engine: &mut Bench, offered: &[CastModeKind], kind: CastModeKind) {
    let at = offered.iter().position(|&k| k == kind).expect("offered");
    engine
        .apply(me(), PlayerAction::ChooseMode(at))
        .expect("an offered mode");
}

fn aim(engine: &mut Bench, target: ObjectId) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![target],
                players: vec![],
            },
        )
        .expect("a legal target");
}

#[test]
fn both_modes_are_offered_only_while_the_condition_holds() {
    let mut engine = board(&[], &[BEAR, BANNER]);
    assert_eq!(
        ways(&mut engine),
        [CastModeKind::Mode(0), CastModeKind::Mode(1)],
        "the artifact is somebody else's"
    );
    let mut engine = board(&[BANNER], &[BEAR]);
    assert_eq!(
        ways(&mut engine),
        [
            CastModeKind::Modes(0b01),
            CastModeKind::Modes(0b10),
            CastModeKind::Modes(0b11)
        ]
    );
}

#[test]
fn both_modes_happen_though_the_condition_ends_in_response() {
    let mut engine = board(&[BANNER], &[BEAR]);
    let offered = ways(&mut engine);
    choose(&mut engine, &offered, CastModeKind::Modes(0b11));
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    aim(&mut engine, bear);
    let answer = the(&engine, ZoneLocation::Hand(me()), BREAK);
    engine
        .apply(me(), PlayerAction::CastSpell { card: answer })
        .expect("in response");
    let banner = the(&engine, ZoneLocation::Battlefield, BANNER);
    aim(&mut engine, banner);
    settle(&mut engine, me());
    assert!(objects(&engine, ZoneLocation::Battlefield, BANNER).is_empty());
    assert_eq!(life(&engine, me()), 23);
    assert!(objects(&engine, ZoneLocation::Battlefield, BEAR).is_empty());
}

#[test]
fn one_mode_may_still_be_chosen() {
    let mut engine = board(&[BANNER], &[BEAR]);
    let offered = ways(&mut engine);
    choose(&mut engine, &offered, CastModeKind::Modes(0b01));
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 23);
    assert_eq!(objects(&engine, ZoneLocation::Battlefield, BEAR).len(), 1);
}

#[test]
fn a_mode_without_a_target_takes_the_pair_with_it() {
    let mut engine = board(&[BANNER], &[]);
    let card = the(&engine, ZoneLocation::Hand(me()), WILL);
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("one mode has no target");
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        assert_eq!(options.len(), 1);
        choose(&mut engine, &[options[0].kind], CastModeKind::Modes(0b01));
    }
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 23);
}
