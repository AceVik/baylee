//! "Choose one. If you control … as you cast this spell, you may choose both
//! instead" (`FaceDef::modes_instead`), played by a card nobody printed.
//!
//! - With the condition true as the modes are chosen, every set is offered: a
//!   mode alone, and both. Without it, one mode.
//! - Both are carried out though the condition has stopped being true since.
//! - Both modes' targets are asked for, and a mode with nothing to target
//!   takes the pair with it.
//! - "If this spell was kicked, choose any number instead": one mode is the
//!   spell as printed, a set of them, none and one included, the kicked one,
//!   and nothing asks about the kicker again.

use super::*;
use crate::choice::CastModeKind;
use baylee_cards_dsl::{Condition, Filter, ModeCount, ModesInstead, SpellMode, TargetSpec};

const WILL: u32 = 7540;
const BANNER: u32 = 7541;
const BEAR: u32 = 7542;
const BREAK: u32 = 7543;
/// Kicked, it chooses any number of its modes.
const RUNES: u32 = 7544;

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
static RUNES_ABILITIES: &[AbilityDef] = &[AbilityDef::ModalSpell {
    modes: &[
        SpellMode::new(&[
            Effect::gain_life(3),
            Effect::IfKicked {
                then: &[Effect::gain_life(100)],
                otherwise: &[],
            },
        ]),
        SpellMode::new(&[Effect::gain_life(5)]),
    ],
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
                    rare: rare(FaceRare {
                        modes_instead: Some(ModesInstead {
                            condition: Condition::ControlCount(&Filter::ARTIFACT, 1),
                            choose: ModeCount { min: 1, max: 2 },
                        }),
                        ..FaceRare::NONE
                    }),
                    ..face("Will", "{0}", TypeSet::INSTANT)
                },
                KeywordSet::EMPTY,
                WILL_ABILITIES,
            ),
            card(
                RUNES,
                FaceDef {
                    additional_costs: &[Cost::FREE],
                    rare: rare(FaceRare {
                        modes_instead: Some(ModesInstead {
                            condition: Condition::KickedWith(0),
                            choose: ModeCount {
                                min: 0,
                                max: u8::MAX,
                            },
                        }),
                        ..FaceRare::NONE
                    }),
                    ..face("Runes", "{0}", TypeSet::INSTANT)
                },
                KeywordSet::EMPTY,
                RUNES_ABILITIES,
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
            Seat::with(mine).holding(&[WILL, BREAK, RUNES]).at(20),
            Seat::with(theirs).at(20),
        ],
    );
    to_main(&mut engine, me());
    engine
}

/// Begins to cast the Will; the ways it is offered in.
fn ways(engine: &mut Bench) -> Vec<CastModeKind> {
    ways_of(engine, WILL)
}

fn ways_of(engine: &mut Bench, spell: u32) -> Vec<CastModeKind> {
    let card = the(engine, ZoneLocation::Hand(me()), spell);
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

#[test]
fn a_kicked_spell_chooses_any_number() {
    let sets = |sets: std::ops::Range<u8>| sets.map(CastModeKind::Modes);
    let every: Vec<CastModeKind> = [CastModeKind::Mode(0), CastModeKind::Mode(1)]
        .into_iter()
        .chain(sets(0..4))
        .collect();
    for (chosen, gained) in [
        (CastModeKind::Mode(0), 3),
        (CastModeKind::Mode(1), 5),
        (CastModeKind::Modes(0b00), 0),
        (CastModeKind::Modes(0b01), 103),
        (CastModeKind::Modes(0b11), 108),
    ] {
        let mut engine = board(&[], &[]);
        let offered = ways_of(&mut engine, RUNES);
        assert_eq!(offered, every);
        choose(&mut engine, &offered, chosen);
        assert!(
            matches!(engine.pending(), Pending::Priority { .. }),
            "{chosen:?} asks no more: {:?}",
            engine.pending()
        );
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), 20 + gained, "{chosen:?}");
    }
}
